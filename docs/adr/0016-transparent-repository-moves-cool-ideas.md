# ADR 0016 · COOL IDEAS™

Companion to [ADR 0016](0016-transparent-repository-moves.md). These experiments can follow the transparent repository move rollout.

| Idea | What to build | First proof |
| --- | --- | --- |
| **Graph equivalence receipt** | Emit a compact, versioned receipt with capture digests and a deterministic comparison over identity-mapped nodes, typed edges, cycle findings, readiness and ordered batches. Give graph equivalence and destination preflight separate verdicts. | A rename preserves the graph digest. Changing one dependency changes it. Revoking dispatch scope produces a preflight refusal with the same graph digest. |
| **Move rehearsal from a capture** | Feed a captured graph and a proposed destination into an offline rehearsal that shows affected locations and predicts changes to graph output. Label simulated repository and policy observations explicitly in the output. | Rehearse both planned org moves from one baseline and show how a closed cross-repo prerequisite would resolve. The rehearsal produces no executable plan. |
| **Alias retirement report** | Count historical spellings by repository, issue state and field across the admitted graph. Show the exact places a cleanup would touch and the coverage limits of the scan. | A reference used only by a closed prerequisite keeps the alias on the report. The report makes its result relative to the scanned graph. |
| **Reviewed alias bundles** | Experiment with a repository-independent, versioned approval bundle pinned to an immutable revision. Bind approvals to the destination and policy scope, and make revocation visible in fresh preflight. | Two planners consume the same bundle and reproduce identical alias findings. A revoked approval blocks a fresh dispatch while the old capture still replays. |
| **Claim handoff with fencing** | Prototype an explicit coordinator handoff keyed by stable issue identity. Advance a fencing token so only the current owner can commit a coordinator-mediated completion. Enumerate side effects that would need their own fencing or idempotency contract. | An old worker wakes after a move and cannot complete the claim. A crash during handoff leaves one recoverable owner or a recoverable unclaimed state. |
| **Move fixture generator** | Transform names in a captured fixture while holding repository IDs constant, then inject collisions, stale redirects or trust changes. Keep the fixture inputs small enough to inspect in review. | Generate one valid rename and one old-name takeover with the same issue number. The first preserves graph meaning and the second refuses. |

Build the graph equivalence receipt first. It gives maintainers one artifact to attach to a cutover review and gives every later experiment the same observable comparison.
