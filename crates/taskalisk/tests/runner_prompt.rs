//! Private prompt storage for the bounded runner (flyingrobots/taskalisk#13).

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;

use taskalisk::runner::PromptFile;

#[test]
fn a_prompt_is_private_and_its_directory_is_removed_when_ownership_ends() {
    let prompt = "line one\nline two\n";
    let input = PromptFile::new(&std::env::temp_dir(), prompt).expect("write prompt");
    let file = input.path().to_path_buf();
    let dir = file.parent().expect("private temp directory").to_path_buf();
    assert_eq!(fs::read_to_string(&file).expect("read prompt"), prompt);
    assert_eq!(
        fs::metadata(&file)
            .expect("prompt metadata")
            .permissions()
            .mode()
            & 0o777,
        0o600,
    );
    assert_eq!(
        fs::metadata(&dir)
            .expect("temp metadata")
            .permissions()
            .mode()
            & 0o777,
        0o700,
    );
    drop(input);
    assert!(!file.exists(), "prompt removed");
    assert!(!dir.exists(), "private directory removed");
}
