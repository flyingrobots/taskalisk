# agents 0001 (provisional). Track canonical skill sources and exact installation records

Status: DECIDED — APPROVE C: install records for repository-backed skills; tracked canonical source for local-only skills. Recorded on 2026-11-28 by the lead assistant under delegated design authority. Repository integration and implementation remain open. The external ADR identifier is provisional and must be checked before placement in its repository. Ratified by the owner on 2026-11-28: asked "Do you ratify the eight rulings as yours, including the amendment to 0007?", the owner answered "yes".

## Ruling and rationale

Source and installation are different responsibilities. The hybrid rule retains authoritative local-only content without duplicating every repository-backed installation's history. The exact policy and its failure boundaries are in the [adopted rulings](../../decision-rulings.md). Request decision 9 is settled by option C with the clarifications in that record.

A lock is not a backup. Refuse dirty destructive changes until durable preservation is verified; stage replacement before activation.

The strongest alternatives were retained through review and rejected for these reasons: Tracking every installed body improves offline availability but duplicates source history and upgrade diffs. Record-only tracking for all skills loses local-only source. Tracking nothing loses identity and recoverability. A single archive is less reviewable. A deliberate mirror remains possible if availability demands it.

## Authority and reviewed evidence

James requested that the supplied ledger be filled and the decisions made. The supplied ledger, section 3, delegates its eight noncritical choices to the author after counsel, subject to owner override. These rulings are by the lead assistant exercising that delegation; they are not invented quotations or personal approvals by James. Original evidence is packet `P514d27359e40`, with file SHA-256 values preserved in the [evidence manifest](../evidence-manifest.json). The revised proposal reviewed by all three independent same-model counsel agents has SHA-256 `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`.

Round 2 raised concrete scope and evidence defects. Round 3 approved the narrowed choices; final wording incorporates only the reviewed clarifications about identity, version-transition precedence, missing guard evidence and visible comments spanning runs. The [ledger](../../decisions-ledger.md) records each disposition. No approval here is a runtime test result, external mutation or newly observed personal approval by James.

## Required actions and reconsideration

The implementation/integration actions are A-13, A-14 in the ledger. Each has an owner, observable acceptance criteria and an OPEN status until evidence is recorded. These actions implement a settled design; none is represented as already complete.

Reconsideration condition: A documented offline-retention requirement or new installation transform changes the actual identity/recovery requirements.

## Original argument submitted to counsel

The following argument is retained from revision 3 of the original request. Its historical claims and recommendations describe the submitted state; the ruling above and the pinned supplement govern current conclusions. It preserves the options, benefits, costs and trade-offs without implying that every reported source fact was independently rechecked.

This decision concerns `flyingrobots/agents#2`, not ADR 0003. The recommendation stands, with one rule added from advisor A: a reinstall must preserve local changes.

### Background

`sync-agents --skill` copies a skill into the hub, and `.skill-lock.json` records installs. Revision 1 could not say whether `footprint` had its own repository. It does: its checkout's origin is `flyingrobots/footprint` (VERIFIED). Both untracked installs in the hub are therefore repository-backed.

### Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Track installed bodies | Works with no network. | Duplicated history, large upgrade diffs. | Self-containment, against duplication. |
| B. Track the install record only | Small, and checkable by digest. | The source must be reachable. | Small, against a network dependency. |
| C. Hybrid: records for repository-backed skills, tracked source for local-only ones | Each skill is stored once. | Two rules to keep straight. | Fit, against a second rule. |

_Table 11.1. Three tracking policies. Option C stores every skill exactly once._

The record should name the source repository, the resolved commit, the skill's path and a digest of the installed content. A tag is a useful label, but the commit is the identity. A lock record establishes identity; it is not a backup.

### Recommendation

If this were my project, I would choose option C, and add advisor A's rule: a reinstall or upgrade detects local modifications and preserves them before replacing a copy. Without that rule, an installed copy can hold the only version of someone's latest edits.

### Alternatives considered

- **Track nothing.** Rejected. Local-only skills would be lost.
- **One archive of every skill.** Rejected. Harder to review than either rule.

Decision 9 blocks nothing in Taskalisk, and can be answered on its own issue.
