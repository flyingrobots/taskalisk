//! Compares an RFC's task table with the issues drafted from it, without I/O
//! (flyingrobots/taskalisk#239).
//!
//! Each issue drafted by `taskalisk rfc` carries the row's marker in its
//! `rfc` note and the row's hash in its `rfc_row_sha256` note. An issue whose
//! marker names this RFC is matched to the row with that marker. Each row is
//! then reported once per issue that carries its marker, or once as unfiled,
//! and each issue whose row the table no longer has is reported as removed.
//! Issue text is data: only a marker that names this RFC and a hash of the
//! right shape are read from it, and no other text of a body is reported.

use std::collections::BTreeMap;

use issue_dag_core::{IssueRef, Parse, Repo, Value as Entry, parse};
use serde_json::{Value, json};

use super::draft::{Failure, Mark};

/// One issue of the issues file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub number: u64,
    pub body: String,
}

/// Reads the issues file: a JSON array of objects, each with a positive
/// integer `number` and a string `body`. Other keys are ignored, so the
/// output of `gh issue list --json number,body` is accepted as printed.
pub fn issues(text: &str) -> Result<Vec<Issue>, Failure> {
    let invalid = |problem: String| Failure {
        code: "rfc.issues_invalid",
        problem,
        detail: None,
    };
    let value: Value = serde_json::from_str(text)
        .map_err(|e| invalid(format!("the issues file is not JSON: {e}")))?;
    let items = value
        .as_array()
        .ok_or_else(|| invalid("the issues file is not a JSON array".to_owned()))?;
    items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let number = item["number"].as_u64().filter(|n| *n > 0);
            let body = item["body"].as_str();
            match (number, body) {
                (Some(number), Some(body)) => Ok(Issue {
                    number,
                    body: body.to_owned(),
                }),
                _ => Err(Failure {
                    code: "rfc.issues_invalid",
                    problem: format!(
                        "item {index} of the issues file has no positive number or no string body"
                    ),
                    detail: Some(json!({"index": index})),
                }),
            }
        })
        .collect()
}

/// How a row stands against its issues.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    /// The issue's recorded hash is the row's current hash.
    Current,
    /// The row changed after its issue was drafted.
    Drifted,
    /// No issue carries the row's marker.
    Unfiled,
    /// An issue carries a marker of this RFC that names no row of its table.
    Removed,
}

impl Code {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Current => "rfc.row_current",
            Self::Drifted => "rfc.row_drifted",
            Self::Unfiled => "rfc.row_unfiled",
            Self::Removed => "rfc.row_removed",
        }
    }

    const fn severity(self) -> &'static str {
        match self {
            Self::Current => "info",
            Self::Drifted | Self::Unfiled | Self::Removed => "warning",
        }
    }
}

/// One line of the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub code: Code,
    pub row: Option<String>,
    pub marker: String,
    pub issue: Option<IssueRef>,
    pub recorded_sha256: Option<String>,
    pub current_sha256: Option<String>,
}

impl Report {
    pub fn line(&self, rfc: &str, repo: &Repo) -> serde_json::Map<String, Value> {
        let issue = self.issue.as_ref().map(ToString::to_string);
        let subject = issue.clone().unwrap_or_else(|| self.marker.clone());
        let row = self.row.as_deref().unwrap_or_default();
        let message = match self.code {
            Code::Current => format!("Row {row} is unchanged since its issue was drafted."),
            Code::Drifted => format!("Row {row} changed after its issue was drafted."),
            Code::Unfiled => format!("Row {row} has no issue that carries its marker."),
            Code::Removed => {
                "The issue names a row that the RFC's task table no longer has.".to_owned()
            }
        };
        let fields = json!({
            "code": self.code.as_str(),
            "severity": self.code.severity(),
            "subject": subject,
            "message": message,
            "rfc": rfc,
            "repository": repo.to_string(),
            "row": self.row,
            "marker": self.marker,
            "issue": issue,
            "recorded_sha256": self.recorded_sha256,
            "current_sha256": self.current_sha256,
        });
        match fields {
            Value::Object(map) => map,
            _ => unreachable!("a report is an object"),
        }
    }
}

/// The marker and recorded hash an issue's frontmatter carries for `rfc`,
/// or `None` when it carries no marker of that RFC. A hash that is not 64
/// lowercase hex digits is not recorded.
fn noted(body: &str, rfc: &str) -> Option<(String, Option<String>)> {
    let Parse::Block(block) = parse(body) else {
        return None;
    };
    let Some(Entry::String(marker)) = block.value("rfc") else {
        return None;
    };
    marker.strip_prefix(rfc)?.strip_prefix('#')?;
    let recorded = match block.value("rfc_row_sha256") {
        Some(Entry::String(hash))
            if hash.len() == 64
                && hash
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) =>
        {
            Some(hash.clone())
        }
        _ => None,
    };
    Some((marker.clone(), recorded))
}

/// Reports each row of `marks` in table order, one line per issue that
/// carries its marker (by issue number) or one unfiled line, then each issue
/// whose marker names a row the table lacks, by issue number.
pub fn reports(marks: &[Mark], issues: &[Issue], rfc: &str, repo: &Repo) -> Vec<Report> {
    let mut by_marker: BTreeMap<String, Vec<(u64, Option<String>)>> = BTreeMap::new();
    for issue in issues {
        if let Some((marker, recorded)) = noted(&issue.body, rfc) {
            by_marker
                .entry(marker)
                .or_default()
                .push((issue.number, recorded));
        }
    }
    for filed in by_marker.values_mut() {
        filed.sort_by_key(|(number, _)| *number);
        filed.dedup_by_key(|(number, _)| *number);
    }
    let reference = |number: u64| IssueRef::parse(&format!("{repo}#{number}"));
    let mut out = Vec::new();
    for mark in marks {
        let current = Some(mark.row_sha256.clone());
        match by_marker.remove(&mark.marker) {
            Some(filed) => {
                for (number, recorded) in filed {
                    let code = if recorded.as_deref() == Some(mark.row_sha256.as_str()) {
                        Code::Current
                    } else {
                        Code::Drifted
                    };
                    out.push(Report {
                        code,
                        row: Some(mark.row.clone()),
                        marker: mark.marker.clone(),
                        issue: reference(number),
                        recorded_sha256: recorded,
                        current_sha256: current.clone(),
                    });
                }
            }
            None => out.push(Report {
                code: Code::Unfiled,
                row: Some(mark.row.clone()),
                marker: mark.marker.clone(),
                issue: None,
                recorded_sha256: None,
                current_sha256: current,
            }),
        }
    }
    let mut removed: Vec<(u64, String, Option<String>)> = by_marker
        .into_iter()
        .flat_map(|(marker, filed)| {
            filed
                .into_iter()
                .map(move |(number, recorded)| (number, marker.clone(), recorded))
        })
        .collect();
    removed.sort();
    out.extend(
        removed
            .into_iter()
            .map(|(number, marker, recorded)| Report {
                code: Code::Removed,
                row: None,
                marker,
                issue: reference(number),
                recorded_sha256: recorded,
                current_sha256: None,
            }),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(row: &str, hash: char) -> Mark {
        Mark {
            row: row.to_owned(),
            marker: format!("rfc.md#7/{row}"),
            row_sha256: hash.to_string().repeat(64),
        }
    }

    fn body(marker: &str, hash: &str) -> String {
        format!(
            "```yaml\n.dag: issue-dag/2\n.kind: task\nrfc: {marker}\nrfc_row_sha256: {hash}\n```\n"
        )
    }

    /// A marker of another RFC whose path begins with this one's is not
    /// this RFC's marker.
    #[test]
    fn a_marker_must_name_this_rfc_exactly() {
        assert_eq!(noted(&body("rfc.md.old#7/1", "a"), "rfc.md"), None);
        assert_eq!(
            noted(&body("rfc.md#7/1", &"a".repeat(64)), "rfc.md"),
            Some(("rfc.md#7/1".to_owned(), Some("a".repeat(64))))
        );
    }

    /// A hash that is not 64 lowercase hex digits is not recorded, so its
    /// issue is drifted, never current.
    #[test]
    fn a_malformed_hash_is_drifted() {
        let repo = Repo::parse("o/r").expect("a repository");
        let issues = [Issue {
            number: 3,
            body: body("rfc.md#7/1", &"A".repeat(64)),
        }];
        let found = reports(&[mark("1", 'a')], &issues, "rfc.md", &repo);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].code, Code::Drifted);
        assert_eq!(found[0].recorded_sha256, None);
    }

    /// Two issues for one row each get a line; neither row is unfiled.
    #[test]
    fn two_issues_for_one_row_are_each_reported() {
        let repo = Repo::parse("o/r").expect("a repository");
        let issues = [
            Issue {
                number: 9,
                body: body("rfc.md#7/1", &"b".repeat(64)),
            },
            Issue {
                number: 4,
                body: body("rfc.md#7/1", &"a".repeat(64)),
            },
        ];
        let found = reports(&[mark("1", 'a')], &issues, "rfc.md", &repo);
        let codes: Vec<_> = found
            .iter()
            .map(|r| (r.code, r.issue.as_ref().map(ToString::to_string)))
            .collect();
        assert_eq!(
            codes,
            [
                (Code::Current, Some("o/r#4".to_owned())),
                (Code::Drifted, Some("o/r#9".to_owned())),
            ]
        );
    }
}
