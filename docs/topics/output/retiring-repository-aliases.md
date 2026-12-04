# Validate retirement of a repository alias

Before removing an alias, pause dispatch and settle claims in the affected scope. Compare the issues named by the same roots and frontmatter references before and after the change. Use the GitHub provider instance, numeric repository ID and issue number as the comparison key. Keep the scope paused until the graph and destination policy pass their separate checks. [ADR 0016](../../adr/0016-transparent-repository-moves.md)

## Worked example

The alias replay fixture maps `legacy/alpha#1` to `moved/zeta#1`. Both addresses resolve to GitHub repository ID 23 before reuse. The ready task competes with `middle/work#1` for a hold and wins under its retained ordering name. In the example, a new repository with ID 99 takes the old name and has its own issue #1. The fixture gives it an independently observed ordering name, `aaa/replacement`. The table shows the observed results of replay and identity-mapped comparison. [Alias replay fixture](../../../tests/fixtures/live/alias-replay.json)

| Case | Planner result | Identity comparison | Dispatch decision |
| --- | --- | --- | --- |
| Verified alias before reuse | Batch proposes `moved/zeta#1`, repository ID 23 | Baseline | Apply the current destination and claim checks |
| Alias still configured after reuse | Planner refuses with `historical_name_reused` | Required identity is unresolved | Keep paused |
| Alias removed with the old root intact | Batch proposes `legacy/alpha#1`, repository ID 99 | Nodes, readiness, rank and batch differ | Keep paused |
| Alias removed after correcting the root and original issue’s `.id` | Batch again proposes `moved/zeta#1`, repository ID 23 | The identity-mapped graph and batch match the baseline | Require fresh destination checks |

*Table 1. Reusing an issue number can change the selected task while producing a valid plan.*

## Evidence to review

1. Retain the alias-enabled baseline captured before reuse. Preserve the original repository ID, the canonical destination, the authored references and their source locations. Use the retained baseline even if the latest live alias check now refuses.
2. Inspect every authorized root, `.id`, `.blocked_by` and `.children` that uses the historical name. Include closed prerequisites and containers reached by discovery. An unreadable required issue or an out-of-scope reference leaves the check unresolved.
3. Capture the candidate after approved root or frontmatter corrections and deliberate alias removal. Preserve the other inputs, including ordering anchors. Replay both snapshots from their retained evidence. Compare enrolled task and container identities, typed edges, frontier, rank and ordered batch. A valid plan alone can still select repository ID 99, as Table 1 shows.
4. Retain both capture digests, the identity comparison and a separate live destination policy result. Keep affected work paused on a mismatch, an unverifiable observation or a policy refusal. A matching comparison leaves the executor responsible for fresh eligibility and claim checks.

## Recovery options

- Correct the affected references to the current canonical repository when its continuity is verified and the edits are approved. Recompile and replay the corrected graph before removing the alias.
- Restore the approved alias if GitHub again provides acceptable evidence for the historical name and the destination still has the expected numeric ID. While the old name points to a different repository, restoring the alias preserves the refusal.
- Hold dispatch when neither recovery is available. Preserve the unresolved references and their observations for maintainer review. Any change to the accepted retirement policy requires a separate maintainer decision.
