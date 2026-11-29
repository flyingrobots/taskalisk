# 0007. The bulk-write guard classifies changes

Status: Accepted. Decided by the owner on 2026-11-28, after round 1 of counsel ([ledger](decisions-ledger.md)). The owner's words were "Revise it", read as approval of the revised guard below. Amended on 2026-11-28, with the owner's approval (see *Amendment*). Supersedes decision 30 of [0003](0003-milestone-and-roadmap-upkeep.md). Agent-written.

## Context

ADR 0003 limited one run to five changed regions. That number was the author's guess, and it failed the design's own arithmetic. A milestone had three regions, so a change touching two milestones and the ROADMAP was seven. A full refresh of six milestones and the ROADMAP was nineteen. A limit that ordinary runs trip gets overridden, and then it guards nothing.

A count also cannot tell a legitimate mass rewrite from a fault. A renderer or profile change re-renders every view by design. A renderer bug can do the same.

Each view has a digest over its own inputs, its renderer version and its profile version. That makes the cause of a change visible.

## Decision

The publisher classifies every view whose text would change, before it writes anything.

| Cause | Action |
| --- | --- |
| The view's inputs changed, and the renderer and profile versions did not | Write |
| The renderer or profile version changed, whether or not the inputs changed too | Refuse, unless the run was started explicitly for that purpose |
| Neither changed, but the text differs | Always refuse |

A count of publication targets is a backstop. A target is one designated comment. The number is set from a measurement of the enrolled targets, not chosen in advance.

1. Only enrolled containers in the home repository can be targets.
2. The whole change set is checked before the first write.
3. When the guard refuses, the run writes nothing. It never publishes part of a change.

## Consequences

- Ordinary changes are not blocked, however many targets they touch, up to the backstop.
- A renderer upgrade is a deliberate act, reviewed through a dry run first.
- The guard bounds one run. It does not bound repeated bad runs; the enrolment list and the pinned, approved executable do that.
- The backstop number is open until the inventory is measured. With one comment per container ([0004](0004-views-live-in-a-generated-comment.md)), the six school milestones and their ROADMAP are seven targets.

## Amendment

The table first said that changed inputs permit a write, and that a change *only* to the renderer or profile needs an explicit run. A run that changed both took the first row, so an input change could carry a renderer upgrade through. Two reviewers on PR 148 and counsel in round 2 each found this. The owner approved the correction on 2026-11-28, when ratifying the round 3 rulings.

1. Any renderer or profile change needs the explicit run, alone or together with an input change.
2. The writer compares the stored renderer and profile versions before it reads the digest. No extra hash is needed.
3. Text that differs with every identity unchanged is refused, but the cause is not assumed. A human edit, another workflow, corruption and nondeterminism look the same.
4. When the guard refuses, the run writes nothing. That guarantee belongs to the check before the first write. A failure after publication starts can still leave some comments written.
5. The count of seven targets in *Consequences* is an example from the school topology, not a measured inventory.

The full text is in the [decision rulings](decision-rulings.md), section 5.
