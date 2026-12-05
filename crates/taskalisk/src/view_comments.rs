//! This module renders the generated comments of `taskalisk views render`.
//!
//! It renders the text of the generated comment of a named ROADMAP and of
//! each of its milestones, as `docs/views.md` specifies
//! (flyingrobots/taskalisk#277). It writes nothing to GitHub; the publisher
//! is separate work.
//!
//! The command plans exactly as `plan` does, with the same arguments and
//! reads, and renders every view from that one compile: the board reads the
//! compiler's status (S2), frontier (Q1) and dispatchable set (Q2), the
//! close reasons it records ([`issue_dag_core::CloseReason`]) and the
//! colours of the `dag.json` projection ([`crate::artifacts::project`]). No
//! view recomputes readiness.
//!
//! # The selection (decision 0013)
//!
//! The root's children must be milestones (admitted containers) and a
//! milestone's children must be tasks (graph nodes), each in the home
//! repository, and within the ROADMAP a task belongs to one milestone. Any
//! other shape refuses the whole run before anything is rendered, with the
//! codes of `docs/views.md` (*Failures*). A repeated child of one container
//! is selected once, at its first place.
//!
//! # Escaping (threat model C3, C5)
//!
//! A title in a Markdown cell uses [`crate::views::md_cell`]; a Mermaid label
//! uses the status diagram's own encoder ([`crate::views::status_label`]).
//! Neither can produce `<!--` or `-->`, so the record on the first line is
//! the only HTML comment. Every link is built from the reference's owner,
//! repository and number. An untrusted issue's title is never read: it is
//! shown as its identifier and [`UNTRUSTED_MARKER`], and the digest covers
//! the marker.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use issue_dag_core::{CloseReason, Graph, IssueRef, NodeStatus, PlanningProfile, Repo};
use serde_json::{Value, json};

use crate::render::Display;
use crate::sha256;
use crate::views::{
    CLASSES, LEGEND, id_order, issue_url, md_cell, mermaid_issue_link, node_key, status_label,
};

/// The renderer version the record and the digest name.
pub const RENDERER: u64 = 1;
/// The budget of a comment's whole payload, in characters.
pub const COMMENT_BUDGET: usize = 60_000;
/// The budget of one section, in characters.
pub const SECTION_BUDGET: usize = 24_000;
/// A board with more items than this is wrapped in `<details>`.
pub const DETAILS_THRESHOLD: usize = 20;
/// What an untrusted issue shows in place of its title (C3).
pub const UNTRUSTED_MARKER: &str = "(untrusted issue)";

/// The board's columns, in their precedence order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Column {
    /// Closed as completed.
    Done,
    /// Closed as not planned.
    NotPlanned,
    /// Open, status `in-review`.
    InReview,
    /// Open, status `wip` or `in-progress`.
    Active,
    /// Open, status `parked`.
    Parked,
    /// Open, status `blocked`.
    Blocked,
    /// Open, in the frontier and dispatchable.
    Ready,
    /// Open, not in the frontier.
    Waiting,
}

/// Every column, in precedence order.
pub const COLUMNS: [Column; 8] = [
    Column::Done,
    Column::NotPlanned,
    Column::InReview,
    Column::Active,
    Column::Parked,
    Column::Blocked,
    Column::Ready,
    Column::Waiting,
];

impl Column {
    /// The column's key in a result line and a count.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::NotPlanned => "not_planned",
            Self::InReview => "in_review",
            Self::Active => "active",
            Self::Parked => "parked",
            Self::Blocked => "blocked",
            Self::Ready => "ready",
            Self::Waiting => "waiting",
        }
    }

    /// The column's heading in a comment.
    #[must_use]
    pub const fn heading(self) -> &'static str {
        match self {
            Self::Done => "Done",
            Self::NotPlanned => "Not planned",
            Self::InReview => "In review",
            Self::Active => "Active",
            Self::Parked => "Parked",
            Self::Blocked => "Blocked",
            Self::Ready => "Ready",
            Self::Waiting => "Waiting",
        }
    }

    const fn open(self) -> bool {
        !matches!(self, Self::Done | Self::NotPlanned)
    }
}

/// The kind of a view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The named root's view: a table of its milestones.
    Roadmap,
    /// A milestone's view: a summary, a board and a dependency graph.
    Milestone,
}

impl Kind {
    /// The kind as the record writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Roadmap => "roadmap",
            Self::Milestone => "milestone",
        }
    }
}

/// Why a view, or the whole run, is refused: a code of `docs/views.md`
/// (*Failures*), the issue it is about, and a sentence that names no issue
/// text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The finding's code, such as `view.topology`.
    pub code: &'static str,
    /// The issue the refusal is about.
    pub subject: String,
    /// Another issue it concerns, when there is one.
    pub concerns: Option<String>,
    /// What is wrong.
    pub message: String,
}

impl Refusal {
    fn new(
        code: &'static str,
        subject: &IssueRef,
        concerns: Option<&IssueRef>,
        message: &str,
    ) -> Self {
        Self {
            code,
            subject: subject.to_string(),
            concerns: concerns.map(ToString::to_string),
            message: message.to_owned(),
        }
    }
}

/// The counts of a member set, by column.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts(BTreeMap<Column, u64>);

impl Counts {
    fn add(&mut self, column: Column) {
        *self.0.entry(column).or_default() += 1;
    }

    fn merge(&mut self, other: &Self) {
        for (column, n) in &other.0 {
            *self.0.entry(*column).or_default() += n;
        }
    }

    /// The number in `column`.
    #[must_use]
    pub fn of(&self, column: Column) -> u64 {
        self.0.get(&column).copied().unwrap_or_default()
    }

    /// Every member.
    #[must_use]
    pub fn members(&self) -> u64 {
        self.0.values().sum()
    }

    /// The open members.
    #[must_use]
    pub fn open(&self) -> u64 {
        COLUMNS
            .iter()
            .filter(|c| c.open())
            .map(|c| self.of(*c))
            .sum()
    }

    /// The counts as a result line writes them.
    #[must_use]
    pub fn json(&self) -> Value {
        let mut out = serde_json::Map::new();
        out.insert("members".into(), json!(self.members()));
        out.insert("open".into(), json!(self.open()));
        for column in COLUMNS {
            out.insert(column.key().into(), json!(self.of(column)));
        }
        Value::Object(out)
    }
}

/// The estimate of a member set: the sum of `.size_hours` over its open
/// members that have one, and how many open members have none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Estimate {
    /// The hours.
    pub hours: u64,
    /// The open members without an estimate.
    pub missing: u64,
}

impl Estimate {
    const fn merge(&mut self, other: Self) {
        self.hours += other.hours;
        self.missing += other.missing;
    }

    /// The estimate as a result line writes it.
    #[must_use]
    pub fn json(self) -> Value {
        json!({"hours": self.hours, "open_without_estimate": self.missing})
    }

    fn text(self) -> String {
        let without = match self.missing {
            0 => "no open member is without one".to_owned(),
            1 => "1 open member has no estimate".to_owned(),
            n => format!("{n} open members have no estimate"),
        };
        format!("{} h; {without}", self.hours)
    }
}

/// A rendered view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
    /// The container the comment belongs to.
    pub container: IssueRef,
    /// Its kind.
    pub kind: Kind,
    /// The view digest: SHA-256 of the canonical JSON of its kind, renderer,
    /// profile and inputs.
    pub digest: String,
    /// The comment's text, record first, within budget.
    pub text: String,
    /// The undegraded text when the comment was degraded, for the job
    /// summary.
    pub full_text: Option<String>,
    /// The sections dropped to stay within budget, in the order dropped.
    pub degraded: Vec<&'static str>,
    /// The counts of its member set.
    pub counts: Counts,
    /// The estimate of its member set.
    pub estimate: Estimate,
    /// A milestone's members, by column then written order.
    pub board: Vec<(IssueRef, Column)>,
    /// The ROADMAP's milestones: each one's id, state, counts and estimate.
    pub milestones: Vec<(IssueRef, bool, Counts, Estimate)>,
}

impl Comment {
    /// The SHA-256 of every byte after the record's line.
    #[must_use]
    pub fn text_sha256(&self) -> String {
        sha256::hex(after_record(&self.text).as_bytes())
    }
}

fn after_record(text: &str) -> &str {
    text.split_once('\n').map_or("", |(_, rest)| rest)
}

/// What a run renders from: one compile and its display input.
pub struct Input<'a> {
    /// The compiled graph.
    pub graph: &'a Graph,
    /// The display input: titles.
    pub display: &'a Display,
    /// The planning profile of the compile.
    pub profile: PlanningProfile,
    /// The home repository.
    pub home: &'a Repo,
    /// The named ROADMAP.
    pub roadmap: &'a IssueRef,
    /// The `dag.json` projection of the same compile.
    pub dag: &'a Value,
}

/// One selected member, classified.
struct Member {
    id: IssueRef,
    closed: bool,
    reason: Option<CloseReason>,
    status: Option<NodeStatus>,
    frontier: bool,
    dispatchable: bool,
    size_hours: Option<u32>,
    display: String,
    column: Column,
}

impl Member {
    fn input(&self) -> Value {
        json!({
            "id": self.id.to_string(),
            "state": if self.closed { "closed" } else { "open" },
            "close_reason": self.reason.map(CloseReason::as_str),
            "status": self.status.map(NodeStatus::as_str),
            "frontier": self.frontier,
            "dispatchable": self.dispatchable,
            "size_hours": self.size_hours,
            "display": self.display,
        })
    }
}

/// A milestone: its id and its members in written order.
struct Selected {
    id: IssueRef,
    members: Vec<Member>,
}

/// The views of the ROADMAP and of each of its milestones, the ROADMAP's
/// first, then the milestones' in written order. A view over budget after
/// degradation is refused alone (`view.size`).
///
/// # Errors
///
/// Every refusal of the selection or of the classification: the whole run
/// renders nothing.
pub fn render(input: &Input<'_>) -> Result<Vec<Result<Comment, Refusal>>, Vec<Refusal>> {
    let selected = select(input)?;
    let mut out = vec![roadmap(input, &selected)];
    out.extend(selected.iter().map(|m| milestone(input, m)));
    Ok(out)
}

/// The selection, classified, or every refusal.
fn select(input: &Input<'_>) -> Result<Vec<Selected>, Vec<Refusal>> {
    let graph = input.graph;
    let root = input.roadmap;
    let mut refusals = Vec::new();
    let Some(children) = graph.containers.get(root) else {
        let why = if graph.untrusted.contains(root) {
            "the named ROADMAP is not admitted, so it is not a container this run can show"
        } else {
            "the named ROADMAP is not a container of the compiled plan"
        };
        return Err(vec![Refusal::new("roadmap.none", root, None, why)]);
    };
    if Repo::of(root) != *input.home {
        refusals.push(Refusal::new(
            "view.cross_repo",
            root,
            None,
            "the ROADMAP is not in the home repository; v1 publishes in the home repository only",
        ));
    }
    let dispatchable = graph.dispatchable();
    let mut owner: BTreeMap<&IssueRef, &IssueRef> = BTreeMap::new();
    let mut selected = Vec::new();
    for milestone in unique(children) {
        if Repo::of(milestone) != *input.home {
            refusals.push(Refusal::new(
                "view.cross_repo",
                root,
                Some(milestone),
                "a milestone is in another repository, which v1 does not support",
            ));
            continue;
        }
        let Some(tasks) = graph.containers.get(milestone) else {
            refusals.push(Refusal::new(
                "view.topology",
                root,
                Some(milestone),
                "the ROADMAP holds an issue that is not an admitted container; its children must be milestones",
            ));
            continue;
        };
        let mut members = Vec::new();
        for task in unique(tasks) {
            if Repo::of(task) != *input.home {
                refusals.push(Refusal::new(
                    "view.cross_repo",
                    milestone,
                    Some(task),
                    "a member is in another repository, which v1 does not support",
                ));
                continue;
            }
            if graph.containers.contains_key(task) {
                refusals.push(Refusal::new(
                    "milestone.mixed_children",
                    milestone,
                    Some(task),
                    "the milestone holds a container; its children must be tasks",
                ));
                continue;
            }
            if let Some(first) = owner.insert(task, milestone) {
                refusals.push(Refusal::new(
                    "milestone.multi_membership",
                    task,
                    Some(first),
                    &format!(
                        "the task is a child of two selected milestones, {first} and {milestone}"
                    ),
                ));
                continue;
            }
            match member(input, task, &dispatchable) {
                Ok(member) => members.push(member),
                Err(refusal) => refusals.push(refusal),
            }
        }
        selected.push(Selected {
            id: milestone.clone(),
            members,
        });
    }
    if refusals.is_empty() {
        Ok(selected)
    } else {
        Err(refusals)
    }
}

/// Each reference once, at its first place.
fn unique(ids: &[IssueRef]) -> Vec<&IssueRef> {
    let mut seen = BTreeSet::new();
    ids.iter().filter(|id| seen.insert(*id)).collect()
}

/// A member, classified by the first rule that applies (decision 0013).
fn member(
    input: &Input<'_>,
    id: &IssueRef,
    dispatchable: &BTreeSet<IssueRef>,
) -> Result<Member, Refusal> {
    let graph = input.graph;
    let unclassified = |why: &str| Refusal::new("view.unclassified", id, None, why);
    let Some(node) = graph.nodes.get(id) else {
        return Err(unclassified(
            "the compile holds no node for the member, so no board rule classifies it",
        ));
    };
    let reason = graph.close_reasons.get(id).copied();
    let frontier = graph.ready.contains(id);
    let dispatchable = dispatchable.contains(id);
    let column = if node.complete {
        match reason {
            Some(CloseReason::Completed) => Column::Done,
            Some(CloseReason::NotPlanned) => Column::NotPlanned,
            _ => {
                return Err(unclassified(
                    "the member is closed with a reason the compiler does not recognise",
                ));
            }
        }
    } else {
        match node.status {
            Some(NodeStatus::InReview) => Column::InReview,
            Some(NodeStatus::Wip | NodeStatus::InProgress) => Column::Active,
            Some(NodeStatus::Parked) => Column::Parked,
            Some(NodeStatus::Blocked) => Column::Blocked,
            Some(NodeStatus::Open) if frontier && dispatchable => Column::Ready,
            Some(NodeStatus::Open) if !frontier => Column::Waiting,
            Some(NodeStatus::Open) => {
                return Err(unclassified(
                    "the member is in the frontier but not dispatchable, with no status that explains it",
                ));
            }
            None => return Err(unclassified("the open member has no compiled status")),
        }
    };
    let display = if node.untrusted || graph.untrusted.contains(id) {
        UNTRUSTED_MARKER.to_owned()
    } else {
        input.display.titles.get(id).cloned().unwrap_or_default()
    };
    Ok(Member {
        id: id.clone(),
        closed: node.complete,
        reason: node.complete.then_some(reason).flatten(),
        status: node.status,
        frontier,
        dispatchable,
        size_hours: node.size_hours,
        display,
        column,
    })
}

fn counts(members: &[Member]) -> (Counts, Estimate) {
    let mut counts = Counts::default();
    let mut estimate = Estimate::default();
    for member in members {
        counts.add(member.column);
        if member.column.open() {
            match member.size_hours {
                Some(h) => estimate.hours += u64::from(h),
                None => estimate.missing += 1,
            }
        }
    }
    (counts, estimate)
}

/// `view_digest = SHA-256(canonical JSON of [kind, renderer_version,
/// profile_version, inputs])`.
fn digest(kind: Kind, profile: PlanningProfile, inputs: &Value) -> String {
    let value = json!([kind.as_str(), RENDERER, profile.id(), inputs]);
    sha256::hex(crate::parley::canonical(&value).as_bytes())
}

/// An edge into a member and its state: `open` while its prerequisite is
/// open, `satisfied` when the compiler counts the closed prerequisite as
/// complete, `unsatisfied` when it does not.
fn member_edges<'g>(
    graph: &'g Graph,
    members: &BTreeSet<&IssueRef>,
) -> Vec<(&'g IssueRef, &'g IssueRef, &'static str)> {
    let mut edges: Vec<_> = [
        (&graph.edges, "open"),
        (&graph.satisfied, "satisfied"),
        (&graph.closed_unsatisfied, "unsatisfied"),
    ]
    .into_iter()
    .flat_map(|(set, state)| {
        set.iter()
            .filter(|e| members.contains(&e.to))
            .map(move |e| (&e.from, &e.to, state))
    })
    .collect();
    edges.sort_by_cached_key(|(from, to, _)| {
        (id_order(&from.to_string()), id_order(&to.to_string()))
    });
    edges.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
    edges
}

/// A milestone's view.
fn milestone(input: &Input<'_>, selected: &Selected) -> Result<Comment, Refusal> {
    let graph = input.graph;
    let members = &selected.members;
    let ids: BTreeSet<&IssueRef> = members.iter().map(|m| &m.id).collect();
    let edges = member_edges(graph, &ids);
    let mut external: Vec<&IssueRef> = edges
        .iter()
        .map(|(from, _, _)| *from)
        .filter(|from| !ids.contains(from))
        .collect();
    external.sort_by_cached_key(|id| id_order(&id.to_string()));
    external.dedup();
    let closed = |id: &IssueRef| graph.nodes.get(id).is_some_and(|n| n.complete);
    let inputs = json!({
        "container": selected.id.to_string(),
        "members": members.iter().map(Member::input).collect::<Vec<_>>(),
        "external": external.iter().map(|id| json!({
            "id": id.to_string(),
            "state": if closed(id) { "closed" } else { "open" },
        })).collect::<Vec<_>>(),
        "edges": edges.iter().map(|(from, to, state)| json!({
            "from": from.to_string(), "to": to.to_string(), "state": state,
        })).collect::<Vec<_>>(),
    });
    let digest = digest(Kind::Milestone, input.profile, &inputs);
    let (counts, estimate) = counts(members);
    let mut board: Vec<&Member> = members.iter().collect();
    board.sort_by_key(|m| m.column); // stable: written order within a column
    let sections = [
        ("counts", counts_section(&counts, estimate)),
        ("board", board_section(&board)),
        (
            "graph",
            graph_section(input, members, &external, &edges, &closed),
        ),
    ];
    let mut comment = fit(
        input,
        &selected.id,
        Kind::Milestone,
        &digest,
        "## Milestone view",
        &sections,
    )?;
    comment.counts = counts;
    comment.estimate = estimate;
    comment.board = board.iter().map(|m| (m.id.clone(), m.column)).collect();
    Ok(comment)
}

/// The ROADMAP's view: one row per milestone and the totals.
fn roadmap(input: &Input<'_>, selected: &[Selected]) -> Result<Comment, Refusal> {
    let graph = input.graph;
    let mut total = Counts::default();
    let mut total_estimate = Estimate::default();
    let mut rows = Vec::new();
    let mut inputs = Vec::new();
    for milestone in selected {
        let (counts, estimate) = counts(&milestone.members);
        let open = !graph.closed_containers.contains(&milestone.id);
        let title = input
            .display
            .titles
            .get(&milestone.id)
            .cloned()
            .unwrap_or_default();
        inputs.push(json!({
            "id": milestone.id.to_string(),
            "title": title,
            "state": if open { "open" } else { "closed" },
            "members": milestone.members.iter().map(|m| m.id.to_string()).collect::<Vec<_>>(),
            "counts": counts.json(),
            "estimate": estimate.json(),
        }));
        total.merge(&counts);
        total_estimate.merge(estimate);
        rows.push((milestone.id.clone(), open, counts, estimate, title));
    }
    let digest = digest(
        Kind::Roadmap,
        input.profile,
        &json!({"container": input.roadmap.to_string(), "milestones": inputs}),
    );
    let counts_text = format!(
        "{} milestone(s).\n\n{}\n\n**Open estimate:** {}",
        rows.len(),
        counts_table(None, &[(String::new(), &total)]),
        total_estimate.text()
    );
    let table = if rows.is_empty() {
        "### Milestones\n\nThe ROADMAP has no milestones.".to_owned()
    } else {
        let mut lines = vec![
            "### Milestones".to_owned(),
            String::new(),
            format!(
                "| Milestone | State | Members | Open | {} | Open estimate |",
                COLUMNS.map(Column::heading).join(" | ")
            ),
            format!(
                "| --- | --- | ---: | ---: | {} | --- |",
                ["---:"; 8].join(" | ")
            ),
        ];
        for (id, open, counts, estimate, title) in &rows {
            let link = link(id);
            let title = md_cell(title);
            let cells: Vec<String> = COLUMNS.iter().map(|c| counts.of(*c).to_string()).collect();
            lines.push(format!(
                "| {link} {title} | {} | {} | {} | {} | {} |",
                if *open { "open" } else { "closed" },
                counts.members(),
                counts.open(),
                cells.join(" | "),
                estimate_cell(*estimate)
            ));
        }
        lines.join("\n")
    };
    let sections = [("counts", counts_text), ("board", table)];
    let mut comment = fit(
        input,
        input.roadmap,
        Kind::Roadmap,
        &digest,
        "## Roadmap view",
        &sections,
    )?;
    comment.counts = total;
    comment.estimate = total_estimate;
    comment.milestones = rows
        .into_iter()
        .map(|(id, open, counts, estimate, _)| (id, open, counts, estimate))
        .collect();
    Ok(comment)
}

fn link(id: &IssueRef) -> String {
    let text = id.to_string();
    issue_url(&text).map_or_else(|| text.clone(), |url| format!("[{text}]({url})"))
}

fn estimate_cell(estimate: Estimate) -> String {
    if estimate.missing == 0 {
        format!("{} h", estimate.hours)
    } else {
        format!("{} h ({} without)", estimate.hours, estimate.missing)
    }
}

/// A counts table: `label` names the first column when rows carry labels.
fn counts_table(label: Option<&str>, rows: &[(String, &Counts)]) -> String {
    let head = COLUMNS.map(Column::heading).join(" | ");
    let mut lines = Vec::new();
    let (first, rule) = label.map_or((String::new(), String::new()), |l| {
        (format!("{l} | "), "--- | ".to_owned())
    });
    lines.push(format!("| {first}Members | Open | {head} |"));
    lines.push(format!(
        "| {rule}---: | ---: | {} |",
        ["---:"; 8].join(" | ")
    ));
    for (name, counts) in rows {
        let cells: Vec<String> = COLUMNS.iter().map(|c| counts.of(*c).to_string()).collect();
        let first = if label.is_some() {
            format!("{name} | ")
        } else {
            String::new()
        };
        lines.push(format!(
            "| {first}{} | {} | {} |",
            counts.members(),
            counts.open(),
            cells.join(" | ")
        ));
    }
    lines.join("\n")
}

fn counts_section(counts: &Counts, estimate: Estimate) -> String {
    format!(
        "{}\n\n**Open estimate:** {}",
        counts_table(None, &[(String::new(), counts)]),
        estimate.text()
    )
}

fn board_section(board: &[&Member]) -> String {
    if board.is_empty() {
        return "### Board\n\nThe milestone has no members.".to_owned();
    }
    let mut table = vec![
        "| Column | Issue | Title | Estimate |".to_owned(),
        "| --- | --- | --- | ---: |".to_owned(),
    ];
    for member in board {
        table.push(format!(
            "| {} | {} | {} | {} |",
            member.column.heading(),
            link(&member.id),
            md_cell(&member.display),
            member
                .size_hours
                .map_or_else(|| "\u{2014}".to_owned(), |h| format!("{h} h"))
        ));
    }
    let table = table.join("\n");
    if board.len() > DETAILS_THRESHOLD {
        format!(
            "### Board\n\n<details>\n<summary>Board: {} items</summary>\n\n{table}\n\n</details>",
            board.len()
        )
    } else {
        format!("### Board\n\n{table}")
    }
}

/// The node's class: the projected state of an open member (`dag.json`,
/// [`crate::views::state`]), `done` for a closed one.
fn class(input: &Input<'_>, member: &Member) -> String {
    if member.closed {
        return "done".to_owned();
    }
    let id = member.id.to_string();
    input.dag["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|n| n["id"] == id.as_str())
        .and_then(|n| n["state"].as_str())
        .map_or_else(
            || {
                match member.column {
                    Column::InReview => "review",
                    Column::Active => "active",
                    Column::Parked => "parked",
                    Column::Ready => "open",
                    _ => "blocked",
                }
                .to_owned()
            },
            str::to_owned,
        )
}

fn graph_section(
    input: &Input<'_>,
    members: &[Member],
    external: &[&IssueRef],
    edges: &[(&IssueRef, &IssueRef, &'static str)],
    closed: &dyn Fn(&IssueRef) -> bool,
) -> String {
    if members.is_empty() {
        return "### Dependency graph\n\nThe milestone has no members.".to_owned();
    }
    let mut lines = vec!["flowchart TD".to_owned()];
    for member in members {
        let id = member.id.to_string();
        let title = if member.column == Column::NotPlanned {
            format!("(not planned) {}", member.display)
        } else {
            member.display.clone()
        };
        lines.push(format!(
            "    {}[\"{}\"]:::{}",
            node_key(&id),
            status_label(&id, &title),
            class(input, member)
        ));
    }
    for id in external {
        let state = if closed(id) { "done" } else { "blocked" };
        let id = id.to_string();
        let what = if state == "done" {
            "external, closed"
        } else {
            "external, open"
        };
        lines.push(format!(
            "    {}[\"{}\"]:::{state}",
            node_key(&id),
            status_label(&id, what)
        ));
    }
    for (from, to, state) in edges {
        let arrow = if *state == "satisfied" { "-.->" } else { "-->" };
        lines.push(format!(
            "  {} {arrow} {}",
            node_key(&from.to_string()),
            node_key(&to.to_string())
        ));
    }
    let ids = members
        .iter()
        .map(|m| m.id.to_string())
        .chain(external.iter().map(ToString::to_string));
    lines.extend(ids.filter_map(|id| mermaid_issue_link(&id)));
    for (name, style) in CLASSES {
        lines.push(format!("  classDef {name} {style}"));
    }
    format!(
        "### Dependency graph\n\n```mermaid\n{}\n```\n\n{LEGEND} A not-planned member is drawn as done, its title after `(not planned)`. A prerequisite outside the milestone shows its identifier and state only. A dotted edge is a prerequisite the compiler counts as complete.",
        lines.join("\n")
    )
}

/// The comment within budget: whole, or with its sections dropped in the
/// order graph, board, counts until it fits; refused (`view.size`) when even
/// that does not.
fn fit(
    input: &Input<'_>,
    container: &IssueRef,
    kind: Kind,
    digest: &str,
    heading: &str,
    sections: &[(&'static str, String)],
) -> Result<Comment, Refusal> {
    let full = assemble(input, container, kind, digest, heading, sections, &[]);
    let mut dropped: Vec<&'static str> = Vec::new();
    for next in ["graph", "board", "counts", ""] {
        let text = assemble(input, container, kind, digest, heading, sections, &dropped);
        let section_over = sections
            .iter()
            .any(|(name, body)| !dropped.contains(name) && body.chars().count() > SECTION_BUDGET);
        if !section_over && text.chars().count() <= COMMENT_BUDGET {
            return Ok(Comment {
                container: container.clone(),
                kind,
                digest: digest.to_owned(),
                full_text: (!dropped.is_empty()).then_some(full),
                text,
                degraded: dropped,
                counts: Counts::default(),
                estimate: Estimate::default(),
                board: Vec::new(),
                milestones: Vec::new(),
            });
        }
        if next.is_empty() {
            break;
        }
        if sections.iter().any(|(name, _)| *name == next) {
            dropped.push(next);
        }
    }
    Err(Refusal::new(
        "view.size",
        container,
        None,
        &format!(
            "the comment is over its budget of {COMMENT_BUDGET} characters, or a section over {SECTION_BUDGET}, after every allowed degradation"
        ),
    ))
}

/// The comment: the record, the heading, a notice of what was dropped, the
/// sections kept, and the footer.
fn assemble(
    input: &Input<'_>,
    container: &IssueRef,
    kind: Kind,
    digest: &str,
    heading: &str,
    sections: &[(&'static str, String)],
    dropped: &[&'static str],
) -> String {
    let mut parts = vec![heading.to_owned()];
    if !dropped.is_empty() {
        parts.push(format!(
            "_Omitted to stay within the comment budget: {}. The full render is in the job summary of the run that wrote this comment._",
            dropped.join(", ")
        ));
    }
    parts.extend(
        sections
            .iter()
            .filter(|(name, _)| !dropped.contains(name))
            .map(|(_, body)| body.clone()),
    );
    let home = Repo::of(container);
    let mut footer = String::from("---\n\n");
    let _ = write!(
        footer,
        "<sub>Generated by Taskalisk renderer {RENDERER} under `{}` from one compile; view digest `{}`. It describes the observation it was rendered from, and a failed refresh leaves the previous view in place. [Workflow status](https://github.com/{}/{}/actions).</sub>",
        input.profile.id(),
        &digest[..16],
        home.owner(),
        home.name()
    );
    parts.push(footer);
    let body = format!("{}\n", parts.join("\n\n"));
    format!(
        "<!-- taskalisk:view v1 container={container} kind={} renderer={RENDERER} profile={} digest={digest} text={} -->\n{body}",
        kind.as_str(),
        input.profile.id(),
        sha256::hex(body.as_bytes())
    )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use issue_dag_core::{Edge, Graph, IssueRef, Node, NodeStatus, PlanningProfile, Repo};
    use serde_json::json;

    use super::{
        COMMENT_BUDGET, Comment, Input, Kind, Refusal, SECTION_BUDGET, UNTRUSTED_MARKER, fit,
        render,
    };
    use crate::render::Display;

    fn r(n: u32) -> IssueRef {
        IssueRef::parse(&format!("o/r#{n}")).expect("a reference")
    }

    /// A ROADMAP `o/r#1` with one milestone `o/r#2` of `n` open tasks,
    /// `o/r#100` onwards, each waiting on the one before, titled `title`.
    fn chain(n: u32, title: &str) -> (Graph, Display) {
        let mut graph = Graph::default();
        let mut display = Display::default();
        let tasks: Vec<IssueRef> = (100..100 + n).map(r).collect();
        for (i, id) in tasks.iter().enumerate() {
            graph.nodes.insert(
                id.clone(),
                Node {
                    status: Some(NodeStatus::Open),
                    size_hours: Some(1),
                    ..Node::default()
                },
            );
            display.titles.insert(id.clone(), format!("{title} {i}"));
            if i > 0 {
                graph.edges.insert(Edge {
                    from: tasks[i - 1].clone(),
                    to: id.clone(),
                });
            }
        }
        graph.ready = tasks.first().cloned().into_iter().collect();
        graph.containers.insert(r(1), vec![r(2)]);
        graph.containers.insert(r(2), tasks);
        (graph, display)
    }

    fn rendered(graph: &Graph, display: &Display) -> Vec<Result<Comment, Refusal>> {
        let home = Repo::parse("o/r").expect("a repository");
        let dag = json!({"nodes": []});
        let input = Input {
            graph,
            display,
            profile: PlanningProfile::V2,
            home: &home,
            roadmap: &r(1),
            dag: &dag,
        };
        render(&input).unwrap_or_else(|refusals| panic!("{refusals:?}"))
    }

    fn milestone(graph: &Graph, display: &Display) -> Comment {
        rendered(graph, display)
            .into_iter()
            .nth(1)
            .expect("the milestone's view")
            .expect("rendered")
    }

    #[test]
    fn a_board_of_more_than_twenty_items_is_folded_in_details() {
        let (graph, display) = chain(21, "Task");
        let comment = milestone(&graph, &display);
        assert!(
            comment.text.contains(
                "### Board\n\n<details>\n<summary>Board: 21 items</summary>\n\n| Column |"
            ),
            "{}",
            comment.text
        );
        let (graph, display) = chain(20, "Task");
        assert!(!milestone(&graph, &display).text.contains("<details>"));
    }

    /// A graph over its section budget is dropped whole, never cut mid-node;
    /// the comment says so and keeps the board, and the full render is kept
    /// for the job summary.
    #[test]
    fn a_graph_over_its_section_budget_is_dropped_whole() {
        let (graph, display) = chain(200, "Task");
        let comment = milestone(&graph, &display);
        assert_eq!(comment.degraded, ["graph"]);
        assert!(!comment.text.contains("```mermaid"), "{}", comment.text);
        assert!(comment.text.contains("### Board"));
        assert!(
            comment
                .text
                .contains("Omitted to stay within the comment budget: graph.")
        );
        let full = comment.full_text.expect("the full render");
        assert!(full.contains("```mermaid"));
        assert!(full.chars().count() > comment.text.chars().count());
        assert!(comment.text.chars().count() <= COMMENT_BUDGET);
        // The record still names the comment's own text.
        let (record, rest) = comment.text.split_once('\n').expect("a record");
        assert!(record.ends_with(&format!("text={} -->", crate::sha256::hex(rest.as_bytes()))));
    }

    /// When the board is over budget too, it goes after the graph, and the
    /// counts remain.
    #[test]
    fn a_board_over_budget_goes_after_the_graph() {
        let long = "word ".repeat(60);
        let (graph, display) = chain(200, long.trim());
        let comment = milestone(&graph, &display);
        assert_eq!(comment.degraded, ["graph", "board"]);
        assert!(comment.text.contains("| Members | Open |"));
        assert!(!comment.text.contains("### Board"));
        assert!(comment.text.chars().count() <= COMMENT_BUDGET);
    }

    /// A comment that does not fit even with every section dropped is
    /// refused (`view.size`).
    #[test]
    fn a_comment_that_cannot_fit_is_refused() {
        let (graph, display) = chain(1, "Task");
        let home = Repo::parse("o/r").expect("a repository");
        let dag = json!({"nodes": []});
        let input = Input {
            graph: &graph,
            display: &display,
            profile: PlanningProfile::V2,
            home: &home,
            roadmap: &r(1),
            dag: &dag,
        };
        let huge = "x".repeat(COMMENT_BUDGET);
        let refused = fit(
            &input,
            &r(2),
            Kind::Milestone,
            &"0".repeat(64),
            &huge,
            &[("counts", "y".repeat(SECTION_BUDGET))],
        )
        .expect_err("refused");
        assert_eq!(refused.code, "view.size");
        assert_eq!(refused.subject, "o/r#2");
    }

    /// An untrusted member shows its identifier and the marker, even when
    /// the display input holds a title for it (C3).
    #[test]
    fn an_untrusted_member_never_shows_its_title() {
        let (mut graph, mut display) = chain(2, "Task");
        graph.untrusted = BTreeSet::from([r(101)]);
        display.titles.insert(r(101), "secret title".to_owned());
        let comment = milestone(&graph, &display);
        assert!(!comment.text.contains("secret title"));
        assert!(comment.text.contains(UNTRUSTED_MARKER));
    }
}
