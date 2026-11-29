# 0012. Keep gates, acceptance and view scope narrow

Status: DECIDED — APPROVE A: existing task types, human container acceptance, home-repository view membership and writes. Recorded on 2026-11-28 by the lead assistant under delegated design authority. Repository integration and implementation remain open. This uses the ADR number already reserved in the supplied ledger. Ratified by the owner on 2026-11-28: asked "Do you ratify the eight rulings as yours, including the amendment to 0007?", the owner answered "yes".

## Ruling and rationale

The three independent refusals keep v1 within the existing type and authority contracts. The local publishing scope does not remove the compiler's existing external-prerequisite observation capability. The exact policy and its failure boundaries are in the [adopted rulings](decision-rulings.md). Request decision 11 is settled by option A with the clarifications in that record.

0012a: no new gate type. 0012b: no automatic container closure. 0012c: local view membership/publication; preserve external prerequisite edges.

The strongest alternatives were retained through review and rejected for these reasons: A new gate member in a closed type set needs a format decision. Automatic closure would equate task completion with acceptance of the milestone outcome. Cross-repository membership or publication needs a separate observation/identity/authority design. The latter two are not inherently format changes.

## Authority and reviewed evidence

James requested that the supplied ledger be filled and the decisions made. The supplied ledger, section 3, delegates its eight noncritical choices to the author after counsel, subject to owner override. These rulings are by the lead assistant exercising that delegation; they are not invented quotations or personal approvals by James. Original evidence is packet `P514d27359e40`, with file SHA-256 values preserved in the [evidence manifest](council/evidence-manifest.json). The revised proposal reviewed by all three independent same-model counsel agents has SHA-256 `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`.

Round 2 raised concrete scope and evidence defects. Round 3 approved the narrowed choices; final wording incorporates only the reviewed clarifications about identity, version-transition precedence, missing guard evidence and visible comments spanning runs. The [ledger](decisions-ledger.md) records each disposition. No approval here is a runtime test result, external mutation or newly observed personal approval by James.

## Required actions and reconsideration

The implementation/integration actions are A-07, A-08 in the ledger. Each has an owner, observable acceptance criteria and an OPEN status until evidence is recorded. These actions implement a settled design; none is represented as already complete.

Reconsideration condition: Open a separate proposal for the specific capability needed; do not reopen all three policies as an inseparable bundle.

## Original argument submitted to counsel

The following argument is retained from revision 3 of the original request. Its historical claims and recommendations describe the submitted state; the ruling above and the pinned supplement govern current conclusions. It preserves the options, benefits, costs and trade-offs without implying that every reported source fact was independently rechecked.

This decision asks the owner to confirm three things the ADR declines: a gate task type, automatic closing of containers, and cross-repository views. The recommendation is to accept all three. Revision 2 narrows the third and corrects an overstatement.

### Background

Revision 1 implied that each of the three would need a new format version. Advisor A corrected that. Only the gate type does, because it adds a value to the closed `.type` set. A closing policy and a rendering capability are not format changes.

The cross-repository refusal is scoped to this feature: no cross-repository view membership and no cross-repository publishing in v1. It does not remove the compiler's existing ability to follow prerequisites in other repositories. If the workflow cannot read an external prerequisite, the view must say so, and must never drop the dependency.

### Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Accept all three | The format stays at `issue-dag/2`. Closing a milestone stays a human act. v1 publishes in one repository. | A gate is expressed through ordinary edges. | A narrow v1, against directness. |
| B. Accept some | Targets only what the owner disagrees with. | Each exception needs its own design. | Flexibility, against scope. |
| C. Reject all three | More capability sooner. | Three designs that do not exist. | Capability, against undone design. |

_Table 13.1. Three responses to the refusals. Option A needs no new design._

### Recommendation

If this were my project, I would choose option A. All three advisors agree.

### Alternatives considered

- **Add a gate type without a version change.** Rejected. Changing a closed set is a format change.
- **Close a container when its children close.** Rejected. Closed children do not mean the outcome was accepted.

Decision 11 costs nothing to confirm, and it keeps v1 small.
