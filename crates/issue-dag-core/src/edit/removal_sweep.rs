//! This module owns the generated check of the argument in
//! [`super::incomplete_baseline`]: over backlogs whose plan without the
//! edit is complete, so that E6 has a plan to compare with, every error
//! finding that the argument calls already there is in that plan.
//!
//! The oracle is the comparison of E6 and E6a itself, made with the plan
//! without the edit. The generator is a fixed-seed xorshift, so a failure
//! names the seed and the case, and the run is the same every time.

use std::collections::{BTreeMap, BTreeSet};

use super::incomplete_baseline::not_shown_present;
use super::tests::{backlog, parameters, r, remove, task};
use super::{Proposed, findings, identity, seeded};
use crate::finding::{Code, Finding, Severity};
use crate::forge::{Observations, RecordedForge};
use crate::observation::{IssueState, Observed};
use crate::plan::{Outcome, plan};
use crate::rewrite::rewrite_blocked_by;

const SEED: u64 = 0x9e37_79b9_7f4a_7c15;
const CASES: usize = 4000;

/// The tasks of the generated backlog.
const TASKS: [&str; 5] = ["o/r#1", "o/r#2", "o/r#3", "o/r#4", "o/r#5"];
/// What a task can also name: a pull request (D4), a transferred issue
/// (D5), a container (X2), an invalid document, a closed task, an issue
/// with no document, and a repository outside the scope (D3).
const PULL_REQUEST: &str = "o/r#6";
const TRANSFERRED: &str = "o/r#7";
const CONTAINER: &str = "o/r#8";
const INVALID: &str = "o/r#9";
const CLOSED: &str = "o/r#10";
const NO_DOCUMENT: &str = "o/r#11";
const OUTSIDE: &str = "x/y#1";
const OTHERS: [&str; 7] = [
    PULL_REQUEST,
    TRANSFERRED,
    CONTAINER,
    INVALID,
    CLOSED,
    NO_DOCUMENT,
    OUTSIDE,
];

struct Xorshift(u64);

impl Xorshift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// True once in `n` draws.
    fn one_in(&mut self, n: u64) -> bool {
        self.next().is_multiple_of(n)
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        let at = usize::try_from(self.next() % items.len() as u64).expect("an index");
        items[at]
    }
}

struct Case {
    observations: Observations,
    roots: Vec<&'static str>,
    child: &'static str,
    parent: &'static str,
}

/// A backlog in which every lookup is available, and one removal in it.
fn case(random: &mut Xorshift) -> Option<Case> {
    let mut waits_on: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for task in TASKS {
        let names = TASKS
            .iter()
            .chain(OTHERS.iter())
            .filter(|other| **other != task && random.one_in(5))
            .copied()
            .collect();
        waits_on.insert(task, names);
    }
    let mut issues: Vec<(&str, String)> =
        TASKS.iter().map(|t| (*t, task(t, &waits_on[t]))).collect();
    let children = TASKS.iter().filter(|_| random.one_in(3)).copied();
    let children = children.collect::<Vec<_>>().join(", ");
    issues.extend([
        (PULL_REQUEST, String::new()),
        (TRANSFERRED, task(TRANSFERRED, &[])),
        (
            CONTAINER,
            format!("```yaml\n.dag: issue-dag/2\n.id: {CONTAINER}\n.kind: container\n.children: [{children}]\n```\n"),
        ),
        (
            INVALID,
            format!("```yaml\n.dag: issue-dag/2\n.id: {INVALID}\n.kind: task\n```\n"),
        ),
        (CLOSED, task(CLOSED, &[])),
        (NO_DOCUMENT, "No frontmatter.\n".to_owned()),
    ]);
    let mut observations = backlog(&issues);
    for (id, slot) in &mut observations.issues {
        let Observed::Value(issue) = slot else {
            continue;
        };
        if *id == r(PULL_REQUEST) {
            issue.pull_request = true;
        } else if *id == r(TRANSFERRED) {
            issue.address = r("o/s#7");
        } else if *id == r(CLOSED) {
            issue.state = IssueState::Closed;
        }
    }
    let in_scope: Vec<&str> = TASKS
        .iter()
        .chain(OTHERS.iter())
        .filter(|id| **id != OUTSIDE)
        .copied()
        .collect();
    let roots = if random.one_in(2) {
        Vec::new()
    } else {
        in_scope
            .iter()
            .filter(|_| random.one_in(4))
            .copied()
            .collect()
    };
    let child = random.pick(&TASKS);
    let parent = *waits_on[child].get(usize::try_from(random.next() % 4).expect("an index"))?;
    Some(Case {
        observations,
        roots,
        child,
        parent,
    })
}

fn errors(outcome: &Outcome) -> Vec<Finding> {
    findings(outcome)
        .filter(|f| f.severity() == Severity::Error)
        .cloned()
        .collect()
}

#[test]
fn a_finding_called_already_there_is_in_the_plan_without_the_removal() {
    let mut random = Xorshift(SEED);
    // Witnesses: the findings the argument called already there, by code;
    // the findings it did not; the removals checked.
    let mut there: BTreeMap<Code, usize> = BTreeMap::new();
    let mut unshown_count = 0;
    let mut removals = 0;
    for number in 0..CASES {
        let Some(case) = case(&mut random) else {
            continue;
        };
        let (child, parent) = (r(case.child), r(case.parent));
        let forge = RecordedForge::new(&case.observations);
        let body = match &case.observations.bodies[&child] {
            Observed::Value(body) => body.text.clone(),
            Observed::Unavailable(why) => panic!("an unavailable body: {why}"),
        };
        let edit = remove(case.parent);
        let rewrite = rewrite_blocked_by(&body, &child, &edit).expect("a valid task");
        let parameters = seeded(&parameters(&case.roots), &child);
        let without = Proposed::new(&forge, &child, None).seeding();
        let with = Proposed::new(&forge, &child, Some(rewrite.body)).seeding();
        let before = plan(&parameters, &without).expect("recorded");
        let after = plan(&parameters, &with).expect("recorded");
        let known: BTreeSet<_> = findings(&before).map(identity).collect();
        let after = errors(&after);
        let unshown = not_shown_present(after.clone(), &child, &edit);
        unshown_count += unshown.len();
        removals += 1;
        for finding in after.iter().filter(|f| !unshown.contains(f)) {
            assert!(
                known.contains(&identity(finding)),
                "seed {SEED:#x}, case {number}: removing {parent} from {child} with roots {:?}: {finding:?} was called already there, and the plan without the removal lacks it",
                case.roots
            );
            *there.entry(finding.code()).or_default() += 1;
        }
    }
    println!("{removals} removals; already there: {there:?}; not shown: {unshown_count}");
    let codes: Vec<&str> = there.keys().map(|code| code.as_str()).collect();
    assert_eq!(
        codes,
        [
            "format.V5",
            "profile.D3",
            "profile.D4",
            "profile.D5",
            "profile.G4",
            "profile.X2",
            "profile.X3"
        ],
        "every rule that gives an error finding has a witness"
    );
    assert!(
        unshown_count > 0,
        "the case that still refuses has a witness"
    );
}
