# 0007. The bulk-write guard classifies changes

Status: Accepted. Decided by the owner on 2026-11-28, after round 1 of counsel ([ledger](decisions-ledger.md)). The owner's words were "Revise it", read as approval of the revised guard below. Supersedes decision 30 of [0003](0003-milestone-and-roadmap-upkeep.md). Agent-written.

## Context

ADR 0003 limited one run to five changed regions. That number was the author's guess, and it failed the design's own arithmetic. A milestone had three regions, so a change touching two milestones and the ROADMAP was seven. A full refresh of six milestones and the ROADMAP was nineteen. A limit that ordinary runs trip gets overridden, and then it guards nothing.

A count also cannot tell a legitimate mass rewrite from a fault. A renderer or profile change re-renders every view by design. A renderer bug can do the same.

Each view has a digest over its own inputs, its renderer version and its profile version. That makes the cause of a change visible.

## Decision

The publisher classifies every view whose text would change, before it writes anything.

| Cause | Action |
| --- | --- |
| The view's inputs changed | Write |
| Only the renderer or profile version changed | Refuse, unless the run was started explicitly for that purpose |
| Neither changed, but the text differs | Always refuse; this is a renderer fault |

A count of publication targets is a backstop. A target is one designated comment. The number is set from a measurement of the enrolled targets, not chosen in advance.

1. Only enrolled containers in the home repository can be targets.
2. The whole change set is checked before the first write.
3. When the guard refuses, the run writes nothing. It never publishes part of a change.

## Consequences

- Ordinary changes are not blocked, however many targets they touch, up to the backstop.
- A renderer upgrade is a deliberate act, reviewed through a dry run first.
- The guard bounds one run. It does not bound repeated bad runs; the enrolment list and the pinned, approved executable do that.
- The backstop number is open until the inventory is measured. With one comment per container ([0004](0004-views-live-in-a-generated-comment.md)), the six school milestones and their ROADMAP are seven targets.
