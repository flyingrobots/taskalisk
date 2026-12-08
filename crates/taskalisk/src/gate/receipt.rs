//! The review receipt (`taskalisk.review_receipt` 1.0.0 or 1.1.0): a reviewer's
//! decision pinned to one head SHA of one pull request, posted as a pull
//! request comment. Version 1.1.0 also declares the review's scope and the
//! findings it left unadjudicated (flyingrobots/taskalisk#313).
//!
//! The comment's first line is exactly `<!-- taskalisk.review_receipt -->`; the next is a fence that
//! opens a JSON block holding the receipt object, which ends at the next
//! fence; prose may follow. A comment that holds the marker anywhere (in
//! any case or spacing) but is not exactly that layout, whose receipt is
//! not exactly the schema's object, or that names another pull request, is
//! malformed and never a decision: it may hold a decision the command
//! cannot read (fail closed). A comment without the marker is not a
//! receipt.

use issue_dag_core::IssueRef;
use serde_json::Value;

/// The marker name: every review receipt comment's first line is exactly
/// `<!-- taskalisk.review_receipt -->`.
pub const NAME: &str = "taskalisk.review_receipt";

/// The decisions a receipt can hold.
pub const DECISIONS: [&str; 5] = [
    "READY",
    "CHANGES_REQUIRED",
    "INVESTIGATION_REQUIRED",
    "BLOCKED",
    "REFERRAL",
];

/// A well-formed receipt for the pull request read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    /// The head SHA it covers.
    pub head: String,
    /// Its decision, one of [`DECISIONS`].
    pub decision: String,
    /// What the review covered, `full` or `delta` (version 1.1.0); `None`
    /// for a 1.0.0 receipt, which declares no scope.
    pub scope: Option<String>,
    /// The findings not yet adjudicated (version 1.1.0); `None` for 1.0.0.
    pub open_findings: Option<u64>,
}

/// The scopes a 1.1.0 receipt can declare: the complete candidate, or only
/// the change since an earlier review.
pub const SCOPES: [&str; 2] = ["full", "delta"];

/// What one comment is.
#[derive(Debug, PartialEq, Eq)]
pub enum Parsed {
    /// No marker anywhere.
    NotReceipt,
    /// The marker somewhere, with no well-formed receipt for this pull
    /// request.
    Malformed,
    /// A well-formed receipt for this pull request.
    Receipt(Receipt),
}

pub fn is_sha(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Whether `body` holds the marker anywhere: an HTML comment whose text is
/// `taskalisk.review_receipt`, in any case and with any spacing.
fn holds_marker(body: &str, name: &str) -> bool {
    body.match_indices("<!--").any(|(at, open)| {
        let inside = body[at + open.len()..].trim_start();
        inside
            .get(..name.len())
            .is_some_and(|found| found.eq_ignore_ascii_case(name))
            && inside[name.len()..].trim_start().starts_with("-->")
    })
}

/// What one comment holds for one marker name.
#[derive(Debug, PartialEq, Eq)]
pub enum Block {
    /// No marker of that name anywhere.
    Unmarked,
    /// The marker somewhere, but not a JSON object in the marker layout.
    Malformed,
    /// A JSON object in the marker layout, every key unique at any depth.
    Object(serde_json::Map<String, Value>),
}

/// Read one comment `body` as a marker block named `name`: the first line
/// is exactly `<!-- name -->`, the next a fence that opens a JSON block
/// holding one object, which ends at the next fence. The review receipt
/// and the finding disposition (flyingrobots/taskalisk#316) share this
/// layout and its fail-closed rules.
pub fn block(body: &str, name: &str) -> Block {
    let mut lines = body.lines().map(str::trim_end);
    if lines.next() != Some(format!("<!-- {name} -->").as_str()) {
        return if holds_marker(body, name) {
            Block::Malformed
        } else {
            Block::Unmarked
        };
    }
    if lines.next() != Some("```json") {
        return Block::Malformed;
    }
    let mut text = String::new();
    let mut closed = false;
    for line in lines {
        if line == "```" {
            closed = true;
            break;
        }
        text.push_str(line);
        text.push('\n');
    }
    match serde_json::from_str::<Unique>(&text) {
        Ok(Unique(Value::Object(object))) if closed => Block::Object(object),
        _ => Block::Malformed,
    }
}

/// Read one comment `body` as a receipt for `pull_request`.
pub fn parse(body: &str, pull_request: &IssueRef) -> Parsed {
    match block(body, NAME) {
        Block::Unmarked => Parsed::NotReceipt,
        Block::Malformed => Parsed::Malformed,
        Block::Object(object) => {
            receipt(&object, pull_request).map_or(Parsed::Malformed, Parsed::Receipt)
        }
    }
}

/// A JSON value read with every object key unique, at any depth: a
/// repeated key reads as its last value in some parsers and its first in
/// others, so a receipt with one has no single meaning.
struct Unique(Value);

impl<'de> serde::Deserialize<'de> for Unique {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(UniqueVisitor).map(Unique)
    }
}

struct UniqueVisitor;

impl<'de> serde::de::Visitor<'de> for UniqueVisitor {
    type Value = Value;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("JSON with unique object keys")
    }

    fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
        Ok(Value::from(v))
    }

    fn visit_str<E>(self, v: &str) -> Result<Value, E> {
        Ok(Value::String(v.to_owned()))
    }

    fn visit_string<E>(self, v: String) -> Result<Value, E> {
        Ok(Value::String(v))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_none<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut items = Vec::new();
        while let Some(Unique(item)) = seq.next_element()? {
            items.push(item);
        }
        Ok(Value::Array(items))
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut object = serde_json::Map::new();
        while let Some((key, Unique(value))) = map.next_entry::<String, Unique>()? {
            if object.contains_key(&key) {
                return Err(serde::de::Error::custom(format!("duplicate key {key}")));
            }
            object.insert(key, value);
        }
        Ok(Value::Object(object))
    }
}

fn receipt(object: &serde_json::Map<String, Value>, pull_request: &IssueRef) -> Option<Receipt> {
    let schema = object.get("_schema")?.as_object()?;
    if schema.len() != 2 || schema.get("id")?.as_str()? != "taskalisk.review_receipt" {
        return None;
    }
    let scoped = match schema.get("version")?.as_str()? {
        "1.0.0" => false,
        "1.1.0" => true,
        _ => return None,
    };
    let keys: &[&str] = if scoped {
        &[
            "_schema",
            "pull_request",
            "head",
            "decision",
            "scope",
            "open_findings",
        ]
    } else {
        &["_schema", "pull_request", "head", "decision"]
    };
    if object.len() != keys.len() || !keys.iter().all(|key| object.contains_key(*key)) {
        return None;
    }
    let named = IssueRef::parse(object["pull_request"].as_str()?)?;
    let head = object["head"].as_str().filter(|head| is_sha(head))?;
    let decision = object["decision"]
        .as_str()
        .filter(|decision| DECISIONS.contains(decision))?;
    let (scope, open_findings) = if scoped {
        let scope = object["scope"]
            .as_str()
            .filter(|scope| SCOPES.contains(scope))?;
        (
            Some(scope.to_owned()),
            Some(object["open_findings"].as_u64()?),
        )
    } else {
        (None, None)
    };
    (named == *pull_request).then(|| Receipt {
        head: head.to_owned(),
        decision: decision.to_owned(),
        scope,
        open_findings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MARKER: &str = "<!-- taskalisk.review_receipt -->";

    fn pr() -> IssueRef {
        IssueRef::parse("o/r#5").expect("a reference")
    }

    const HEAD: &str = "1111111111111111111111111111111111111111";

    fn body(object: &str) -> String {
        format!("{MARKER}\n```json\n{object}\n```\nprose")
    }

    #[test]
    fn a_receipt_for_this_pull_request_is_read() {
        let object = format!(
            r#"{{"_schema":{{"id":"taskalisk.review_receipt","version":"1.0.0"}},"pull_request":"O/R#5","head":"{HEAD}","decision":"READY"}}"#
        );
        assert_eq!(
            parse(&body(&object), &pr()),
            Parsed::Receipt(Receipt {
                head: HEAD.to_owned(),
                decision: "READY".to_owned(),
                scope: None,
                open_findings: None,
            })
        );
    }

    #[test]
    fn a_crlf_body_is_read_like_lf() {
        let object = format!(
            r#"{{"_schema":{{"id":"taskalisk.review_receipt","version":"1.0.0"}},"pull_request":"o/r#5","head":"{HEAD}","decision":"BLOCKED"}}"#
        );
        let text = body(&object).replace('\n', "\r\n");
        assert!(matches!(parse(&text, &pr()), Parsed::Receipt(_)));
    }

    #[test]
    fn an_extra_key_another_version_or_an_unclosed_fence_is_malformed() {
        let extra = format!(
            r#"{{"_schema":{{"id":"taskalisk.review_receipt","version":"1.0.0"}},"pull_request":"o/r#5","head":"{HEAD}","decision":"READY","note":"x"}}"#
        );
        let version = format!(
            r#"{{"_schema":{{"id":"taskalisk.review_receipt","version":"2.0.0"}},"pull_request":"o/r#5","head":"{HEAD}","decision":"READY"}}"#
        );
        let upper = format!(
            r#"{{"_schema":{{"id":"taskalisk.review_receipt","version":"1.0.0"}},"pull_request":"o/r#5","head":"{}","decision":"READY"}}"#,
            HEAD.replace('1', "A")
        );
        for text in [body(&extra), body(&version), body(&upper)] {
            assert_eq!(parse(&text, &pr()), Parsed::Malformed, "{text}");
        }
        assert_eq!(
            parse(&format!("{MARKER}\n```json\n{{}}"), &pr()),
            Parsed::Malformed
        );
        assert_eq!(parse(&format!("{MARKER}\n{{}}"), &pr()), Parsed::Malformed);
    }

    /// flyingrobots/taskalisk#313: version 1.1.0 declares the review's
    /// scope and the findings not yet adjudicated; 1.0.0 declares neither.
    #[test]
    fn a_1_1_0_receipt_declares_its_scope_and_open_findings() {
        let object = format!(
            r#"{{"_schema":{{"id":"taskalisk.review_receipt","version":"1.1.0"}},"pull_request":"o/r#5","head":"{HEAD}","decision":"READY","scope":"delta","open_findings":3}}"#
        );
        assert_eq!(
            parse(&body(&object), &pr()),
            Parsed::Receipt(Receipt {
                head: HEAD.to_owned(),
                decision: "READY".to_owned(),
                scope: Some("delta".to_owned()),
                open_findings: Some(3),
            })
        );
        let old = format!(
            r#"{{"_schema":{{"id":"taskalisk.review_receipt","version":"1.0.0"}},"pull_request":"o/r#5","head":"{HEAD}","decision":"READY"}}"#
        );
        let Parsed::Receipt(found) = parse(&body(&old), &pr()) else {
            panic!("a 1.0.0 receipt is read");
        };
        assert_eq!((found.scope, found.open_findings), (None, None));
    }

    /// A 1.1.0 receipt without its scope or findings, with another scope, a
    /// negative or fractional count, or a 1.0.0 receipt that carries them,
    /// is malformed.
    #[test]
    fn a_1_1_0_receipt_must_hold_exactly_its_members() {
        let head = format!(r#""pull_request":"o/r#5","head":"{HEAD}","decision":"READY""#);
        let v11 = r#""_schema":{"id":"taskalisk.review_receipt","version":"1.1.0"}"#;
        let v10 = r#""_schema":{"id":"taskalisk.review_receipt","version":"1.0.0"}"#;
        for object in [
            format!("{{{v11},{head}}}"),
            format!(r#"{{{v11},{head},"scope":"full"}}"#),
            format!(r#"{{{v11},{head},"open_findings":0}}"#),
            format!(r#"{{{v11},{head},"scope":"partial","open_findings":0}}"#),
            format!(r#"{{{v11},{head},"scope":"full","open_findings":-1}}"#),
            format!(r#"{{{v11},{head},"scope":"full","open_findings":1.5}}"#),
            format!(r#"{{{v11},{head},"scope":"FULL","open_findings":0}}"#),
            format!(r#"{{{v10},{head},"scope":"full","open_findings":0}}"#),
        ] {
            assert_eq!(parse(&body(&object), &pr()), Parsed::Malformed, "{object}");
        }
    }

    /// Re-review F-8: JSON with a repeated key reads as its last value in
    /// some parsers and its first in others, so a receipt with one is
    /// malformed, at any depth.
    #[test]
    fn a_receipt_with_a_duplicate_key_is_malformed() {
        let decision = format!(
            r#"{{"_schema":{{"id":"taskalisk.review_receipt","version":"1.0.0"}},"pull_request":"o/r#5","head":"{HEAD}","decision":"BLOCKED","decision":"READY"}}"#
        );
        let nested = format!(
            r#"{{"_schema":{{"id":"taskalisk.review_receipt","version":"9.9.9","version":"1.0.0"}},"pull_request":"o/r#5","head":"{HEAD}","decision":"READY"}}"#
        );
        for text in [body(&decision), body(&nested)] {
            assert_eq!(parse(&text, &pr()), Parsed::Malformed, "{text}");
        }
    }

    /// Round 3 F5 (fail closed): a comment that holds the marker anywhere
    /// but not as a receipt can be read may be a decision the command cannot
    /// read, so it is malformed, never "not a receipt". The schema's id
    /// alone, outside an HTML comment, is no marker.
    #[test]
    fn a_marker_anywhere_but_as_a_readable_receipt_is_malformed() {
        for text in [
            format!("> {MARKER}"),
            format!("\n{MARKER}"),
            format!(" {MARKER}"),
            format!("\u{feff}{MARKER}"),
            format!("## Review\n{MARKER}"),
            "<!--taskalisk.review_receipt-->".to_owned(),
            "Quoted: <!--  TASKALISK.review_receipt\n-->".to_owned(),
        ] {
            assert_eq!(parse(&text, &pr()), Parsed::Malformed, "{text:?}");
        }
        for text in [
            "",
            "The `taskalisk.review_receipt` schema",
            "<!-- taskalisk.review_receipts -->",
            "<!-- other -->",
        ] {
            assert_eq!(parse(text, &pr()), Parsed::NotReceipt, "{text:?}");
        }
    }
}
