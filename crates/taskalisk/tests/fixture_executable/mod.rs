//! Writes a fixture executable without the test process ever opening it.
//!
//! Linux refuses to run a file that any process holds open for writing
//! (`ETXTBSY`, "Text file busy"). Tests run on parallel threads, and a child
//! that another thread forks inherits every descriptor open in the test
//! process until that child runs `exec`. A script written with `fs::write`
//! is open in the test process for the length of the write, so a fork in
//! that window can still hold it for writing when the test first runs it
//! (flyingrobots/taskalisk#289).
//!
//! Here a short-lived `/bin/sh` child opens and writes the file. The test
//! process never opens it, so no child forked from the test process can
//! inherit a writer, and the writer has exited before this returns. Write
//! every script a test runs with [`write`], never with `fs::write`.

use std::fs;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

/// Writes `contents` to `path` from a separate process, then sets `mode`.
pub fn write(path: &Path, contents: impl AsRef<[u8]>, mode: u32) {
    let mut writer = Command::new("/bin/sh")
        .args([
            "-c",
            "umask 077 && exec /bin/cat > \"$1\"",
            "fixture-writer",
        ])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
        .expect("start the fixture writer");
    let mut input = writer.stdin.take().expect("the fixture writer's input");
    input
        .write_all(contents.as_ref())
        .expect("send the fixture executable");
    drop(input);
    let status = writer.wait().expect("the fixture writer exits");
    assert!(status.success(), "{}: writer {status}", path.display());
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("fixture mode");
}
