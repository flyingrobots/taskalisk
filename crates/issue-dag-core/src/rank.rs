//! Ranking under `issue-dag-planning/2` (rules K1 to K8): the score of each
//! open node, the rank order, the waves and the critical path of a graph a
//! run reported.

use std::collections::{BTreeMap, BTreeSet};

use crate::plan::{Graph, Indexed, NodeStatus, PlanningProfile};
use crate::reference::IssueRef;

/// The ranking of a graph's open nodes (rules K1 to K8).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ranking {
    /// The score of each open node (rule K5).
    pub scores: BTreeMap<IssueRef, u64>,
    /// The terms of each open node's score (rules K1 to K5).
    pub terms: BTreeMap<IssueRef, Terms>,
    /// Every open node in rank order (rule K6).
    pub order: Vec<IssueRef>,
    /// The ready set in rank order (rules Q1 and K6).
    pub ready: Vec<IssueRef>,
    /// The waves (rule K7): wave `k` holds the nodes of level `k`, each in
    /// rank order. Wave 0 is the ready set. Tasks waiting on an unsatisfied
    /// closed prerequisite, directly or transitively, have no forecast wave.
    pub waves: Vec<Vec<IssueRef>>,
    /// The critical path (rule K8), from its first node to its last; empty
    /// when the graph has no open node.
    pub critical_path: Vec<IssueRef>,
    /// Estimated critical path when the planning profile uses hours for depth.
    pub weighted_critical_path: Option<WeightedCriticalPath>,
}

/// The estimated-hours critical path and the effective cost of a missing estimate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeightedCriticalPath {
    /// Open tasks on the path, starting with the prerequisite.
    pub nodes: Vec<IssueRef>,
    /// Sum of their effective estimates, or zero for an empty path.
    pub total_hours: u64,
    /// Effective estimate for an open task without a size.
    pub default_hours: u64,
}

const DEFAULT_ESTIMATE_HOURS: u64 = 1;

/// The terms of a score (rules K1 to K5): the value of each. The score is
/// the sum of each value times its weight, [`Terms::WEIGHTS`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Terms {
    /// K4: 1 when the status is in flight, else 0.
    pub in_flight: u64,
    /// K4: 1 when the status is `parked`, else 0.
    pub parked: u64,
    /// K1: the open nodes it transitively unblocks.
    pub descendants: u64,
    /// The longest remaining chain, including this task, measured in nodes
    /// under K2 or estimated hours under the weighted profile.
    pub critical_path_depth: u64,
    /// K3: its children in the reduced graph.
    pub out_degree: u64,
}

impl Terms {
    /// The weight of each term (rule K5), by name, in the order of
    /// [`Terms::points`].
    pub const WEIGHTS: [(&'static str, u64); 5] = [
        ("in_flight", 1000),
        ("parked", 500),
        ("descendants", 100),
        ("critical_path_depth", 10),
        ("out_degree", 1),
    ];

    /// Each term as (name, value, weight, points), points being value
    /// times weight.
    #[must_use]
    pub fn points(&self) -> [(&'static str, u64, u64, u64); 5] {
        let values = [
            self.in_flight,
            self.parked,
            self.descendants,
            self.critical_path_depth,
            self.out_degree,
        ];
        let mut out = [("", 0, 0, 0); 5];
        for (slot, ((name, weight), value)) in
            out.iter_mut().zip(Self::WEIGHTS.into_iter().zip(values))
        {
            *slot = (name, value, weight, value * weight);
        }
        out
    }

    /// The score (rule K5): the sum of the points.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.points().iter().map(|p| p.3).sum()
    }
}

/// Ranks the open nodes of a graph. `None` when its edges form a cycle
/// (rule G4), where no rank is defined; a graph a run reports never does.
#[must_use]
pub fn rank(graph: &Graph) -> Option<Ranking> {
    rank_with_profile(graph, PlanningProfile::V2)
}

/// Ranks open nodes under the ranking rules of the selected planning profile.
/// A cyclic graph has no ranking.
#[must_use]
pub fn rank_with_profile(graph: &Graph, profile: PlanningProfile) -> Option<Ranking> {
    rank_with_ordering(graph, profile, ToString::to_string)
}

pub fn rank_with_ordering(
    graph: &Graph,
    profile: PlanningProfile,
    ordering_key: impl Fn(&IssueRef) -> String,
) -> Option<Ranking> {
    let indexed = Indexed::of(graph);
    let (topological, cyclic) = indexed.kahn();
    if !cyclic.is_empty() {
        return None;
    }
    let ids = &indexed.ids;
    let n = ids.len();
    let hours = (profile == PlanningProfile::WeightedCriticalPath).then(|| {
        ids.iter()
            .map(|id| {
                graph.nodes[id]
                    .size_hours
                    .map_or(DEFAULT_ESTIMATE_HOURS, u64::from)
            })
            .collect::<Vec<_>>()
    });
    // K6 compares identifiers as text: the canonical form, by code point,
    // which is the byte order of its UTF-8.
    let text: Vec<String> = ids.iter().map(ordering_key).collect();
    let position: BTreeMap<&IssueRef, usize> =
        ids.iter().enumerate().map(|(i, id)| (id, i)).collect();
    // The reduced graph (G5). It has the reachability of the graph, so K1,
    // K2 and K7 read it too.
    let mut children = vec![Vec::new(); n];
    let mut parents = vec![Vec::new(); n];
    for edge in graph.edges.difference(&graph.redundant) {
        if let (Some(&from), Some(&to)) = (position.get(&edge.from), position.get(&edge.to)) {
            children[from].push(to);
            parents[to].push(from);
        }
    }

    // K1 and K2, in reverse topological order: descendant sets as bit sets.
    let words = n.div_ceil(64);
    let mut below = vec![Vec::new(); n];
    let mut depth = hours.clone().unwrap_or_else(|| vec![1; n]);
    for &u in topological.iter().rev() {
        let mut set = vec![0_u64; words];
        for &c in &children[u] {
            set[c / 64] |= 1 << (c % 64);
            for (word, child_word) in set.iter_mut().zip(&below[c]) {
                *word |= child_word;
            }
            let cost = hours.as_ref().map_or(1, |hours| hours[u]);
            depth[u] = depth[u].max(depth[c] + cost);
        }
        below[u] = set;
    }
    // K7, in topological order.
    let mut level = vec![0_usize; n];
    for &u in &topological {
        for &c in &children[u] {
            level[c] = level[c].max(level[u] + 1);
        }
    }

    // K3 to K5, with the version-three K9 ranking inputs.
    let declared_bonuses = !matches!(
        profile,
        PlanningProfile::V3 | PlanningProfile::V4 | PlanningProfile::LifecycleAudit
    );
    let terms: Vec<Terms> = (0..n)
        .map(|u| {
            let status = graph.nodes.get(&ids[u]).and_then(|node| node.status);
            Terms {
                in_flight: u64::from(in_flight(status, declared_bonuses)),
                parked: u64::from(declared_bonuses && status == Some(NodeStatus::Parked)),
                descendants: below[u].iter().map(|w| u64::from(w.count_ones())).sum(),
                critical_path_depth: depth[u],
                out_degree: children[u].len() as u64,
            }
        })
        .collect();
    let score: Vec<u64> = terms.iter().map(Terms::total).collect();

    // K6.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| score[b].cmp(&score[a]).then_with(|| text[a].cmp(&text[b])));

    // K7: each wave in rank order.
    let waves = forecast_waves(graph, ids, &topological, &children, &level, &order);

    // K8: from the open node with the greatest (level, identifier), back
    // through the reduced predecessor with the greatest pair.
    let key = |u: &usize| (level[*u], &text[*u]);
    let critical_path = trace_path(ids, &parents, (0..n).max_by_key(key), key);

    let weighted_critical_path = hours.map(|mut totals| {
        for &u in &topological {
            if let Some(longest) = parents[u].iter().map(|&p| totals[p]).max() {
                totals[u] += longest;
            }
        }
        let key = |u: &usize| (totals[*u], level[*u], &text[*u]);
        let end = (0..n).max_by_key(key);
        WeightedCriticalPath {
            nodes: trace_path(ids, &parents, end, key),
            total_hours: end.map_or(0, |u| totals[u]),
            default_hours: DEFAULT_ESTIMATE_HOURS,
        }
    });

    Some(Ranking {
        scores: (0..n).map(|u| (ids[u].clone(), score[u])).collect(),
        terms: (0..n).map(|u| (ids[u].clone(), terms[u])).collect(),
        ready: order
            .iter()
            .filter(|&&u| graph.ready.contains(&ids[u]))
            .map(|&u| ids[u].clone())
            .collect(),
        order: order.iter().map(|&u| ids[u].clone()).collect(),
        waves,
        critical_path,
        weighted_critical_path,
    })
}

fn forecast_waves(
    graph: &Graph,
    ids: &[IssueRef],
    topological: &[usize],
    children: &[Vec<usize>],
    levels: &[usize],
    order: &[usize],
) -> Vec<Vec<IssueRef>> {
    let mut held = Vec::new();
    if !graph.closed_unsatisfied.is_empty() {
        let targets: BTreeSet<_> = graph
            .closed_unsatisfied
            .iter()
            .map(|edge| &edge.to)
            .collect();
        held = ids.iter().map(|id| targets.contains(id)).collect();
        for &issue in topological {
            if held[issue] {
                for &child in &children[issue] {
                    held[child] = true;
                }
            }
        }
    }
    let scheduled = || {
        order
            .iter()
            .copied()
            .filter(|&i| held.is_empty() || !held[i])
    };
    let count = scheduled()
        .map(|i| levels[i] + 1)
        .max()
        .unwrap_or_else(|| usize::from(!ids.is_empty()));
    let mut waves = vec![Vec::new(); count];
    for issue in scheduled() {
        waves[levels[issue]].push(ids[issue].clone());
    }
    waves
}

fn trace_path<K: Ord>(
    ids: &[IssueRef],
    parents: &[Vec<usize>],
    mut current: Option<usize>,
    key: impl Fn(&usize) -> K,
) -> Vec<IssueRef> {
    let mut nodes = Vec::new();
    while let Some(u) = current {
        nodes.push(ids[u].clone());
        current = parents[u].iter().copied().max_by_key(&key);
    }
    nodes.reverse();
    nodes
}

/// K4: whether a status is in flight.
const fn in_flight(status: Option<NodeStatus>, declared_bonuses: bool) -> bool {
    matches!(status, Some(NodeStatus::Wip | NodeStatus::InReview))
        || (declared_bonuses && matches!(status, Some(NodeStatus::InProgress)))
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::{Ranking, Terms, rank, rank_with_profile};
    use crate::plan::{Edge, Graph, Node, NodeStatus, PlanningProfile};
    use crate::reference::IssueRef;

    fn r(n: u32) -> IssueRef {
        IssueRef::parse(&format!("o/r#{n}")).expect("a reference")
    }

    fn open(status: NodeStatus) -> Node {
        Node {
            complete: false,
            opaque: false,
            untrusted: false,
            status: Some(status),
            holds: BTreeSet::new(),
            meters: Vec::new(),
            ..Node::default()
        }
    }

    /// A graph of open nodes `1..=n` with these edges, the redundant ones
    /// named, and the ready set rule Q1 gives.
    fn graph(n: u32, edges: &[(u32, u32)], redundant: &[(u32, u32)]) -> Graph {
        let edge = |&(from, to): &(u32, u32)| Edge {
            from: r(from),
            to: r(to),
        };
        let edges: BTreeSet<Edge> = edges.iter().map(edge).collect();
        let targets: BTreeSet<IssueRef> = edges.iter().map(|e| e.to.clone()).collect();
        Graph {
            nodes: (1..=n).map(|i| (r(i), open(NodeStatus::Open))).collect(),
            ready: (1..=n).map(r).filter(|i| !targets.contains(i)).collect(),
            redundant: redundant.iter().map(edge).collect(),
            edges,
            ..Graph::default()
        }
    }

    fn ids(items: &[u32]) -> Vec<IssueRef> {
        items.iter().copied().map(r).collect()
    }

    #[test]
    fn waves_do_not_forecast_tasks_held_by_an_unsatisfied_closed_prerequisite() {
        let mut graph = graph(4, &[(1, 2), (3, 4)], &[]);
        graph.nodes.insert(
            r(5),
            Node {
                complete: true,
                ..Node::default()
            },
        );
        graph.closed_unsatisfied.insert(Edge {
            from: r(5),
            to: r(1),
        });
        graph.ready.remove(&r(1));

        let ranking = ranked(&graph);
        assert_eq!(ranking.ready, ids(&[3]));
        assert_eq!(ranking.waves, [ids(&[3]), ids(&[4])]);
        assert_eq!(ranking.order.len(), 4);
    }

    fn ranked(graph: &Graph) -> Ranking {
        rank(graph).expect("an acyclic graph")
    }

    #[test]
    fn k5_the_score_counts_descendants_depth_and_reduced_out_degree() {
        // 1 -> 2 -> 3, and 1 -> 3, which the reduction removes.
        let g = graph(3, &[(1, 2), (2, 3), (1, 3)], &[(1, 3)]);
        let ranking = ranked(&g);
        // 1: two descendants, depth 3, one reduced out-edge.
        assert_eq!(ranking.scores[&r(1)], 200 + 30 + 1);
        assert_eq!(ranking.scores[&r(2)], 100 + 20 + 1);
        assert_eq!(ranking.scores[&r(3)], 10);
    }

    #[test]
    fn k5_the_terms_of_each_score_are_exposed_and_sum_to_it() {
        // 1 -> 2 -> 3, and 1 -> 3, which the reduction removes; 1 is parked.
        let mut g = graph(3, &[(1, 2), (2, 3), (1, 3)], &[(1, 3)]);
        g.nodes.insert(r(1), open(NodeStatus::Parked));
        g.nodes.insert(r(2), open(NodeStatus::Wip));
        let ranking = ranked(&g);
        let one = ranking.terms[&r(1)];
        assert_eq!(
            one,
            Terms {
                in_flight: 0,
                parked: 1,
                descendants: 2,
                critical_path_depth: 3,
                out_degree: 1,
            }
        );
        assert_eq!(ranking.terms[&r(2)].in_flight, 1);
        assert_eq!(
            one.points(),
            [
                ("in_flight", 0, 1000, 0),
                ("parked", 1, 500, 500),
                ("descendants", 2, 100, 200),
                ("critical_path_depth", 3, 10, 30),
                ("out_degree", 1, 1, 1),
            ]
        );
        for (id, terms) in &ranking.terms {
            assert_eq!(terms.total(), ranking.scores[id], "{id}");
        }
        assert_eq!(ranking.terms.len(), ranking.scores.len());
    }

    #[test]
    fn k4_in_flight_and_parked_statuses_add_their_weights() {
        let mut g = graph(6, &[], &[]);
        let statuses = [
            (1, NodeStatus::InProgress, 1010),
            (2, NodeStatus::Wip, 1010),
            (3, NodeStatus::InReview, 1010),
            (4, NodeStatus::Parked, 510),
            (5, NodeStatus::Blocked, 10),
            (6, NodeStatus::Open, 10),
        ];
        for (n, status, _) in statuses {
            g.nodes.insert(r(n), open(status));
        }
        let ranking = ranked(&g);
        for (n, _, score) in statuses {
            assert_eq!(ranking.scores[&r(n)], score, "o/r#{n}");
        }
    }

    #[test]
    fn k6_equal_scores_are_ordered_by_identifier_as_text() {
        let g = graph(10, &[], &[]);
        let ranking = ranked(&g);
        assert_eq!(ranking.ready, ids(&[1, 10, 2, 3, 4, 5, 6, 7, 8, 9]));
        assert_eq!(ranking.order, ranking.ready);
    }

    #[test]
    fn k6_higher_scores_rank_first() {
        // 3 -> 1: o/r#3 (score 121) outranks o/r#1 and o/r#2 (10 each).
        let g = graph(3, &[(3, 1)], &[]);
        let ranking = ranked(&g);
        assert_eq!(ranking.order, ids(&[3, 1, 2]));
        assert_eq!(ranking.ready, ids(&[3, 2]));
    }

    #[test]
    fn k7_waves_hold_the_nodes_of_each_level_in_rank_order() {
        // 1 -> 2 -> 4, 3 -> 4, 5 alone.
        let g = graph(5, &[(1, 2), (2, 4), (3, 4)], &[]);
        let ranking = ranked(&g);
        assert_eq!(ranking.waves, vec![ids(&[1, 3, 5]), ids(&[2]), ids(&[4])]);
        assert_eq!(ranking.waves[0], ranking.ready);
    }

    #[test]
    fn k8_the_critical_path_follows_the_greatest_level_and_identifier() {
        // 1 -> 2 -> 6, 5 -> 6 and 3 -> 4: the path ends at o/r#6, the one
        // node of level 2, and steps back to the predecessor of greater
        // level, o/r#2, not o/r#5.
        let g = graph(6, &[(1, 2), (2, 6), (5, 6), (3, 4)], &[]);
        let ranking = ranked(&g);
        assert_eq!(ranking.critical_path, ids(&[1, 2, 6]));
    }

    #[test]
    fn weighted_path_keeps_the_hop_path_and_uses_hours_for_score_depth() {
        let mut g = graph(5, &[(1, 2), (2, 3), (1, 3)], &[(1, 3)]);
        for issue in 1..=5 {
            g.nodes.get_mut(&r(issue)).expect("node").size_hours =
                Some(if issue == 5 { 8 } else { 1 });
        }

        let baseline = ranked(&g);
        let weighted =
            rank_with_profile(&g, PlanningProfile::WeightedCriticalPath).expect("an acyclic graph");
        assert_eq!(weighted.critical_path, ids(&[1, 2, 3]));
        let hours = weighted.weighted_critical_path.expect("weighted profile");
        assert_eq!(hours.nodes, ids(&[5]));
        assert_eq!(hours.total_hours, 8);
        assert_eq!(hours.default_hours, 1);
        assert_eq!(baseline.terms[&r(5)].critical_path_depth, 1);
        assert_eq!(weighted.terms[&r(5)].critical_path_depth, 8);
        assert_eq!(weighted.terms[&r(1)].critical_path_depth, 3);
        assert_eq!(baseline.ready, ids(&[1, 4, 5]));
        assert_eq!(weighted.ready, ids(&[1, 5, 4]));
    }

    #[test]
    fn weighted_path_without_estimates_preserves_ranking_and_ties() {
        let g = graph(6, &[(1, 2), (2, 6), (5, 6), (3, 4)], &[]);
        let baseline = ranked(&g);
        let mut weighted =
            rank_with_profile(&g, PlanningProfile::WeightedCriticalPath).expect("an acyclic graph");
        let hours = weighted
            .weighted_critical_path
            .take()
            .expect("weighted profile");
        assert_eq!(hours.nodes, baseline.critical_path);
        assert_eq!(hours.total_hours, 3);
        assert_eq!(weighted, baseline);
    }

    #[test]
    fn k8_the_critical_path_uses_the_reduced_graph() {
        // 1 -> 2 -> 3 and 1 -> 3: 3's reduced predecessor is 2 only.
        let g = graph(3, &[(1, 2), (2, 3), (1, 3)], &[(1, 3)]);
        assert_eq!(ranked(&g).critical_path, ids(&[1, 2, 3]));
    }

    #[test]
    fn k8_ties_on_level_take_the_greater_identifier_as_text() {
        let g = graph(10, &[], &[]);
        assert_eq!(ranked(&g).critical_path, ids(&[9]));
    }

    #[test]
    fn k8_no_open_node_gives_no_critical_path() {
        let mut g = graph(1, &[], &[]);
        g.nodes.get_mut(&r(1)).expect("node").complete = true;
        g.ready.clear();
        let ranking = ranked(&g);
        assert_eq!(ranking.critical_path, Vec::<IssueRef>::new());
        assert_eq!(ranking.waves, Vec::<Vec<IssueRef>>::new());
        assert_eq!(ranking.scores, BTreeMap::new());
    }

    #[test]
    fn g4_a_cycle_has_no_ranking() {
        let g = graph(2, &[(1, 2), (2, 1)], &[]);
        assert_eq!(rank(&g), None);
    }

    #[test]
    fn complete_nodes_are_not_ranked() {
        let mut g = graph(2, &[], &[]);
        g.nodes.get_mut(&r(2)).expect("node").complete = true;
        g.ready.remove(&r(2));
        let ranking = ranked(&g);
        assert_eq!(ranking.scores, BTreeMap::from([(r(1), 10)]));
    }
}
