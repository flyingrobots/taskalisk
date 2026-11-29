# skill-revise-from-feedback 0001 (provisional). Retain private visibility until deliberate publication

Status: DECIDED — APPROVE A: retain the private policy; share only after preparation and an explicit owner choice. Recorded on 2026-11-28 by the lead assistant under delegated design authority. Repository integration and implementation remain open. The external ADR identifier is provisional and must be checked before placement in its repository. Ratified by the owner on 2026-11-28: asked "Do you ratify the eight rulings as yours, including the amendment to 0007?", the owner answered "yes".

## Ruling and rationale

Interest from a second user neither supplies publication consent nor establishes that the skill's assumptions are documented. Private is a complete present policy. The exact policy and its failure boundaries are in the [adopted rulings](../../decision-rulings.md). Request decision 10 is settled by option A with the clarifications in that record.

No automatic trigger, scheduled visibility change, verified remote setting, or public-readiness attestation is implied.

The strongest alternatives were retained through review and rejected for these reasons: Publishing now has an audience benefit but readiness and disclosure intent are not established by this packet. A second-user trigger tests the wrong property. A sanitized parallel copy could drift; a different name does not solve undocumented assumptions.

## Authority and reviewed evidence

James requested that the supplied ledger be filled and the decisions made. The supplied ledger, section 3, delegates its eight noncritical choices to the author after counsel, subject to owner override. These rulings are by the lead assistant exercising that delegation; they are not invented quotations or personal approvals by James. Original evidence is packet `P514d27359e40`, with file SHA-256 values preserved in the [evidence manifest](../evidence-manifest.json). The revised proposal reviewed by all three independent same-model counsel agents has SHA-256 `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`.

Round 2 raised concrete scope and evidence defects. Round 3 approved the narrowed choices; final wording incorporates only the reviewed clarifications about identity, version-transition precedence, missing guard evidence and visible comments spanning runs. The [ledger](../../decisions-ledger.md) records each disposition. No approval here is a runtime test result, external mutation or newly observed personal approval by James.

## Required actions and reconsideration

The implementation/integration actions are A-15 in the ledger. Each has an owner, observable acceptance criteria and an OPEN status until evidence is recorded. These actions implement a settled design; none is represented as already complete.

Reconsideration condition: The owner requests sharing; inspect the actual content, dependencies, examples and intended audience before preparing a concrete publication action.

## Original argument submitted to counsel

The following argument is retained from revision 3 of the original request. Its historical claims and recommendations describe the submitted state; the ruling above and the pinned supplement govern current conclusions. It preserves the options, benefits, costs and trade-offs without implying that every reported source fact was independently rechecked.

This decision also stands apart from ADR 0003. The recommendation is to keep the repository private for now. Revision 2 withdraws the "second user" trigger and corrects an inconsistency.

### Background

Revision 1's summary said to keep the skill private, and its section chose "public later, after a second user". Advisor B caught the mismatch. Advisor A argued the trigger is arbitrary: a second user is neither necessary nor sufficient for a repository to be ready to publish. Advisor C accepted the trigger.

### Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Private, until the owner chooses to share it and its assumptions are documented | No obligation to outsiders. Publishing is a deliberate act. | Others cannot install it meanwhile. | Privacy, against reach. |
| B. Public now | Others can use it. | It names internal conventions that are not documented for outsiders. | Reach, against unfinished documentation. |
| C. Public when a second user appears | A clear trigger. | The trigger says nothing about readiness. | A simple rule that tests the wrong thing. |

_Table 12.1. Three visibility policies. Option A ties publishing to readiness, and option C ties it to an event._

### Recommendation

If this were my project, I would choose option A. I proposed option C in revision 1, and advisor A's objection is right: readiness is about what the repository exposes and explains, not about who has asked.

### Alternatives considered

- **A sanitised public copy.** Rejected. It would drift from the copy actually used.
- **A different public name.** Rejected. The same content still needs the same documentation.

Decision 10 needs one line from the owner, and nothing waits on it.
