//! The `taskalisk.mission_manifest` 1.0.0 document: strict JSON, read as
//! data.
//!
//! Every member is typed and none is optional except `authority` and its
//! flags, which default to `false`. An unknown member, an unknown authority
//! flag, a flag that is not a boolean, and a key given twice are refused:
//! JSON readers disagree on which copy of a repeated key counts. Text may
//! hold any printable character, including bidirectional marks, which the
//! `--human` view escapes; a control character other than a line break or a
//! tab is refused. Nothing in a manifest is ever run or followed.

use std::collections::BTreeSet;

use issue_dag_core::IssueRef;
use serde::{Deserialize, Serialize};

/// The manifest's schema ID.
pub const SCHEMA_ID: &str = "taskalisk.mission_manifest";
/// The manifest's schema version.
pub const SCHEMA_VERSION: &str = "1.0.0";
/// The largest manifest read, in bytes.
pub const MAX_BYTES: usize = 64 * 1024;
const MAX_MISSION: usize = 64;
const MAX_OUTCOME: usize = 2000;
const MAX_TASKS: usize = 1000;
const MAX_WITNESSES: usize = 100;
const MAX_WITNESS: usize = 1000;

/// What the mission may do beyond its authorized tasks. Every flag is
/// `false` unless the manifest sets it to `true`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Authority {
    /// Whether the mission may merge without the merge gate.
    #[serde(default)]
    pub waive_merge_gates: bool,
    /// Whether the mission may admit work the baseline plan does not hold.
    #[serde(default)]
    pub admit_plan_delta: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SchemaRef {
    id: String,
    version: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    #[serde(rename = "_schema")]
    schema: SchemaRef,
    mission: String,
    outcome: String,
    executor: String,
    baseline_plan_digest: String,
    authorized_tasks: Vec<String>,
    acceptance_witnesses: Vec<String>,
    #[serde(default)]
    authority: Authority,
}

/// A valid mission manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    mission: String,
    outcome: String,
    executor: String,
    baseline_plan_digest: String,
    authorized_tasks: Vec<IssueRef>,
    acceptance_witnesses: Vec<String>,
    authority: Authority,
}

impl Manifest {
    /// The mission ID, which names the store ref.
    #[must_use]
    pub fn mission(&self) -> &str {
        &self.mission
    }

    /// The outcome, as written.
    #[must_use]
    pub fn outcome(&self) -> &str {
        &self.outcome
    }

    /// The executing identity's login, in ASCII lower case.
    #[must_use]
    pub fn executor(&self) -> &str {
        &self.executor
    }

    /// The `sha256:` digest of the plan the mission starts from.
    #[must_use]
    pub fn baseline_plan_digest(&self) -> &str {
        &self.baseline_plan_digest
    }

    /// The authorized tasks, in the manifest's order, each once.
    #[must_use]
    pub fn authorized_tasks(&self) -> &[IssueRef] {
        &self.authorized_tasks
    }

    /// The acceptance witnesses, as written.
    #[must_use]
    pub fn acceptance_witnesses(&self) -> &[String] {
        &self.acceptance_witnesses
    }

    /// The authority flags, each `false` unless set.
    #[must_use]
    pub const fn authority(&self) -> Authority {
        self.authority
    }
}

/// Whether `text` is a mission ID: an ASCII letter or digit, then up to 63
/// letters, digits, `-` or `_`. It names a Git ref, so it holds nothing
/// a ref name treats specially.
#[must_use]
pub fn is_mission_id(text: &str) -> bool {
    let mut bytes = text.bytes();
    text.len() <= MAX_MISSION
        && bytes.next().is_some_and(|b| b.is_ascii_alphanumeric())
        && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// Whether `text` is a GitHub login: up to 39 letters, digits or inner
/// single hyphens, or an app's `NAME[bot]`.
#[must_use]
pub fn is_login(text: &str) -> bool {
    let name = text.strip_suffix("[bot]").unwrap_or(text);
    !name.is_empty()
        && name.len() <= 39
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Whether `text` is `sha256:` and 64 lower-case hexadecimal digits.
#[must_use]
pub fn is_digest(text: &str) -> bool {
    text.strip_prefix("sha256:").is_some_and(|hex| {
        hex.len() == 64
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// Whether `c` may appear in manifest text: anything but a C0 or C1
/// control, except a line break and a tab.
const fn is_text_char(c: char) -> bool {
    !matches!(c, '\u{00}'..='\u{08}' | '\u{0b}'..='\u{1f}' | '\u{7f}'..='\u{9f}')
}

fn check_text(problems: &mut Vec<String>, what: &str, text: &str, max: usize) {
    if text.trim().is_empty() {
        problems.push(format!("{what} is empty"));
    } else if text.chars().count() > max {
        problems.push(format!("{what} is longer than {max} characters"));
    } else if !text.chars().all(is_text_char) {
        problems.push(format!("{what} holds a control character"));
    }
}

/// Reads and checks a manifest.
///
/// # Errors
///
/// Every problem found, as one sentence each, when the bytes are not a
/// valid `taskalisk.mission_manifest` 1.0.0.
pub fn parse(bytes: &[u8]) -> Result<Manifest, Vec<String>> {
    if bytes.len() > MAX_BYTES {
        return Err(vec![format!(
            "the manifest is larger than {MAX_BYTES} bytes"
        )]);
    }
    let raw: Raw = serde_json::from_slice(bytes)
        .map_err(|error| vec![format!("the manifest is not valid: {error}")])?;
    let mut problems = Vec::new();
    if raw.schema.id != SCHEMA_ID || raw.schema.version != SCHEMA_VERSION {
        problems.push(format!(
            "_schema must be {{\"id\": \"{SCHEMA_ID}\", \"version\": \"{SCHEMA_VERSION}\"}}"
        ));
    }
    if !is_mission_id(&raw.mission) {
        problems.push(
            "mission must be a letter or digit and up to 63 letters, digits, - or _".to_owned(),
        );
    }
    check_text(&mut problems, "outcome", &raw.outcome, MAX_OUTCOME);
    if !is_login(&raw.executor) {
        problems.push("executor must be a GitHub login".to_owned());
    }
    if !is_digest(&raw.baseline_plan_digest) {
        problems.push(
            "baseline_plan_digest must be sha256: and 64 lower-case hexadecimal digits".to_owned(),
        );
    }
    let mut tasks = Vec::new();
    let mut seen = BTreeSet::new();
    if raw.authorized_tasks.is_empty() || raw.authorized_tasks.len() > MAX_TASKS {
        problems.push(format!(
            "authorized_tasks must list from 1 to {MAX_TASKS} tasks"
        ));
    }
    for (index, text) in raw.authorized_tasks.iter().enumerate() {
        match IssueRef::parse(text).filter(|_| text.trim() == text) {
            Some(task) if seen.insert(task.clone()) => tasks.push(task),
            Some(task) => problems.push(format!("authorized_tasks lists {task} twice")),
            None => problems.push(format!(
                "authorized_tasks[{index}] is not an OWNER/REPO#N task"
            )),
        }
    }
    if raw.acceptance_witnesses.is_empty() || raw.acceptance_witnesses.len() > MAX_WITNESSES {
        problems.push(format!(
            "acceptance_witnesses must list from 1 to {MAX_WITNESSES} witnesses"
        ));
    }
    for (index, witness) in raw.acceptance_witnesses.iter().enumerate() {
        check_text(
            &mut problems,
            &format!("acceptance_witnesses[{index}]"),
            witness,
            MAX_WITNESS,
        );
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(Manifest {
        mission: raw.mission,
        outcome: raw.outcome,
        executor: raw.executor.to_ascii_lowercase(),
        baseline_plan_digest: raw.baseline_plan_digest,
        authorized_tasks: tasks,
        acceptance_witnesses: raw.acceptance_witnesses,
        authority: raw.authority,
    })
}

#[cfg(test)]
mod tests {
    use super::{is_digest, is_login, is_mission_id};

    #[test]
    fn mission_ids_name_a_safe_ref_component() {
        assert!(is_mission_id("W1"));
        assert!(is_mission_id("w1-auth_2"));
        for bad in [
            "",
            "-x",
            "a/b",
            "a..b",
            "a.lock",
            "a b",
            "x@{1}",
            &"a".repeat(65),
        ] {
            assert!(!is_mission_id(bad), "{bad}");
        }
    }

    #[test]
    fn logins_follow_github_rules() {
        assert!(is_login("owner-alice"));
        assert!(is_login("taskalisk[bot]"));
        for bad in ["", "-a", "a-", "a--b", "a b", "a/b", &"a".repeat(40)] {
            assert!(!is_login(bad), "{bad}");
        }
    }

    #[test]
    fn digests_are_lower_case_sha256() {
        assert!(is_digest(&format!("sha256:{}", "a".repeat(64))));
        assert!(!is_digest(&format!("sha256:{}", "A".repeat(64))));
        assert!(!is_digest(&"a".repeat(64)));
        assert!(!is_digest(&format!("sha256:{}", "a".repeat(63))));
    }
}
