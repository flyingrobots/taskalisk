//! No tracked file carries an unresolved merge conflict.
//!
//! A merge commit can stage a file with its conflict markers still in it, and
//! nothing else in the suite reads every tracked file. This test does.

use std::path::Path;
use std::process::Command;

const MARKERS: [&str; 4] = ["<<<<<<< ", "||||||| ", "=======", ">>>>>>> "];

fn is_marker(line: &str) -> bool {
    let line = line.trim_end_matches('\r');
    MARKERS.iter().any(|marker| {
        if *marker == "=======" {
            line == "======="
        } else {
            line.starts_with(marker)
        }
    })
}

#[test]
fn no_tracked_file_has_conflict_markers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let listed = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["ls-files", "-z"])
        .output()
        .expect("git ls-files runs");
    assert!(listed.status.success(), "git ls-files failed");

    let mut found = Vec::new();
    for name in listed.stdout.split(|byte| *byte == 0) {
        if name.is_empty() {
            continue;
        }
        let name = String::from_utf8_lossy(name).into_owned();
        let Ok(text) = std::fs::read_to_string(root.join(&name)) else {
            continue; // binary or unreadable: not a text merge
        };
        let lines: Vec<&str> = text.lines().collect();
        // A conflict needs an opening and a closing marker; a lone "=======" is
        // a Markdown or reStructuredText underline.
        let opens = lines.iter().any(|line| line.starts_with("<<<<<<< "));
        let closes = lines.iter().any(|line| line.starts_with(">>>>>>> "));
        if !(opens && closes) {
            continue;
        }
        for (index, line) in lines.iter().enumerate() {
            if is_marker(line) {
                found.push(format!("{name}:{}: {line}", index + 1));
            }
        }
    }
    assert!(
        found.is_empty(),
        "unresolved conflict markers:\n{}",
        found.join("\n")
    );
}

#[test]
fn a_lone_underline_is_not_a_conflict() {
    assert!(is_marker("======="));
    assert!(is_marker("<<<<<<< HEAD"));
    assert!(!is_marker("========"));
    assert!(!is_marker("<<<<<<<HEAD"));
}
