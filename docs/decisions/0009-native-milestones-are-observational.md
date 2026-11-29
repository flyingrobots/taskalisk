# 0009. Treat native milestones as observational metadata in v1

Status: DECIDED — APPROVE A: no native-milestone writes or mismatch diagnostics in v1. Recorded on 2026-11-28 by the lead assistant under delegated design authority. Repository integration and implementation remain open. This uses the ADR number already reserved in the supplied ledger. Ratified by the owner on 2026-11-28: asked "Do you ratify the eight rulings as yours, including the amendment to 0007?", the owner answered "yes".

## Ruling and rationale

Without a defined correspondence, a mismatch assertion has no defensible expected value. Observed native metadata may be shown, but cannot alter membership, planning, readiness or progress totals. The exact policy and its failure boundaries are in the [adopted rulings](decision-rulings.md). Request decision 6 is settled by option A with the clarifications in that record.

This adopts a present v1 scope. It does not create a separately deferred mapping project or promise future work.

The strongest alternatives were retained through review and rejected for these reasons: Mapping before v1 is a separate design cost without a demonstrated consumer need. Mirroring adds a second mutable store and an authority question. Titles and unrelated numeric identifiers are not a correspondence contract.

## Authority and reviewed evidence

James requested that the supplied ledger be filled and the decisions made. The supplied ledger, section 3, delegates its eight noncritical choices to the author after counsel, subject to owner override. These rulings are by the lead assistant exercising that delegation; they are not invented quotations or personal approvals by James. Original evidence is packet `P514d27359e40`, with file SHA-256 values preserved in the [evidence manifest](council/evidence-manifest.json). The revised proposal reviewed by all three independent same-model counsel agents has SHA-256 `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`.

Round 2 raised concrete scope and evidence defects. Round 3 approved the narrowed choices; final wording incorporates only the reviewed clarifications about identity, version-transition precedence, missing guard evidence and visible comments spanning runs. The [ledger](decisions-ledger.md) records each disposition. No approval here is a runtime test result, external mutation or newly observed personal approval by James.

## Required actions and reconsideration

The implementation/integration actions are A-07 in the ledger. Each has an owner, observable acceptance criteria and an OPEN status until evidence is recorded. These actions implement a settled design; none is represented as already complete.

Reconsideration condition: A concrete consumer requests reconciliation of identified containers and native milestones; open a new proposal defining stable identities, cardinality, lifecycle and authority.

## Original argument submitted to counsel

The following argument is retained from revision 3 of the original request. Its historical claims and recommendations describe the submitted state; the ruling above and the pinned supplement govern current conclusions. It preserves the options, benefits, costs and trade-offs without implying that every reported source fact was independently rechecked.

This decision asks what Taskalisk does with GitHub's native milestones in v1. The recommendation is corrected in revision 2: no writes, and no mismatch diagnostics either, until a mapping exists.

### Background

Revision 1 recommended "report mismatches only, no mapping needed". Advisor A pointed out that this contradicts itself: a mismatch is a comparison against an expected correspondence, and without the correspondence nothing can be called a mismatch. The ADR on PR 148 already says this correctly, by deferring the mismatch finding. Revision 1 regressed it.

GitHub lets an issue have one milestone. Advisor B states that this limit is real; it is UNVERIFIED here, because the search made for it returned nothing on the point.

### Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. No writes and no mismatch diagnostics. Native metadata may be shown as observed | Honest: it claims nothing the model cannot support. | GitHub's milestone pages may differ from the graph, silently. | Accuracy, against drift nobody is told about. |
| B. Define a mapping, then report mismatches | Drift becomes visible. | The mapping must be designed first. | Visibility, at a design cost. |
| C. Mirror containers into native milestones | GitHub's pages match the graph. | Needs the mapping, and writes a second store. | Convenience, against a second authority. |

_Table 8.1. Three treatments of native milestones. Only option A needs no mapping._

### Recommendation

If this were my project, I would choose option A for v1, and take up option B when someone needs the report.

### Alternatives considered

- **Match by title.** Rejected. Titles change and can repeat.
- **Match by number.** Rejected. Nothing links a milestone's number to a container.

Decision 6 is the lowest-stakes decision here, and nothing is blocked by it.
