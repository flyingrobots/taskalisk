//! Reads an RFC's task table and drafts one task issue per row, without I/O.
//!
//! The task table is the one table whose header names a Task, a Depends on
//! and a Done when column. Each row becomes a body from the canonical task
//! template whose frontmatter omits `.id`, so `taskalisk create` can file it.

use std::collections::{BTreeMap, BTreeSet};

use issue_dag_core::{IssueRef, Repo};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde_json::{Value, json};

use crate::sha256;

const TEMPLATE: &str = include_str!("../../../../skills/taskalisk/templates/issue/task.md");

/// Why no drafts could be made.
#[derive(Debug, PartialEq, Eq)]
pub struct Failure {
    pub code: &'static str,
    pub problem: String,
    pub detail: Option<Value>,
}

impl Failure {
    fn new(code: &'static str, problem: impl Into<String>, detail: Option<Value>) -> Self {
        Self {
            code,
            problem: problem.into(),
            detail,
        }
    }
}

/// What to draft: the RFC's text, the path its marker names, the repository
/// the drafts are for, and the rows already filed.
pub struct Request<'a> {
    pub text: &'a str,
    pub path: &'a str,
    pub repo: &'a Repo,
    pub filed: &'a BTreeMap<String, IssueRef>,
}

/// One drafted row.
#[derive(Debug)]
pub struct Draft {
    pub row: String,
    pub marker: String,
    pub row_sha256: String,
    pub title: String,
    pub blocked_by: BTreeSet<IssueRef>,
    pub waits_on_rows: Vec<String>,
    pub unresolved: Vec<String>,
    pub body: String,
}

impl Draft {
    pub fn line(&self, rfc: &str, repo: &Repo) -> serde_json::Map<String, Value> {
        let fields = json!({
            "rfc": rfc,
            "row": self.row,
            "marker": self.marker,
            "row_sha256": self.row_sha256,
            "repository": repo.to_string(),
            "title": self.title,
            "blocked_by": self.blocked_by.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "waits_on_rows": self.waits_on_rows,
            "unresolved": self.unresolved,
            "ready": self.waits_on_rows.is_empty() && self.unresolved.is_empty(),
            "body": self.body,
        });
        match fields {
            Value::Object(map) => map,
            _ => unreachable!("a draft is an object"),
        }
    }
}

/// One cell: its Markdown source and its plain text.
#[derive(Clone, Debug, Default)]
struct Cell {
    source: String,
    text: String,
    /// The plain text of a strong span that opens the cell.
    lead: Option<String>,
    /// The opening strong span has ended.
    lead_closed: bool,
}

#[derive(Debug, Default)]
struct Table {
    section: Option<String>,
    header: Vec<Cell>,
    rows: Vec<Vec<Cell>>,
}

/// The tables of a document, each with the number of the heading above it.
fn tables(text: &str) -> Vec<Table> {
    let mut tables = Vec::new();
    let mut section: Option<String> = None;
    let mut heading: Option<String> = None;
    let mut table: Option<Table> = None;
    let mut in_head = false;
    let mut row: Vec<Cell> = Vec::new();
    let mut cell: Option<(Cell, usize)> = None;
    let mut strong_depth = 0usize;
    for (event, range) in Parser::new_ext(text, Options::ENABLE_TABLES).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { .. }) => heading = Some(String::new()),
            Event::End(TagEnd::Heading(_)) => {
                section = heading.take().and_then(|text| section_number(&text));
            }
            Event::Start(Tag::Table(_)) => {
                table = Some(Table {
                    section: section.clone(),
                    ..Table::default()
                });
            }
            Event::End(TagEnd::Table) => tables.extend(table.take()),
            Event::Start(Tag::TableHead) => in_head = true,
            Event::End(TagEnd::TableHead) => {
                in_head = false;
                if let Some(table) = table.as_mut() {
                    table.header = std::mem::take(&mut row);
                }
            }
            Event::Start(Tag::TableRow) => row.clear(),
            Event::End(TagEnd::TableRow) => {
                if let Some(table) = table.as_mut().filter(|_| !in_head) {
                    table.rows.push(std::mem::take(&mut row));
                }
            }
            Event::Start(Tag::TableCell) => {
                cell = Some((
                    Cell {
                        source: unescape_pipes(text[range].trim()),
                        ..Cell::default()
                    },
                    0,
                ));
            }
            Event::End(TagEnd::TableCell) => {
                if let Some((mut done, _)) = cell.take() {
                    done.text = collapse(&done.text);
                    done.lead = done.lead.map(|lead| collapse(&lead));
                    row.push(done);
                }
            }
            Event::Start(Tag::Strong) => {
                if let Some((cell, events)) = cell.as_mut()
                    && *events == 0
                    && cell.lead.is_none()
                {
                    cell.lead = Some(String::new());
                }
                strong_depth += 1;
                if let Some((_, events)) = cell.as_mut() {
                    *events += 1;
                }
            }
            Event::End(TagEnd::Strong) => {
                strong_depth = strong_depth.saturating_sub(1);
                if let Some((cell, _)) = cell.as_mut()
                    && strong_depth == 0
                    && cell.lead.is_some()
                {
                    cell.lead_closed = true;
                }
            }
            Event::Text(part) | Event::Code(part) => {
                if let Some(heading) = heading.as_mut() {
                    heading.push_str(&part);
                }
                if let Some((cell, events)) = cell.as_mut() {
                    cell.text.push_str(&part);
                    if strong_depth > 0
                        && !cell.lead_closed
                        && let Some(lead) = cell.lead.as_mut()
                    {
                        lead.push_str(&part);
                    }
                    *events += 1;
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if let Some((cell, _)) = cell.as_mut() {
                    cell.text.push(' ');
                }
            }
            _ => {}
        }
    }
    tables
}

/// A heading's leading number, such as `7` for "7. Order of work".
fn section_number(heading: &str) -> Option<String> {
    let number: String = heading
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let number = number.trim_end_matches('.');
    (!number.is_empty()).then(|| number.to_owned())
}

fn unescape_pipes(source: &str) -> String {
    source.replace("\\|", "|")
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The columns of a task table.
struct Columns {
    row: Option<usize>,
    task: usize,
    depends: usize,
    done: usize,
}

fn columns(header: &[Cell]) -> Option<Columns> {
    let find = |names: &[&str]| {
        header
            .iter()
            .position(|cell| names.contains(&cell.text.trim().to_lowercase().as_str()))
    };
    Some(Columns {
        row: find(&["#", "row", "no.", "id"]),
        task: find(&["task"])?,
        depends: find(&["depends on"])?,
        done: find(&["done when"])?,
    })
}

/// A row reference in a Depends-on token: the token itself, or the token
/// after a leading "task" or "row".
fn row_named<'a>(token: &str, rows: &'a BTreeSet<String>) -> Option<&'a String> {
    let lower = token.to_lowercase();
    let candidates = [
        lower.as_str(),
        lower.strip_prefix("task ").unwrap_or_default(),
        lower.strip_prefix("row ").unwrap_or_default(),
    ];
    candidates
        .into_iter()
        .filter(|c| !c.is_empty())
        .find_map(|c| rows.iter().find(|row| row.to_lowercase() == c.trim()))
}

enum Prerequisite {
    Row(String),
    Issue(IssueRef),
    Unresolved(String),
}

fn prerequisites(cell: &Cell, rows: &BTreeSet<String>, repo: &Repo) -> Vec<Prerequisite> {
    cell.text
        .split([',', ';'])
        .map(|token| token.trim().trim_end_matches('.').trim())
        .filter(|token| {
            !matches!(
                token.to_lowercase().as_str(),
                "" | "none" | "-" | "\u{2014}" | "\u{2013}" | "n/a"
            )
        })
        .map(|token| {
            let issue = || {
                IssueRef::parse(token).or_else(|| {
                    token
                        .strip_prefix('#')
                        .and_then(|number| IssueRef::parse(&format!("{repo}#{number}")))
                })
            };
            row_named(token, rows).map_or_else(
                || {
                    issue().map_or_else(
                        || Prerequisite::Unresolved(token.to_owned()),
                        Prerequisite::Issue,
                    )
                },
                |row| Prerequisite::Row(row.clone()),
            )
        })
        .collect()
}

/// The task table's rows, keyed by row, in table order, with the rows each depends on.
struct Rows {
    order: Vec<String>,
    cells: BTreeMap<String, Vec<Cell>>,
    depends: BTreeMap<String, Vec<Prerequisite>>,
}

fn task_table(text: &str) -> Result<(Table, Columns), Failure> {
    let mut found: Vec<(Table, Columns)> = tables(text)
        .into_iter()
        .filter_map(|table| columns(&table.header).map(|columns| (table, columns)))
        .collect();
    match found.len() {
        0 => Err(Failure::new(
            "rfc.no_task_table",
            "the RFC has no table with Task, Depends on and Done when columns",
            None,
        )),
        1 => Ok(found.remove(0)),
        count => Err(Failure::new(
            "rfc.task_tables_ambiguous",
            format!("the RFC has {count} tables with Task, Depends on and Done when columns"),
            Some(json!({"tables": count})),
        )),
    }
}

fn rows(table: &Table, columns: &Columns, repo: &Repo) -> Result<Rows, Failure> {
    let mut order = Vec::new();
    let mut cells = BTreeMap::new();
    for (index, row) in table.rows.iter().enumerate() {
        let id = columns
            .row
            .and_then(|column| row.get(column))
            .map(|cell| cell.text.trim().to_owned())
            .filter(|id| !id.is_empty())
            .unwrap_or_else(|| (index + 1).to_string());
        if cells.insert(id.clone(), row.clone()).is_some() {
            return Err(Failure::new(
                "rfc.duplicate_row",
                format!("the task table names row {id} twice"),
                Some(json!({"row": id})),
            ));
        }
        order.push(id);
    }
    let names: BTreeSet<String> = order.iter().cloned().collect();
    let depends = order
        .iter()
        .map(|id| {
            let cell = cells[id].get(columns.depends).cloned().unwrap_or_default();
            (id.clone(), prerequisites(&cell, &names, repo))
        })
        .collect();
    Ok(Rows {
        order,
        cells,
        depends,
    })
}

/// The rows in filing order: each after the rows it depends on, otherwise
/// in table order. A cycle names the rows that cannot be ordered.
fn filing_order(rows: &Rows) -> Result<Vec<String>, Failure> {
    let position: BTreeMap<&String, usize> = rows
        .order
        .iter()
        .enumerate()
        .map(|(i, id)| (id, i))
        .collect();
    let mut waiting: BTreeMap<&String, BTreeSet<&String>> = rows
        .order
        .iter()
        .map(|id| {
            let on = rows.depends[id]
                .iter()
                .filter_map(|p| match p {
                    Prerequisite::Row(row) => Some(row),
                    _ => None,
                })
                .collect();
            (id, on)
        })
        .collect();
    let mut placed = Vec::new();
    while let Some(next) = waiting
        .iter()
        .filter(|(_, on)| on.is_empty())
        .map(|(id, _)| *id)
        .min_by_key(|id| position[id])
    {
        waiting.remove(next);
        for on in waiting.values_mut() {
            on.remove(next);
        }
        placed.push(next.clone());
    }
    if waiting.is_empty() {
        return Ok(placed);
    }
    let mut stuck: Vec<&String> = waiting.keys().copied().collect();
    stuck.sort_by_key(|id| position[id]);
    Err(Failure::new(
        "rfc.cycle",
        format!(
            "the task table's Depends on column has a cycle through rows {}",
            stuck
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Some(json!({"rows": stuck})),
    ))
}

/// A title from the Task cell: its opening strong text, else the whole cell,
/// without a final full stop.
fn title(cell: &Cell) -> String {
    let text = cell
        .lead
        .as_deref()
        .filter(|lead| !lead.is_empty())
        .unwrap_or(&cell.text);
    text.trim().trim_end_matches('.').trim().to_owned()
}

fn frontmatter(blocked_by: &BTreeSet<IssueRef>, marker: &str, hash: &str) -> String {
    let refs: Vec<String> = blocked_by.iter().map(ToString::to_string).collect();
    format!(
        "```yaml\n.dag: issue-dag/2\n.kind: task\n.type: task\n.blocked_by: [{}]\n.size_hours: 2\nrfc: {marker}\nrfc_row_sha256: {hash}\n```\n",
        refs.join(", ")
    )
}

/// The canonical task template without its issue-form header, its
/// frontmatter and its comment: the sections, each heading with its lines.
fn template_sections() -> Vec<(String, String)> {
    let body = TEMPLATE
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map_or(TEMPLATE, |(_, rest)| rest);
    let start = body.find("\n## ").map_or(body.len(), |at| at + 1);
    let mut sections: Vec<(String, String)> = Vec::new();
    for line in body[start..].lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            sections.push((heading.to_owned(), String::new()));
        } else if let Some((_, lines)) = sections.last_mut() {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    sections
}

struct Filled<'a> {
    outcome: &'a str,
    prerequisites: Vec<String>,
    acceptance: &'a str,
    background: String,
}

fn body(front: &str, filled: &Filled<'_>) -> String {
    let mut out = String::from(front);
    for (heading, lines) in template_sections() {
        out.push('\n');
        out.push_str("## ");
        out.push_str(&heading);
        out.push('\n');
        let replaced = match heading.as_str() {
            "Outcome" => Some(format!("{}\n", filled.outcome)),
            "Prerequisites" if filled.prerequisites.is_empty() => Some("none\n".to_owned()),
            "Prerequisites" => Some(
                filled
                    .prerequisites
                    .iter()
                    .map(|item| format!("- [ ] {item}"))
                    .collect::<Vec<_>>()
                    .join("\n")
                    + "\n",
            ),
            "Acceptance" => Some(format!("- [ ] {}\n", filled.acceptance)),
            "Background" => Some(format!("{}\n", filled.background)),
            _ => None,
        };
        out.push_str(&replaced.unwrap_or_else(|| lines.trim_end().to_owned() + "\n"));
    }
    out
}

/// A row's identity in its issue: the marker its `rfc` note carries and the
/// hash its `rfc_row_sha256` note carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub row: String,
    pub marker: String,
    pub row_sha256: String,
}

/// The marker `PATH#SECTION/ROW` (`PATH#ROW` under an unnumbered heading)
/// and the SHA-256 of the row's cells as a JSON array of their sources.
fn mark(table: &Table, path: &str, id: &str, cells: &[Cell]) -> Mark {
    let marker = table.section.as_ref().map_or_else(
        || format!("{path}#{id}"),
        |section| format!("{path}#{section}/{id}"),
    );
    let sources: Vec<&str> = cells.iter().map(|c| c.source.as_str()).collect();
    Mark {
        row: id.to_owned(),
        marker,
        row_sha256: sha256::hex(json!(sources).to_string().as_bytes()),
    }
}

/// The mark of every row of the RFC's task table, in table order. It needs
/// no filing order, so a `Depends on` cycle does not stop it.
pub fn marks(text: &str, path: &str, repo: &Repo) -> Result<Vec<Mark>, Failure> {
    let (table, columns) = task_table(text)?;
    let rows = rows(&table, &columns, repo)?;
    Ok(rows
        .order
        .iter()
        .map(|id| mark(&table, path, id, &rows.cells[id]))
        .collect())
}

/// Drafts one task issue for each row of the RFC's task table, in filing order.
/// A row in `filed` is not drafted; later rows name its issue instead.
pub fn drafts(request: &Request<'_>) -> Result<Vec<Draft>, Failure> {
    let (table, columns) = task_table(request.text)?;
    let rows = rows(&table, &columns, request.repo)?;
    if let Some(row) = request
        .filed
        .keys()
        .find(|row| !rows.cells.contains_key(*row))
    {
        return Err(Failure::new(
            "rfc.filed_unknown_row",
            format!("--filed names row {row}, which the task table does not have"),
            Some(json!({"row": row})),
        ));
    }
    let order = filing_order(&rows)?;
    let mut drafts = Vec::new();
    for id in order.iter().filter(|id| !request.filed.contains_key(*id)) {
        let cells = &rows.cells[id];
        let cell = |column: usize| cells.get(column).cloned().unwrap_or_default();
        let (task, done) = (cell(columns.task), cell(columns.done));
        let mut blocked_by = BTreeSet::new();
        let (mut waits_on_rows, mut unresolved, mut listed) = (Vec::new(), Vec::new(), Vec::new());
        for prerequisite in &rows.depends[id] {
            match prerequisite {
                Prerequisite::Row(row) => match request.filed.get(row) {
                    Some(issue) => {
                        blocked_by.insert(issue.clone());
                    }
                    None if waits_on_rows.contains(row) => {}
                    None => {
                        waits_on_rows.push(row.clone());
                        listed.push(format!("row {row} of the task table, once it is filed"));
                    }
                },
                Prerequisite::Issue(issue) => {
                    blocked_by.insert(issue.clone());
                }
                Prerequisite::Unresolved(text) if unresolved.contains(text) => {}
                Prerequisite::Unresolved(text) => {
                    unresolved.push(text.clone());
                    listed.push(format!("{text} (unresolved)"));
                }
            }
        }
        let mut prerequisite_lines: Vec<String> =
            blocked_by.iter().map(ToString::to_string).collect();
        prerequisite_lines.extend(listed);
        let Mark {
            marker, row_sha256, ..
        } = mark(&table, request.path, id, cells);
        let body = body(
            &frontmatter(&blocked_by, &marker, &row_sha256),
            &Filled {
                outcome: &task.source,
                prerequisites: prerequisite_lines,
                acceptance: &done.source,
                background: format!("From row {id} of the task table in `{}`.", request.path),
            },
        );
        drafts.push(Draft {
            row: id.clone(),
            marker,
            row_sha256,
            title: title(&task),
            blocked_by,
            waits_on_rows,
            unresolved,
            body,
        });
    }
    Ok(drafts)
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;

    /// A small deterministic generator, so a failing case can be replayed.
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0 >> 33
        }

        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }
    }

    fn table(rows: &[Vec<usize>]) -> String {
        let mut text = String::from(
            "## 7. Order of work\n\n| # | Task | Depends on | Done when |\n| --- | --- | --- | --- |\n",
        );
        for (index, depends) in rows.iter().enumerate() {
            let cell = if depends.is_empty() {
                "none".to_owned()
            } else {
                depends
                    .iter()
                    .map(|d| (d + 1).to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let row = index + 1;
            let _ = writeln!(text, "| {row} | **Task {row}.** | {cell} | done |");
        }
        text
    }

    fn acyclic(rows: &[Vec<usize>]) -> bool {
        fn visit(at: usize, rows: &[Vec<usize>], state: &mut [u8]) -> bool {
            match state[at] {
                1 => return false,
                2 => return true,
                _ => {}
            }
            state[at] = 1;
            let ok = rows[at].iter().all(|&next| visit(next, rows, state));
            state[at] = 2;
            ok
        }
        let mut state = vec![0u8; rows.len()];
        (0..rows.len()).all(|at| visit(at, rows, &mut state))
    }

    /// Fuzz: random tables never produce a cycle the table did not contain,
    /// and the drafts carry exactly the table's row edges.
    #[test]
    fn random_tables_keep_their_edges_and_never_gain_a_cycle() {
        let repo = Repo::parse("o/r").expect("a repository");
        let filed = BTreeMap::new();
        let mut random = Lcg(142);
        for _ in 0..500 {
            let size = usize::try_from(random.below(9) + 1).expect("small");
            let rows: Vec<Vec<usize>> = (0..size)
                .map(|_| {
                    let mut depends: Vec<usize> =
                        (0..size).filter(|_| random.below(5) == 0).collect();
                    depends.dedup();
                    depends
                })
                .collect();
            let text = table(&rows);
            let result = drafts(&Request {
                text: &text,
                path: "rfc.md",
                repo: &repo,
                filed: &filed,
            });
            if !acyclic(&rows) {
                let failure = result.expect_err("a cyclic table is refused");
                assert_eq!(failure.code, "rfc.cycle", "{text}");
                continue;
            }
            let drafts = result.unwrap_or_else(|f| panic!("{f:?}\n{text}"));
            assert_eq!(drafts.len(), size, "{text}");
            let expected: BTreeSet<(String, String)> = rows
                .iter()
                .enumerate()
                .flat_map(|(to, depends)| {
                    depends
                        .iter()
                        .map(move |from| ((from + 1).to_string(), (to + 1).to_string()))
                })
                .collect();
            let found: BTreeSet<(String, String)> = drafts
                .iter()
                .flat_map(|d| {
                    d.waits_on_rows
                        .iter()
                        .map(|from| (from.clone(), d.row.clone()))
                })
                .collect();
            assert_eq!(found, expected, "{text}");
            let position: BTreeMap<&str, usize> = drafts
                .iter()
                .enumerate()
                .map(|(i, d)| (d.row.as_str(), i))
                .collect();
            for (from, to) in &expected {
                assert!(position[from.as_str()] < position[to.as_str()], "{text}");
            }
        }
    }

    /// A later strong span in the Task cell is not part of the title
    /// (RFC 12's row 12 has **Set aside** in its description).
    #[test]
    fn the_title_is_only_the_opening_strong_span() {
        let repo = Repo::parse("o/r").expect("a repository");
        let filed = BTreeMap::new();
        let text = "| # | Task | Depends on | Done when |\n| --- | --- | --- | --- |\n\
                    | 1 | **What School has noticed.** Every inference with **Set aside** | none | done |\n";
        let drafts = drafts(&Request {
            text,
            path: "rfc.md",
            repo: &repo,
            filed: &filed,
        })
        .expect("drafts");
        assert_eq!(drafts[0].title, "What School has noticed");
        assert_eq!(drafts[0].marker, "rfc.md#1");
    }

    #[test]
    fn the_template_sections_survive() {
        let headings: Vec<String> = template_sections().into_iter().map(|(h, _)| h).collect();
        for expected in [
            "Outcome",
            "Prerequisites",
            "Acceptance",
            "Background",
            "Test plan",
        ] {
            assert!(headings.iter().any(|h| h == expected), "{headings:?}");
        }
    }
}
