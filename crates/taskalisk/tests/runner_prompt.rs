//! Private prompt storage for the bounded runner (flyingrobots/taskalisk#13).

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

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

#[test]
fn losing_the_prompt_owner_removes_the_prompt_and_runtime_files() {
    let fixture = tempfile::tempdir().expect("fixture directory");
    let root = fixture.path().canonicalize().expect("absolute fixture");
    let ready = root.join("ready");
    let sentinel = root.join("outside");
    fs::write(&sentinel, "preserve").expect("write outside sentinel");
    let mut owner = Command::new(std::env::current_exe().expect("fixture executable"))
        .args(["--exact", "prompt_owner_fixture", "--ignored"])
        .env("TASKALISK_TEST_PROMPT_ROOT", &root)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the prompt owner");
    let deadline = Instant::now() + Duration::from_secs(5);
    let directory = loop {
        if let Ok(path) = fs::read_to_string(&ready) {
            let path = PathBuf::from(path);
            if path.parent() == Some(root.as_path()) {
                break path;
            }
        }
        if Instant::now() >= deadline {
            let _ = owner.kill();
            owner.wait().expect("reap failed prompt owner");
            panic!("the prompt owner did not create its runtime");
        }
        thread::sleep(Duration::from_millis(10));
    };
    assert!(directory.is_dir());
    owner
        .kill()
        .expect("kill the prompt owner without unwinding");
    owner.wait().expect("reap killed prompt owner");

    let deadline = Instant::now() + Duration::from_secs(2);
    while directory.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    assert!(
        !directory.exists(),
        "abrupt owner exit retained the private runtime"
    );
    assert_eq!(
        fs::read_to_string(sentinel).expect("preserved outside file"),
        "preserve"
    );
}

#[test]
#[ignore = "child fixture launched by the abrupt owner cleanup test"]
fn prompt_owner_fixture() {
    let root = PathBuf::from(std::env::var_os("TASKALISK_TEST_PROMPT_ROOT").expect("fixture root"));
    let prompt = PromptFile::new(&root, "private fixture prompt").expect("create prompt");
    let runtime = prompt.path().parent().expect("private runtime directory");
    let directory = runtime.parent().expect("private runtime owner");
    fs::write(runtime.join(".session"), "private fixture runtime").expect("write runtime file");
    symlink(root.join("outside"), runtime.join("link")).expect("link outside the runtime");
    let pending = root.join("ready.pending");
    fs::write(&pending, directory.as_os_str().as_encoded_bytes()).expect("write prompt marker");
    fs::rename(pending, root.join("ready")).expect("publish prompt marker");
    thread::sleep(Duration::from_secs(15));
    drop(prompt);
}

#[test]
fn cleanup_preserves_a_replacement_at_the_owner_path() {
    let fixture = tempfile::tempdir().expect("fixture directory");
    let prompt = PromptFile::new(fixture.path(), "private fixture prompt").expect("create prompt");
    let original = prompt
        .path()
        .parent()
        .and_then(std::path::Path::parent)
        .expect("runtime owner directory")
        .to_path_buf();
    let moved = fixture.path().join("moved-owner");
    fs::rename(&original, &moved).expect("move owner while cleanup is waiting");
    fs::create_dir(&original).expect("create an unrelated empty replacement");
    assert!(
        prompt.close().is_err(),
        "the original runtime path was replaced"
    );
    assert!(original.is_dir(), "cleanup removed the replacement");
    assert_eq!(
        fs::read_dir(moved).expect("inspect moved owner").count(),
        0,
        "anchored cleanup retained private files in the moved owner",
    );
}

#[test]
fn cleanup_handles_runtime_entries_beyond_one_command_argument_list() {
    let fixture = tempfile::tempdir().expect("fixture directory");
    let prompt = PromptFile::new(fixture.path(), "private fixture prompt").expect("create prompt");
    let runtime = prompt
        .path()
        .parent()
        .expect("private runtime")
        .to_path_buf();
    let padding = "x".repeat(246);
    let owner = runtime.parent().expect("cleanup starting directory");
    for index in 0..10_000 {
        fs::File::create(owner.join(format!("{index:04}{padding}"))).expect("owner entry");
    }
    prompt.close().expect("clean the large private runtime");
    assert!(!runtime.exists(), "private runtime removed");
}
