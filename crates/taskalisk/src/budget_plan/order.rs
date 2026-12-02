//! Evaluate and recommend merge sequences. No issue edges are written.

use std::collections::{BTreeMap, BTreeSet};

use issue_dag_core::{Graph, IssueRef, NodeStatus, Ranking, select};
use serde_json::{Value, json};

use super::input::{Catalog, Claims};

type Usage = BTreeMap<String, i128>;
type Predecessors = BTreeMap<IssueRef, Vec<IssueRef>>;

struct Sequence<'a> {
    catalog: &'a Catalog,
    claims: &'a Claims,
    parents: Predecessors,
}

impl<'a> Sequence<'a> {
    fn new(graph: &Graph, ranking: &Ranking, catalog: &'a Catalog, claims: &'a Claims) -> Self {
        let mut parents: Predecessors = ranking
            .order
            .iter()
            .filter(|issue| {
                let node = &graph.nodes[*issue];
                !node.untrusted && !node.opaque && node.status != Some(NodeStatus::Blocked)
            })
            .map(|issue| (issue.clone(), Vec::new()))
            .collect();
        for edge in graph.edges.difference(&graph.satisfied) {
            if let Some(parents) = parents.get_mut(&edge.to) {
                parents.push(edge.from.clone());
            }
        }
        Self {
            catalog,
            claims,
            parents,
        }
    }

    fn initial(&self) -> Usage {
        self.catalog
            .iter()
            .map(|(key, limit)| (key.clone(), i128::from(limit.used)))
            .collect()
    }

    fn ready(&self, issue: &IssueRef, merged: &BTreeSet<IssueRef>) -> bool {
        !merged.contains(issue)
            && self
                .parents
                .get(issue)
                .is_some_and(|parents| parents.iter().all(|parent| merged.contains(parent)))
    }

    fn violated_budget<'usage>(
        &self,
        issue: &IssueRef,
        used: &'usage Usage,
    ) -> Option<&'usage str> {
        let claims = self.claims.get(issue);
        used.iter().find_map(|(key, used)| {
            let delta = claims
                .and_then(|claims| claims.get(key))
                .copied()
                .unwrap_or_default();
            let next = *used + i128::from(delta);
            (!(0..=i128::from(self.catalog[key].capacity)).contains(&next)).then_some(key.as_str())
        })
    }

    fn after(&self, issue: &IssueRef, used: &Usage) -> Result<Usage, String> {
        if let Some(budget) = self.violated_budget(issue, used) {
            return Err(budget.to_owned());
        }
        let mut next = used.clone();
        if let Some(claims) = self.claims.get(issue) {
            for (key, delta) in claims {
                *next.get_mut(key).expect("validated catalog key") += i128::from(*delta);
            }
        }
        Ok(next)
    }

    fn step(&self, issue: &IssueRef, used: &Usage) -> Value {
        let headroom: BTreeMap<_, _> = used
            .iter()
            .map(|(key, value)| {
                let used =
                    u64::try_from(*value).expect("validated nonnegative usage within capacity");
                (key, self.catalog[key].capacity - used)
            })
            .collect();
        json!({"issue": issue.to_string(), "headroom": headroom})
    }

    fn requested(&self, order: &[IssueRef]) -> Value {
        let mut used = self.initial();
        let mut merged = BTreeSet::new();
        let mut steps = Vec::new();
        let mut failure = None;
        for issue in order {
            if !self.ready(issue, &merged) {
                failure = Some(
                    json!({"issue": issue.to_string(), "reason": "issue is repeated, held, unknown or has unmet prerequisites", "budget": null}),
                );
                break;
            }
            match self.after(issue, &used) {
                Ok(next) => {
                    used = next;
                    merged.insert(issue.clone());
                    steps.push(self.step(issue, &used));
                }
                Err(key) => {
                    failure = Some(
                        json!({"issue": issue.to_string(), "reason": "outside budget bounds", "budget": key}),
                    );
                    break;
                }
            }
        }
        json!({"fits": failure.is_none(), "steps": steps, "first_failure": failure})
    }

    fn recommend(&self, ranking: &Ranking) -> Value {
        let mut used = self.initial();
        let mut merged = BTreeSet::new();
        let mut steps = Vec::new();
        let mut soft_edges = Vec::new();
        loop {
            let (mut fitting, mut blocked) = (Vec::new(), Vec::new());
            for issue in ranking
                .order
                .iter()
                .filter(|issue| self.ready(issue, &merged))
            {
                match self.after(issue, &used) {
                    Ok(next) => fitting.push((issue, next)),
                    Err(key) => blocked.push((issue, key)),
                }
            }
            let mut choice = None;
            let mut best = Vec::new();
            for (issue, next) in fitting {
                let unblocked: Vec<_> = blocked
                    .iter()
                    .filter(|(task, _)| self.violated_budget(task, &next).is_none())
                    .collect();
                if choice.is_none() || unblocked.len() > best.len() {
                    choice = Some((issue, next));
                    best = unblocked;
                }
            }
            let Some((issue, next)) = choice else { break };
            for (to, budget) in best {
                soft_edges.push(
                    json!({"from": issue.to_string(), "to": to.to_string(), "budget": budget}),
                );
            }
            used = next;
            merged.insert(issue.clone());
            steps.push(self.step(issue, &used));
        }
        let mut remaining = Vec::new();
        for issue in &ranking.order {
            if merged.contains(issue) {
                continue;
            }
            let reason = if self.ready(issue, &merged) {
                json!({"reason": "outside budget bounds", "budget": self.violated_budget(issue, &used)})
            } else {
                json!({"reason": "held or unmet prerequisites", "budget": null})
            };
            remaining.push(json!({"issue": issue.to_string(), "detail": reason}));
        }
        json!({"complete": remaining.is_empty(), "steps": steps, "remaining": remaining, "soft_edges": soft_edges})
    }

    fn batch(&self, graph: &Graph, ranking: &Ranking, semaphores: &BTreeMap<String, u64>) -> Value {
        let batch = select(graph, ranking, semaphores);
        let mut violations = Vec::new();
        for (key, limit) in self.catalog {
            let (mut minimum, mut maximum) = (i128::from(limit.used), i128::from(limit.used));
            for delta in batch
                .selected
                .iter()
                .filter_map(|issue| self.claims.get(issue))
                .filter_map(|claims| claims.get(key))
                .map(|&delta| i128::from(delta))
            {
                minimum += delta.min(0);
                maximum += delta.max(0);
            }
            if minimum < 0 || maximum > i128::from(limit.capacity) {
                violations.push(json!({
                    "budget": key, "minimum_used": minimum.to_string(), "maximum_used": maximum.to_string(),
                    "capacity": limit.capacity,
                }));
            }
        }
        let members: Vec<_> = batch.selected.iter().map(ToString::to_string).collect();
        json!({"fits": violations.is_empty(), "members": members, "violations": violations})
    }
}

pub fn report(
    graph: &Graph,
    ranking: &Ranking,
    semaphores: &BTreeMap<String, u64>,
    catalog: &Catalog,
    claims: &Claims,
    requested: Option<&[IssueRef]>,
) -> Value {
    let sequence = Sequence::new(graph, ranking, catalog, claims);
    let catalog: BTreeMap<_, _> = catalog.iter().map(|(key, limit)| {
        (key, json!({"capacity": limit.capacity, "used": limit.used, "basis": limit.basis, "measured_at": limit.measured_at}))
    }).collect();
    let estimates: BTreeMap<_, _> = claims
        .iter()
        .map(|(issue, deltas)| (issue.to_string(), deltas))
        .collect();
    let ignored_untrusted: Vec<_> = graph.untrusted.iter().map(ToString::to_string).collect();
    json!({
        "_schema": crate::parley::schema_ref(super::RESULT),
        "event": "budget_plan",
        "catalog": catalog,
        "estimates": estimates,
        "recommended": sequence.recommend(ranking),
        "requested_order": requested.map(|order| sequence.requested(order)),
        "batch": sequence.batch(graph, ranking, semaphores),
        "ignored_untrusted": ignored_untrusted,
    })
}
