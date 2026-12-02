//! Key binding and validity (format sections 3 to 5) and the record (M4).

use std::collections::BTreeSet;

use crate::carrier::{Block, Slot, Value};
use crate::label::Label;
use crate::record::{FormatVersion, Kind, MeterClaim, Record, Status, TaskType, VERSION};
use crate::reference::{IssueRef, MAX_NUMBER, parse_number};

/// The format keys of `issue-dag/2` (rule M2).
pub const FORMAT_KEYS: [&str; 10] = [
    ".dag",
    ".id",
    ".kind",
    ".type",
    ".blocked_by",
    ".children",
    ".size_hours",
    ".holds",
    ".meters",
    ".status",
];

/// The violations and warnings of a document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Validation {
    /// The labels of the rules the document fails, each once (rule V12).
    pub violations: BTreeSet<Label>,
    /// The labels of its warnings (rule V10).
    pub warnings: BTreeSet<Label>,
}

impl Validation {
    fn fail(&mut self, label: Label) {
        self.violations.insert(label);
    }
}

/// Validates a block. With an address, `.id` is also judged under profile
/// rule X1.
#[must_use]
pub fn validate(block: &Block, address: Option<&IssueRef>) -> Validation {
    decode(block, address).0
}

/// Validates a block and, when `.id` and `.kind` have values of the right
/// form, decodes the record. The record is meaningful only when the
/// validation has no violations.
#[must_use]
pub fn decode(block: &Block, address: Option<&IssueRef>) -> (Validation, Option<Record>) {
    decode_through(block, address, FormatVersion::V3)
}

pub fn decode_through(
    block: &Block,
    address: Option<&IssueRef>,
    latest: FormatVersion,
) -> (Validation, Option<Record>) {
    let mut v = Validation {
        violations: block.violations().clone(),
        warnings: BTreeSet::new(),
    };
    if block.slot(".dag") == Slot::Repeated {
        // The version is unknown, so no format can be applied: C7 alone.
        return (
            Validation {
                violations: BTreeSet::from([Label::C7]),
                warnings: BTreeSet::new(),
            },
            None,
        );
    }
    let Some(format) = declared_format(block, latest, &mut v) else {
        // Judged under the version policy, not by this format: P3 alone.
        return (
            Validation {
                violations: BTreeSet::from([Label::P3]),
                warnings: BTreeSet::new(),
            },
            None,
        );
    };
    if block.entries().iter().any(|e| {
        e.key.starts_with('.')
            && !FORMAT_KEYS.contains(&e.key.as_str())
            && !(format == FormatVersion::V3 && e.key == ".deferred")
            && block.slot(&e.key) != Slot::Repeated
    }) {
        v.fail(Label::V2);
    }
    let id = identity(block, address, &mut v);
    let kind = match block.slot(".kind") {
        Slot::Repeated => None,
        Slot::One(value) => one_of(value, Kind::parse, Label::V4, &mut v),
        Slot::Absent => {
            v.fail(Label::V4);
            None
        }
    };
    let (task_type, blocked_by, children) = kind_keys(block, kind, &mut v);
    if let Some(id) = &id
        && blocked_by
            .iter()
            .chain(children.iter())
            .flatten()
            .any(|r| r == id)
    {
        v.fail(Label::V7);
    }
    let size_hours = size_hours(block, &mut v);
    let holds = holds(block, &mut v);
    let meters = meters(block, &mut v);
    let status = status(block, &mut v);
    let deferred = if format == FormatVersion::V3 {
        block.value(".deferred").and_then(|value| {
            one_of(
                value,
                |reason| (!reason.trim().is_empty()).then(|| reason.to_owned()),
                Label::V13,
                &mut v,
            )
        })
    } else {
        None
    };
    let record = match (id, kind) {
        (Some(id), Some(kind)) => Some(Record {
            format,
            id,
            kind,
            task_type,
            blocked_by,
            children,
            size_hours,
            holds,
            meters,
            status,
            deferred,
        }),
        _ => None,
    };
    if !v.violations.is_empty() {
        // V10: warnings are reported only when the document has no violation at all (X1 included).
        v.warnings.clear();
    }
    (v, record)
}

/// V1 and P3. A malformed declaration retains version-two diagnostics.
fn declared_format(
    block: &Block,
    latest: FormatVersion,
    v: &mut Validation,
) -> Option<FormatVersion> {
    match block.slot(".dag") {
        Slot::One(Value::String(version)) if version == VERSION => Some(FormatVersion::V2),
        Slot::One(Value::String(version))
            if version == FormatVersion::V3.as_str() && latest == FormatVersion::V3 =>
        {
            Some(FormatVersion::V3)
        }
        Slot::One(Value::String(version)) if is_format_name(version) => None,
        // A repeated declaration stops judging before this point.
        Slot::Repeated => None,
        Slot::One(_) | Slot::Absent => {
            v.fail(Label::V1);
            Some(FormatVersion::V2)
        }
    }
}

/// V3, L1 and X1 for `.id`.
fn identity(block: &Block, address: Option<&IssueRef>, v: &mut Validation) -> Option<IssueRef> {
    let text = match block.slot(".id") {
        Slot::Repeated => return None,
        Slot::One(Value::String(text)) => text,
        Slot::One(_) | Slot::Absent => {
            v.fail(Label::V3);
            return None;
        }
    };
    let Some(id) = IssueRef::parse(text) else {
        v.fail(Label::L1);
        return None;
    };
    if address.is_some_and(|address| *address != id) {
        v.fail(Label::X1);
    }
    Some(id)
}

type KindKeys = (
    Option<TaskType>,
    Option<Vec<IssueRef>>,
    Option<Vec<IssueRef>>,
);

/// V5 and V6: `.type`, `.blocked_by` and `.children`, which the kind
/// governs. With no valid kind they are not judged.
fn kind_keys(block: &Block, kind: Option<Kind>, v: &mut Validation) -> KindKeys {
    match kind {
        Some(Kind::Task) => {
            let task_type = required(block.slot(".type"), Label::V5, v)
                .and_then(|value| one_of(value, TaskType::parse, Label::V5, v));
            let blocked_by = required(block.slot(".blocked_by"), Label::V5, v)
                .and_then(|value| references(value, Label::V5, v));
            if matches!(block.slot(".children"), Slot::One(_)) {
                v.fail(Label::V5);
            }
            (task_type, blocked_by, None)
        }
        Some(Kind::Container) => {
            let task_type = block
                .value(".type")
                .and_then(|value| one_of(value, TaskType::parse, Label::V6, v));
            let children = required(block.slot(".children"), Label::V6, v)
                .and_then(|value| references(value, Label::V6, v));
            if matches!(block.slot(".blocked_by"), Slot::One(_)) {
                v.fail(Label::V6);
            }
            (task_type, None, children)
        }
        None => (None, None, None),
    }
}

/// The value of a key a rule requires: an absent key is labelled `rule`; a
/// repeated key is present but not judged, so it gives no value and no label.
fn required<'a>(slot: Slot<'a>, rule: Label, v: &mut Validation) -> Option<&'a Value> {
    match slot {
        Slot::One(value) => Some(value),
        Slot::Repeated => None,
        Slot::Absent => {
            v.fail(rule);
            None
        }
    }
}

/// A list of references for a key the kind requires: a wrongly kinded value
/// is labelled `rule`, an item that is not a reference L1.
fn references(value: &Value, rule: Label, v: &mut Validation) -> Option<Vec<IssueRef>> {
    let Value::List(items) = value else {
        v.fail(rule);
        return None;
    };
    let refs: Vec<IssueRef> = items.iter().filter_map(|i| IssueRef::parse(i)).collect();
    if refs.len() != items.len() {
        v.fail(Label::L1);
    }
    Some(refs)
}

/// V8, L4 and V10 for `.size_hours`.
fn size_hours(block: &Block, v: &mut Validation) -> Option<u32> {
    let Value::Integer(n) = block.value(".size_hours")? else {
        v.fail(Label::V8);
        return None;
    };
    let hours = n
        .to_i64()
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| (1..=MAX_NUMBER).contains(n));
    match hours {
        None => v.fail(Label::L4),
        Some(h) if h > 8 => {
            v.warnings.insert(Label::V10);
        }
        Some(_) => {}
    }
    hours
}

/// V8 and L2 for `.holds`.
fn holds(block: &Block, v: &mut Validation) -> BTreeSet<String> {
    match block.value(".holds") {
        None => BTreeSet::new(),
        Some(Value::List(items)) => {
            if items.iter().any(String::is_empty) {
                v.fail(Label::L2);
            }
            items.iter().filter(|i| !i.is_empty()).cloned().collect()
        }
        Some(_) => {
            v.fail(Label::V8);
            BTreeSet::new()
        }
    }
}

/// V8 and L3 for `.meters`.
fn meters(block: &Block, v: &mut Validation) -> Vec<MeterClaim> {
    match block.value(".meters") {
        None => Vec::new(),
        Some(Value::List(items)) => {
            let claims: Vec<MeterClaim> =
                items.iter().filter_map(|i| MeterClaim::parse(i)).collect();
            if claims.len() != items.len() {
                v.fail(Label::L3);
            }
            claims
        }
        Some(_) => {
            v.fail(Label::V8);
            Vec::new()
        }
    }
}

/// V8 for `.status`.
fn status(block: &Block, v: &mut Validation) -> Option<Status> {
    block
        .value(".status")
        .and_then(|value| one_of(value, Status::parse, Label::V8, v))
}

/// A string that must be one of a set of values: anything else, or a value
/// that is not a string, is labelled `rule`.
fn one_of<T>(
    value: &Value,
    parse: fn(&str) -> Option<T>,
    rule: Label,
    v: &mut Validation,
) -> Option<T> {
    let found = match value {
        Value::String(text) => parse(text),
        _ => None,
    };
    if found.is_none() {
        v.fail(rule);
    }
    found
}

/// A format name: `issue-dag/` followed by a number as in rule L1.
fn is_format_name(text: &str) -> bool {
    text.strip_prefix("issue-dag/")
        .and_then(parse_number)
        .is_some()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::label::Label::{self, C4, C7, C8, V5};
    use crate::reference::IssueRef;
    use crate::{Judgement, admit};

    #[test]
    fn version_three_accepts_an_optional_deferral_and_preserves_version_two() {
        let v3 = body(&[".dag: issue-dag/3", ".deferred: Waiting for review"]);
        let Judgement::Valid { record, .. } = admit(&v3, None) else {
            panic!("version-three task with a reason should decode");
        };
        assert_eq!(record.version(), "issue-dag/3");
        assert_eq!(record.deferred.as_deref(), Some("Waiting for review"));
        assert_eq!(violations(&[".deferred: Waiting for review"]), [Label::V2]);
    }

    #[test]
    fn version_three_rejects_a_blank_or_non_string_deferral() {
        let cases = [r#".deferred: "  ""#, ".deferred: [waiting]"];
        for reason in cases {
            let Judgement::Invalid(result) = admit(&body(&[".dag: issue-dag/3", reason]), None)
            else {
                panic!("invalid deferral must be refused: {reason}");
            };
            let labels: Vec<&str> = result
                .violations
                .iter()
                .map(|label| label.as_str())
                .collect();
            assert_eq!(labels, ["V13"], "{reason}");
        }
    }

    const TASK: [&str; 5] = [
        ".dag: issue-dag/2",
        ".id: o/r#1",
        ".kind: task",
        ".type: feature",
        ".blocked_by: []",
    ];

    /// A body whose block is the lines of `TASK` without the keys `lines`
    /// sets, followed by `lines`.
    fn body(lines: &[&str]) -> String {
        let keys: Vec<&str> = lines
            .iter()
            .filter_map(|l| l.split(':').next())
            .map(str::trim)
            .collect();
        let mut block: Vec<&str> = TASK
            .iter()
            .copied()
            .filter(|l| !keys.contains(&l.split(':').next().unwrap_or_default()))
            .collect();
        block.extend_from_slice(lines);
        format!("```yaml\n{}\n```\n\nFree text.\n", block.join("\n"))
    }

    fn judge(lines: &[&str]) -> Judgement {
        let address = IssueRef::parse("o/r#1").expect("a reference");
        admit(&body(lines), Some(&address))
    }

    fn violations(lines: &[&str]) -> Vec<Label> {
        match judge(lines) {
            Judgement::Invalid(v) => v.violations.into_iter().collect(),
            other => panic!("expected an invalid document, got {other:?}"),
        }
    }

    #[test]
    fn the_base_task_is_valid() {
        assert!(matches!(judge(&[]), Judgement::Valid { .. }));
    }

    #[test]
    fn a_repeated_key_is_judged_by_no_other_rule() {
        for lines in [
            &[".type: feature", ".type: zzz"][..],
            &[".type: [bug]", ".type: chore"],
            &[".blocked_by: [#2]", ".blocked_by: o/r#3"],
            &[".size_hours: 0", ".size_hours: x"],
            &[".holds: [a,,b]", ".holds: c"],
            &[".meters: [gpu:2]", ".meters: [gpu*0]"],
            &[".status: done", ".status: [active]"],
            &[".id: #1", ".id: 1"],
            &[".id: o/r#2", ".id: o/r#2"],
            &[".kind: epic", ".kind: [task]"],
            &[".children: []", ".children: []"],
            &[".bogus: 1", ".bogus: 2"],
        ] {
            assert_eq!(violations(lines), [C7], "{lines:?}");
        }
    }

    #[test]
    fn a_repeated_key_counts_as_present() {
        // `.blocked_by` is required of a task: repeated, it is present, so
        // there is no V5, even when one of its lines gives no value (C8).
        assert_eq!(
            violations(&[".blocked_by: [o/r#2", ".blocked_by: []"]),
            [C7, C8]
        );
        assert_eq!(
            violations(&[".blocked_by: [o/r#2", ".blocked_by: [o/r#3"]),
            [C7, C8]
        );
    }

    #[test]
    fn a_single_unterminated_line_leaves_its_key_absent() {
        assert_eq!(violations(&[".blocked_by: [o/r#2"]), [C8, V5]);
    }

    #[test]
    fn two_dag_lines_are_c7_alone() {
        assert_eq!(
            violations(&[".dag: issue-dag/2", ".dag: issue-dag/3"]),
            [C7]
        );
        assert_eq!(violations(&[".dag: issue-dag/3", ".dag: foo"]), [C7]);
    }

    #[test]
    fn a_repeated_dag_leaves_the_version_unknown_so_c7_is_the_only_violation() {
        assert_eq!(
            violations(&[".dag: issue-dag/3", ".dag: issue-dag/3", ".kind: epic"]),
            [C7]
        );
        let without_id =
            body(&[".dag: issue-dag/2", ".dag: issue-dag/2"]).replace(".id: o/r#1\n", "");
        match admit(&without_id, None) {
            Judgement::Invalid(v) => assert_eq!(v.violations.into_iter().collect::<Vec<_>>(), [C7]),
            other => panic!("expected an invalid document, got {other:?}"),
        }
    }

    #[test]
    fn another_repeated_key_is_judged_per_key() {
        assert_eq!(
            violations(&[".kind: task", ".kind: task", ".status: done"]),
            [C7, Label::V8]
        );
    }

    #[test]
    fn c4_is_still_the_only_violation() {
        assert_eq!(
            violations(&[".dag: issue-dag/2", ".dag: issue-dag/3", "area: a\u{2028}b"]),
            [C4]
        );
    }

    #[test]
    fn an_invalid_document_has_no_warnings() {
        match judge(&[".size_hours: 9", ".status: done"]) {
            Judgement::Invalid(v) => {
                assert_eq!(v.warnings, BTreeSet::new());
                assert_eq!(v.violations, BTreeSet::from([Label::V8]));
            }
            other => panic!("expected an invalid document, got {other:?}"),
        }
        match judge(&[".size_hours: 9"]) {
            Judgement::Valid { warnings, .. } => {
                assert_eq!(warnings, BTreeSet::from([Label::V10]));
            }
            other => panic!("expected a valid document, got {other:?}"),
        }
    }
}
