# 0010. Use a table board and retain the dependency graph

Status: DECIDED — APPROVE A: Markdown board table; retain the status-colored Mermaid dependency graph. Recorded on 2026-11-28 by the lead assistant under delegated design authority. Repository integration and implementation remain open. This uses the ADR number already reserved in the supplied ledger. Ratified by the owner on 2026-11-28: asked "Do you ratify the eight rulings as yours, including the amendment to 0007?", the owner answered "yes".

## Ruling and rationale

The table presents the status partition with a small implementation surface; the graph still explains dependencies. Both consume the same compiler basis and profile. The exact policy and its failure boundaries are in the [adopted rulings](decision-rulings.md). Request decision 7 is settled by option A with the clarifications in that record.

Budget the generated comment, preserve deterministic ordering and escaping, and validate the retained graph separately.

The strongest alternatives were retained through review and rejected for these reasons: A kanban-only board depends on destination rendering that was not verified in this exercise. Shipping both board forms duplicates output and validation work before a need is established. An image is not the specified deterministic text-rendering path.

## Authority and reviewed evidence

James requested that the supplied ledger be filled and the decisions made. The supplied ledger, section 3, delegates its eight noncritical choices to the author after counsel, subject to owner override. These rulings are by the lead assistant exercising that delegation; they are not invented quotations or personal approvals by James. Original evidence is packet `P514d27359e40`, with file SHA-256 values preserved in the [evidence manifest](council/evidence-manifest.json). The revised proposal reviewed by all three independent same-model counsel agents has SHA-256 `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`.

Round 2 raised concrete scope and evidence defects. Round 3 approved the narrowed choices; final wording incorporates only the reviewed clarifications about identity, version-transition precedence, missing guard evidence and visible comments spanning runs. The [ledger](decisions-ledger.md) records each disposition. No approval here is a runtime test result, external mutation or newly observed personal approval by James.

## Required actions and reconsideration

The implementation/integration actions are A-06 in the ledger. Each has an owner, observable acceptance criteria and an OPEN status until evidence is recorded. These actions implement a settled design; none is represented as already complete.

Reconsideration condition: A concrete request for kanban is accompanied by a representative live render, readable large-board behavior and a versioned view proposal.

## Original argument submitted to counsel

The following argument is retained from revision 3 of the original request. Its historical claims and recommendations describe the submitted state; the ruling above and the pinned supplement govern current conclusions. It preserves the options, benefits, costs and trade-offs without implying that every reported source fact was independently rechecked.

This decision is about the board only. The recommendation is a Markdown table for the board in v1. The status-coloured Mermaid dependency graph stays, and revision 2 says so explicitly, because revision 1 could be read as dropping it.

### Background

The owner reports that GitHub renders Mermaid 12.1.0, which supports `kanban` (OWNER-REPORTED). The `kanban` type is newer than most, and the Markdown rules warn that beta syntax changes between releases.

### Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. A Markdown table for the board | Renders everywhere and needs no diagram version. | Plainer than a board. | Reliability, against appearance. |
| B. A Mermaid `kanban` block | Looks like a board. | Depends on rendering that is not checked here. | Appearance, against an unchecked dependency. |
| C. Both | Rich when it renders, legible when it does not. | Twice the output to test. | Richness, against complexity. |

_Table 9.1. Three board forms. All three keep the dependency graph; only the board changes._

### Recommendation

If this were my project, I would choose option A for v1, and add the kanban block as a later view version after one live render check. All three advisors agree.

### Alternatives considered

- **Ship the kanban block unchecked.** Rejected. A block that fails to render shows nothing.
- **An image of the board.** Rejected. The writer cannot regenerate it.

Decision 7 is reversible: moving to kanban later is a new view version.
