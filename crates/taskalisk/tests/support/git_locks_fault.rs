//! A Git Locks client for renewal fault tests. Test support only: it is
//! built only with the `test-clock` feature, which production never enables.
//!
//! The adapter clears the environment and runs its client in the store
//! directory, so this client takes its settings from two files there:
//!
//! - `fault-real-client`: the absolute path of the verified pinned client.
//!   Every command runs that client with the same arguments.
//! - `fault-mode` (optional): one fault to inject into `extend`.
//!   - `extend-fake`: print a well-formed `extended` line for the job, with
//!     an expiry one second from now, exit 0, and write nothing.
//!   - `extend-garble`: let the real `extend` commit, then print only the
//!     first half of its reply and exit 0.
//!   - `extend-drop`: let the real `extend` commit, then print nothing and
//!     exit 0.
//!
//! Without a mode, or with `pass`, the real client runs unchanged.

use std::fs;
use std::io::Write as _;
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Ok(real) = fs::read_to_string("fault-real-client") else {
        eprintln!(
            "{{\"event\":\"error\",\"reason\":\"usage\",\"detail\":\"no fault-real-client\"}}"
        );
        return ExitCode::from(2);
    };
    let real = real.trim_end_matches('\n');
    let mode = fs::read_to_string("fault-mode").unwrap_or_default();
    let extend = args.first().is_some_and(|command| command == "extend");
    match mode.trim() {
        "extend-fake" if extend => fake_extension(&args),
        "extend-garble" if extend => committed_extension(real, &args, Reply::Garbled),
        "extend-drop" if extend => committed_extension(real, &args, Reply::Dropped),
        "" | "pass" | "extend-fake" | "extend-garble" | "extend-drop" => pass_through(real, &args),
        _ => {
            eprintln!(
                "{{\"event\":\"error\",\"reason\":\"usage\",\"detail\":\"unknown fault mode\"}}"
            );
            ExitCode::from(2)
        }
    }
}

/// The value after `flag` in `args`.
fn option<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|pair| pair[0] == flag)
        .map(|pair| pair[1].as_str())
}

fn fake_extension(args: &[String]) -> ExitCode {
    let Some(job) = option(args, "--job") else {
        return ExitCode::from(2);
    };
    let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return ExitCode::from(2);
    };
    let line = serde_json::json!({
        "event": "extended",
        "job": job,
        "expires": now.as_secs() + 1,
    });
    println!("{line}");
    ExitCode::SUCCESS
}

#[derive(Clone, Copy)]
enum Reply {
    Garbled,
    Dropped,
}

fn committed_extension(real: &str, args: &[String], reply: Reply) -> ExitCode {
    let Ok(output) = Command::new(real).args(args).output() else {
        return ExitCode::from(2);
    };
    if !output.status.success() {
        // Not a committed renewal: report the real answer unchanged.
        let _ = std::io::stdout().write_all(&output.stdout);
        let _ = std::io::stderr().write_all(&output.stderr);
        return exit_code(output.status.code());
    }
    if matches!(reply, Reply::Garbled) {
        let half = &output.stdout[..output.stdout.len() / 2];
        let _ = std::io::stdout().write_all(half);
    }
    ExitCode::SUCCESS
}

fn exit_code(code: Option<i32>) -> ExitCode {
    code.and_then(|code| u8::try_from(code).ok())
        .map_or_else(|| ExitCode::from(2), ExitCode::from)
}

#[cfg(unix)]
fn pass_through(real: &str, args: &[String]) -> ExitCode {
    use std::os::unix::process::CommandExt as _;

    // Replace this process, so the adapter supervises the real client.
    let _error = Command::new(real).args(args).exec();
    ExitCode::from(2)
}

#[cfg(not(unix))]
fn pass_through(real: &str, args: &[String]) -> ExitCode {
    exit_code(
        Command::new(real)
            .args(args)
            .status()
            .ok()
            .and_then(|status| status.code()),
    )
}
