# 0013. Define the root, failure scope and board partition

Status: DECIDED — APPROVE clarified A: migrate the root, fail globally on semantic/authority errors, isolate presentation failures, classify every member once. Recorded on 2026-11-28 by the lead assistant under delegated design authority. Repository integration and implementation remain open. This uses the ADR number already reserved in the supplied ledger. Ratified by the owner on 2026-11-28: asked "Do you ratify the eight rulings as yours, including the amendment to 0007?", the owner answered "yes".

## Ruling and rationale

The strict hierarchy and complete compiler basis support reliable totals. A malformed comment does not invalidate valid peer data. The supplied predicate table needs explicit terminal-state guards and a complete member domain. The exact policy and its failure boundaries are in the [adopted rulings](decision-rulings.md). Request decision 12 is settled by option A with the clarifications in that record.

0013a: strict migration and no pre-migration Unassigned promise. 0013b: explicit failure matrix. 0013c: complete first-match predicates and count arithmetic.

The strongest alternatives were retained through review and rejected for these reasons: Treating the flat School root as valid would introduce a second undocumented root shape. Per-view semantic validity was not specified, so incomplete compilation still stops the whole run. Freezing all peers for a bad comment sacrifices availability without changing their valid inputs. Duplicate board columns break the partition. A global Unassigned row has no complete discovery universe in this v1 contract.

## Authority and reviewed evidence

James requested that the supplied ledger be filled and the decisions made. The supplied ledger, section 3, delegates its eight noncritical choices to the author after counsel, subject to owner override. These rulings are by the lead assistant exercising that delegation; they are not invented quotations or personal approvals by James. Original evidence is packet `P514d27359e40`, with file SHA-256 values preserved in the [evidence manifest](council/evidence-manifest.json). The revised proposal reviewed by all three independent same-model counsel agents has SHA-256 `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`.

Round 2 raised concrete scope and evidence defects. Round 3 approved the narrowed choices; final wording incorporates only the reviewed clarifications about identity, version-transition precedence, missing guard evidence and visible comments spanning runs. The [ledger](decisions-ledger.md) records each disposition. No approval here is a runtime test result, external mutation or newly observed personal approval by James.

## Required actions and reconsideration

The implementation/integration actions are A-05, A-06, A-09, A-12 in the ledger. Each has an owner, observable acceptance criteria and an OPEN status until evidence is recorded. These actions implement a settled design; none is represented as already complete.

Reconsideration condition: Measured refresh disruption and a concrete per-view validity design can motivate a successor failure-scope proposal; a defined complete task discovery scope can support a separate Unassigned report.

## Original argument submitted to counsel

The following argument is retained from revision 3 of the original request. Its historical claims and recommendations describe the submitted state; the ruling above and the pinned supplement govern current conclusions. It preserves the options, benefits, costs and trade-offs without implying that every reported source fact was independently rechecked.

This decision is new in revision 2. Advisor B noted that three owner-level points from the ADR's review were missing from revision 1. The ADR on PR 148 already takes a position on each, so the recommendation is to confirm those positions, and the owner may change any of them.

### Background

The first point is school#75. It lists tasks directly, so under the ADR's definition it is a milestone and not a ROADMAP, and the School repository would start with no root. The ADR's decision 29 proposes a migration: create milestone containers, move the tasks under them, and preview the result first.

The second point is the fail-closed scope. The ADR fails the whole run when the compile is invalid or incomplete, and skips only the affected views for a local finding, such as bad markers in one body. One bad issue can therefore freeze every view until it is fixed.

The third point is the board's column precedence, which decides the column of a task that fits two. The ADR's reference page gives a first-match order of eight columns.

### Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Confirm all three as the ADR states them | No redesign. The focused review examines a settled text. | A whole-run failure makes one bad issue visible everywhere. | Consistency, against a wide failure. |
| B. Confirm the migration and precedence, and narrow the failure scope to affected views | A bad issue freezes less. | Needs a per-view validity rule that does not exist. | Smaller failures, against new design. |
| C. Reopen all three | Full freedom. | Delays PR 148 further. | Choice, against time. |

_Table 14.1. Three ways to settle the ADR's open design points. Option A keeps the text that PR 148 already carries._

### Recommendation

If this were my project, I would choose option A. A whole-run failure is loud, and a stale view that looks current is the failure this feature exists to prevent. I would revisit the scope only if frozen views became a practical nuisance.

### Alternatives considered

- **Treat school#75 as the ROADMAP anyway.** Rejected. It would make "milestone" mean two things.
- **Let a task appear in two board columns.** Rejected. The counts would no longer add up.

Decision 12 exists so that nothing in the ADR is settled by silence. Each point is the owner's to change.
