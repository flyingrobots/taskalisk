//! Time and output bounds for Git Locks adapter observations.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use super::ReservationError;

const MAX_OUTPUT: u64 = 64 * 1024;

// Use only with commands that cannot mutate the authority.
pub(super) fn read_output(
    mut command: Command,
    input: Option<&[u8]>,
    deadline: Instant,
) -> Result<String, ReservationError> {
    if Instant::now() >= deadline {
        return Err(ReservationError::Unconfirmed);
    }
    let mut child = command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| ReservationError::Unavailable)?;
    let writer = input.zip(child.stdin.take()).map(|(input, mut pipe)| {
        let input = input.to_vec();
        let (sender, receiver) = mpsc::sync_channel(1);
        thread::spawn(move || {
            let _ = sender.send(pipe.write_all(&input));
        });
        receiver
    });
    let (sender, receiver) = mpsc::sync_channel(1);
    if let Some(stdout) = child.stdout.take() {
        thread::spawn(move || {
            let mut output = Vec::new();
            let result = stdout.take(MAX_OUTPUT + 1).read_to_end(&mut output);
            let _ = sender.send(result.map(|_| output));
        });
    }
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(2)),
            Ok(Some(_)) => return Err(ReservationError::Unconfirmed),
            _ => {
                let _ = child.kill();
                thread::spawn(move || {
                    let _ = child.wait();
                });
                return Err(ReservationError::Unconfirmed);
            }
        }
    }
    if let Some(writer) = writer {
        writer
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|_| ReservationError::Unconfirmed)?
            .map_err(|_| ReservationError::Unconfirmed)?;
    }
    let bytes = receiver
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .ok()
        .and_then(Result::ok)
        .filter(|bytes| (bytes.len() as u64) <= MAX_OUTPUT)
        .ok_or(ReservationError::Unconfirmed)?;
    if Instant::now() >= deadline {
        return Err(ReservationError::Unconfirmed);
    }
    String::from_utf8(bytes).map_err(|_| ReservationError::Unconfirmed)
}
