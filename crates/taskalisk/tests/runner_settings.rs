//! Settings admission for the bounded runner (flyingrobots/taskalisk#13).

use std::ffi::OsString;
use std::fs;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use issue_dag_core::IssueRef;
use taskalisk::runner::{
    AgentSettings, DiskSettings, OperatorSettings, SettingsError, load_operator_settings,
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct SettingsFixture(PathBuf);

impl SettingsFixture {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "taskalisk-runner-settings-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(dir.join("operator")).expect("operator configuration directory");
        fs::create_dir_all(dir.join("worktree/.taskalisk"))
            .expect("worktree configuration directory");
        Self(dir)
    }

    fn operator(&self) -> PathBuf {
        self.0.join("operator")
    }

    fn worktree(&self) -> PathBuf {
        self.0.join("worktree")
    }

    fn write(directory: &Path, text: &str) {
        fs::write(directory.join("settings.toml"), text).expect("settings fixture");
    }
}

impl Drop for SettingsFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn repository_settings_cannot_replace_an_operator_agent_command() {
    let fixture = SettingsFixture::new();
    SettingsFixture::write(
        &fixture.operator(),
        "[[agent]]\nname = \"from-operator\"\nargv = [\"operator-agent\", \"{prompt_file}\"]\n",
    );
    SettingsFixture::write(
        &fixture.worktree().join(".taskalisk"),
        "[[agent]]\nname = \"from-repository\"\nargv = [\"repository-agent\"]\n",
    );
    assert_eq!(
        load_operator_settings(&fixture.operator(), &fixture.worktree()),
        Ok(OperatorSettings {
            agents: vec![AgentSettings {
                name: "from-operator".into(),
                argv: vec!["operator-agent".into(), "{prompt_file}".into()],
                timeout: Duration::from_mins(90),
            }],
            trust: Vec::new(),
            max_concurrent_agents: NonZeroUsize::MIN,
            seatbelt: None,
            github_broker: None,
            disk: None,
            ignored_repository_settings: true,
        }),
    );
}

#[test]
fn repository_settings_cannot_supply_the_sandbox_or_its_broker() {
    let fixture = SettingsFixture::new();
    SettingsFixture::write(
        &fixture.operator(),
        "[[agent]]\nname = \"from-operator\"\nargv = [\"operator-agent\"]\n",
    );
    SettingsFixture::write(
        &fixture.worktree().join(".taskalisk"),
        concat!(
            "[[agent]]\nname = \"from-repository\"\nargv = [\"repository-agent\"]\n",
            "[seatbelt]\nbroker_socket = \"/repository/control.sock\"\n",
            "tools = [\"/repository/bin/agent\"]\n",
            "[github_broker]\nclient_id = \"Iv1.repository\"\n",
            "key = \"/repository/app.pem\"\ninstallation = 1\n",
            "curl = \"/repository/bin/curl\"\ngh = \"/repository/bin/gh\"\n",
        ),
    );
    let settings = load_operator_settings(&fixture.operator(), &fixture.worktree())
        .expect("the operator's settings");
    assert_eq!(settings.seatbelt, None);
    assert_eq!(settings.github_broker, None);
    assert!(settings.ignored_repository_settings);
}

#[test]
fn an_operator_can_configure_the_native_sandbox() {
    let fixture = SettingsFixture::new();
    SettingsFixture::write(
        &fixture.operator(),
        r#"
[seatbelt]
broker_socket = "/var/run/taskalisk/control.sock"
tools = ["/usr/bin/git"]
read_only_files = ["/etc/gitconfig"]

[[agent]]
name = "agent"
argv = ["agent"]
"#,
    );
    let settings = load_operator_settings(&fixture.operator(), &fixture.worktree())
        .expect("valid operator settings");
    let seatbelt = settings.seatbelt.expect("native sandbox configuration");
    assert_eq!(
        seatbelt.broker_socket,
        Path::new("/var/run/taskalisk/control.sock")
    );
    assert_eq!(seatbelt.tools, [PathBuf::from("/usr/bin/git")]);
    assert_eq!(seatbelt.read_only_files, [PathBuf::from("/etc/gitconfig")]);
}

#[test]
fn the_operator_can_configure_the_host_github_app() {
    let fixture = SettingsFixture::new();
    SettingsFixture::write(
        &fixture.operator(),
        r#"
[github_broker]
client_id = "Iv1.example"
key = "/private/operator/taskalisk.pem"
installation = 42
curl = "/usr/bin/curl"
gh = "/private/operator/bin/gh"

[[agent]]
name = "agent"
argv = ["agent"]
"#,
    );
    let settings = load_operator_settings(&fixture.operator(), &fixture.worktree())
        .expect("valid operator settings");
    let broker = settings.github_broker.expect("host broker configuration");
    assert_eq!(broker.client_id, "Iv1.example");
    assert_eq!(broker.installation.get(), 42);
    assert_eq!(broker.key, Path::new("/private/operator/taskalisk.pem"));
    assert_eq!(broker.curl, Path::new("/usr/bin/curl"));
    assert_eq!(broker.gh, Path::new("/private/operator/bin/gh"));
}

#[test]
fn a_relative_native_sandbox_tool_is_refused() {
    let fixture = SettingsFixture::new();
    SettingsFixture::write(
        &fixture.operator(),
        r#"
[seatbelt]
broker_socket = "/var/run/taskalisk/control.sock"
tools = ["bin/git"]

[[agent]]
name = "agent"
argv = ["agent"]
"#,
    );
    assert_eq!(
        load_operator_settings(&fixture.operator(), &fixture.worktree()),
        Err(SettingsError::Invalid),
    );
}

#[test]
fn an_unknown_placeholder_refuses_operator_settings() {
    let fixture = SettingsFixture::new();
    SettingsFixture::write(
        &fixture.operator(),
        "[[agent]]\nname = \"agent\"\nargv = [\"agent\", \"{repository_command}\"]\n",
    );
    assert_eq!(
        load_operator_settings(&fixture.operator(), &fixture.worktree()),
        Err(SettingsError::Invalid),
    );
}

#[cfg(unix)]
#[test]
fn an_operator_symlink_to_a_worktree_file_is_refused() {
    let fixture = SettingsFixture::new();
    let untrusted = fixture.worktree().join(".taskalisk");
    SettingsFixture::write(
        &untrusted,
        "[[agent]]\nname = \"from-repository\"\nargv = [\"repository-agent\"]\n",
    );
    std::os::unix::fs::symlink(
        untrusted.join("settings.toml"),
        fixture.operator().join("settings.toml"),
    )
    .expect("an operator path into the worktree");
    assert_eq!(
        load_operator_settings(&fixture.operator(), &fixture.worktree()),
        Err(SettingsError::Invalid),
    );
}

#[cfg(unix)]
#[test]
fn an_operator_hard_link_to_a_worktree_file_is_refused() {
    let fixture = SettingsFixture::new();
    let untrusted = fixture.worktree().join(".taskalisk");
    SettingsFixture::write(
        &untrusted,
        "[[agent]]\nname = \"from-repository\"\nargv = [\"repository-agent\"]\n",
    );
    fs::hard_link(
        untrusted.join("settings.toml"),
        fixture.operator().join("settings.toml"),
    )
    .expect("a shared settings inode in the operator directory and worktree");
    assert_eq!(
        load_operator_settings(&fixture.operator(), &fixture.worktree()),
        Err(SettingsError::Invalid),
    );
}

#[test]
#[allow(
    clippy::literal_string_with_formatting_args,
    reason = "the test checks literal runner placeholders and deliberately uses no format macro"
)]
fn placeholders_preserve_literal_arguments_and_expand_only_the_template() {
    let agent = AgentSettings {
        name: "fixture".into(),
        argv: [
            "agent",
            "--body={prompt}",
            "{prompt_file}",
            "{workdir}/{issue}",
            "",
        ]
        .map(str::to_owned)
        .to_vec(),
        timeout: Duration::from_mins(1),
    };
    let issue = IssueRef::parse("flyingrobots/taskalisk#13").expect("issue reference");
    let argv = agent.render_argv(
        "keep {issue} literal; $(exit 1)\nsecond line",
        Path::new("/owned temp/prompt"),
        Path::new("/linked worktree"),
        &issue,
    );
    assert_eq!(
        argv,
        Ok([
            "agent",
            "--body=keep {issue} literal; $(exit 1)\nsecond line",
            "/owned temp/prompt",
            "/linked worktree/flyingrobots/taskalisk#13",
            "",
        ]
        .map(OsString::from)
        .to_vec()),
    );
}

#[test]
fn trust_entries_that_are_empty_blank_or_control_characters_are_refused() {
    for entry in ["", " ", "a b", "a\\tb", "a\\u0007b", "a\\nb"] {
        let fixture = SettingsFixture::new();
        SettingsFixture::write(
            &fixture.operator(),
            &format!(
                "trust = [\"ok\", \"{entry}\"]\n[[agent]]\nname = \"a\"\nargv = [\"agent\"]\n"
            ),
        );
        assert_eq!(
            load_operator_settings(&fixture.operator(), &fixture.worktree()),
            Err(SettingsError::Invalid),
            "trust entry {entry:?}"
        );
    }
}

// flyingrobots/taskalisk#258: the operator's disk floor, in MiB, and where
// build output goes: relative to each worktree, or one absolute directory.
#[test]
fn an_operator_can_configure_a_disk_floor_and_its_build_output() {
    for (table, build_output) in [
        ("[disk]\nmin_free_mib = 2048\n", "target"),
        (
            "[disk]\nmin_free_mib = 2048\nbuild_output = \"/operator/cargo-target\"\n",
            "/operator/cargo-target",
        ),
        (
            "[disk]\nmin_free_mib = 2048\nbuild_output = \"build/out\"\n",
            "build/out",
        ),
    ] {
        let fixture = SettingsFixture::new();
        SettingsFixture::write(
            &fixture.operator(),
            &format!("{table}[[agent]]\nname = \"a\"\nargv = [\"agent\"]\n"),
        );
        let settings = load_operator_settings(&fixture.operator(), &fixture.worktree())
            .expect("valid operator settings");
        assert_eq!(
            settings.disk,
            Some(DiskSettings {
                min_free_bytes: 2048 * 1024 * 1024,
                build_output: PathBuf::from(build_output),
            }),
            "{table}"
        );
    }
}

#[test]
fn a_disk_floor_is_optional() {
    let fixture = SettingsFixture::new();
    SettingsFixture::write(
        &fixture.operator(),
        "[[agent]]\nname = \"a\"\nargv = [\"agent\"]\n",
    );
    let settings = load_operator_settings(&fixture.operator(), &fixture.worktree())
        .expect("valid operator settings");
    assert_eq!(settings.disk, None);
}

#[test]
fn an_invalid_disk_floor_is_refused() {
    for table in [
        "[disk]\n",
        "[disk]\nmin_free_mib = 0\n",
        "[disk]\nmin_free_mib = -1\n",
        "[disk]\nmin_free_mib = 18446744073709551615\n",
        "[disk]\nmin_free_mib = 1\nbuild_output = \"\"\n",
        "[disk]\nmin_free_mib = 1\nbuild_output = \"../elsewhere\"\n",
        "[disk]\nmin_free_mib = 1\nbuild_output = \"target/../..\"\n",
        "[disk]\nmin_free_mib = 1\nbuild_output = \"./target\"\n",
        "[disk]\nmin_free_mib = 1\nunknown = true\n",
    ] {
        let fixture = SettingsFixture::new();
        SettingsFixture::write(
            &fixture.operator(),
            &format!("{table}[[agent]]\nname = \"a\"\nargv = [\"agent\"]\n"),
        );
        assert_eq!(
            load_operator_settings(&fixture.operator(), &fixture.worktree()),
            Err(SettingsError::Invalid),
            "{table}"
        );
    }
}
