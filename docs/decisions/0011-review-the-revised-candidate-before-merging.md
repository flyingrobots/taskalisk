# 0011. Use applicable review evidence before merging

Status: DECIDED — APPROVE A as procedure: recover PR 147 evidence; revise PR 148 before focused review. Recorded on 2026-11-28 by the lead assistant under delegated design authority. Repository integration and implementation remain open. This uses the ADR number already reserved in the supplied ledger. Ratified by the owner on 2026-11-28: asked "Do you ratify the eight rulings as yours, including the amendment to 0007?", the owner answered "yes".

## Ruling and rationale

Review must describe the candidate that would merge. PR 147 is independent of the view redesign; PR 148 should receive its focused review after its contradictory proposed text is revised. The exact policy and its failure boundaries are in the [adopted rulings](decision-rulings.md). Request decision 8 is settled by option A with the clarifications in that record.

Procedure adopted, not a READY verdict, merge permission or completed merge. Preserve the repository's actual three-part gate.

The strongest alternatives were retained through review and rejected for these reasons: A final review of PR 148's superseded body publisher would not cover the revised design. A narrower merge standard would bypass the repository gate. Copying an unrecovered READY label would invent evidence. Closing and replacing PR 148 would discard useful review history.

## Authority and reviewed evidence

James requested that the supplied ledger be filled and the decisions made. The supplied ledger, section 3, delegates its eight noncritical choices to the author after counsel, subject to owner override. These rulings are by the lead assistant exercising that delegation; they are not invented quotations or personal approvals by James. Original evidence is packet `P514d27359e40`, with file SHA-256 values preserved in the [evidence manifest](council/evidence-manifest.json). The revised proposal reviewed by all three independent same-model counsel agents has SHA-256 `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`.

Round 2 raised concrete scope and evidence defects. Round 3 approved the narrowed choices; final wording incorporates only the reviewed clarifications about identity, version-transition precedence, missing guard evidence and visible comments spanning runs. The [ledger](decisions-ledger.md) records each disposition. No approval here is a runtime test result, external mutation or newly observed personal approval by James.

## Required actions and reconsideration

The implementation/integration actions are A-10, A-11 in the ledger. Each has an owner, observable acceptance criteria and an OPEN status until evidence is recorded. These actions implement a settled design. Since this record was written, A-10 has been done: PR 147 received a fresh triage and was merged as `549af1a`.

Reconsideration condition: A candidate commit changes or previously applicable review evidence is invalidated; refresh only the affected review scope and current merge gates.

## Original argument submitted to counsel

The following argument is retained from revision 3 of the original request. Its historical claims and recommendations describe the submitted state; the ruling above and the pinned supplement govern current conclusions. It preserves the options, benefits, costs and trade-offs without implying that every reported source fact was independently rechecked.

This decision sets how the two open pull requests reach `main`. Revision 2 changes the order for PR 148 and corrects a contradiction in revision 1 about PR 147.

### Background

Revision 1 said in one place that PR 147's gate was satisfied, and in another that neither pull request had a `READY` decision. Advisor A caught the contradiction. The fact is this: a triage review of PR 147 at commit `9c075d3` reached `READY`, but that result exists only in the working session's report. It is not recorded on the pull request. PR 147's checks pass, it has one approval, and it has no review threads.

PR 148's Baker Street decision is `INVESTIGATION_REQUIRED`, because the focused review has not been run. Its ADR and reference page still describe body publishing, which ADRs 0004 to 0007 have superseded; both carry a notice saying so. Advisors A and B both said the focused review should follow the owner's decisions, not precede them. Advisor C said to run it now.

### Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Record the triage result on PR 147, then merge it. For PR 148: decide, revise, then review | The gate's record is visible. The focused review examines the design the owner chose. | PR 148 waits for its revision. | One review of the right design. |
| B. Run the focused review on PR 148 now | No waiting. | It reviews a design that is about to change, so it would run twice. | Speed now, against a wasted review. |
| C. Merge PR 148 on a narrower standard | Fast. | `AGENTS.md` provides no waiver; this steps outside the gate. | Speed, by setting the rule aside. |

_Table 10.1. Three merge paths. Option A is the only one that reviews PR 148 once, in its final form._

### Recommendation

If this were my project, I would choose option A. Revision 1 recommended running the focused review at once. Advisors A and B are right that it would review a contract about to change.

### Alternatives considered

- **Merge PR 147 with no recorded result.** Rejected. The gate requires the decision to be recorded in the merge report, and a result nobody can find is not a record.
- **Close PR 148 and open a new one after the decisions.** Rejected. It discards the review history.

Decision 8 needs one thing from the owner: authorization to merge PR 147 once the triage result is posted. The owner's answers to decisions 1 to 4 are already in the ledger, so the revision of PR 148 can begin.
