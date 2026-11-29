# Taskalisk — Decisions Requested

Revision 4, 2026-11-28. **No design decision remains open in this packet.** The four owner choices from round 1 are preserved, and the eight remaining choices have been decided under the delegation in the original ledger after rounds 2 and 3 of counsel. The [completed ledger](decisions-ledger.md) records the outcomes and open implementation actions.

## Current state

The prior request is preserved in [its original form](https://github.com/flyingrobots/taskalisk/blob/9522dbd25acfd581503bd97a9cc03112276c070e/docs/decisions/decisions-request.md), and the exact [round 3 proposal](council/round-3-proposal.md) records what the final reviewers saw. The [adopted rulings](decision-rulings.md) contain the precise failure matrix, board predicates, scope and authority boundaries.

| Decision | Outcome | Remaining work |
| --- | --- | --- |
| [0008](0008-build-the-approved-source-revision.md) | APPROVE A: build the approved immutable Rust revision with locked dependencies and a controlled cache | A-02 |
| [0009](0009-native-milestones-are-observational.md) | APPROVE A: no native-milestone writes or mismatch diagnostics in v1 | A-07 |
| [0010](0010-a-table-board-with-a-dependency-graph.md) | APPROVE A: Markdown board table; retain the status-colored Mermaid dependency graph | A-06 |
| [0011](0011-review-the-revised-candidate-before-merging.md) | APPROVE A as procedure: recover PR 147 evidence; revise PR 148 before focused review | A-11 (A-10 is done) |
| [0012](0012-keep-gates-acceptance-and-view-scope-narrow.md) | APPROVE A: existing task types, human container acceptance, home-repository view membership and writes | A-07, A-08 |
| [0013](0013-define-the-root-failure-scope-and-board-partition.md) | APPROVE clarified A: migrate the root, fail globally on semantic/authority errors, isolate presentation failures, classify every member once | A-05, A-06, A-09, A-12 |
| [agents 0001 (provisional)](council/related/agents-0001-installed-skill-tracking.md) | APPROVE C: install records for repository-backed skills; tracked canonical source for local-only skills | A-13, A-14 |
| [skill-revise-from-feedback 0001 (provisional)](council/related/skill-revise-from-feedback-0001-private-until-deliberate-publication.md) | APPROVE A: retain the private policy; share only after preparation and an explicit owner choice | A-15 |

_Table 1. Eight settled choices and their follow-up actions. Implementation work is not an unanswered architectural question._

Integrate the records and revise PR 148's proposed reference before its focused review. PR 147 has since been merged through its own triage and merge gate. School migration and enrollment require the concrete reviewed edit plan; the automatic generated-write exemption remains inactive until its boundary evidence passes. No further owner confirmation is required to understand the decisions recorded here.

## Future proposals

Native-milestone integration and kanban remain outside this v1 contract. A specific consumer need plus an explicit mapping or verified rendering proposal can initiate a successor decision. The private skill stays private by policy until the owner requests sharing and the actual assumptions are documented. These are standing policies, not scheduled changes or separately deferred commitments.

Any later question should state the changed evidence and which existing ruling it reconsiders, preserving this packet as the prior decision basis.
