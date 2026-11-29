# Round 3 counsel C: final review of the narrowed rulings

**Verdict: APPROVE the eight proposed rulings.** I found no remaining counterexample that blocks recording these design decisions under the stated delegation. Implementation, repository integration, migration, testing, and merge execution remain open where the proposal says they do.

This is independent counsel from the same spawned assistant that supplied round 2 counsel C, dated 2026-11-28. I reviewed [the exact round 3 proposal](../round-3-proposal.md), [the evidence manifest](../evidence-manifest.json), [the pinned views reference](../evidence/views-at-9522dbd.md), and [the pinned repository instructions](../evidence/agents-at-cc89d9b.md), against the original nine-file packet already reviewed. I did not read any other reviewer's round 2 or round 3 response. I performed no repository mutation or external action.

I verified the proposal SHA-256 as `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`. The views reference and repository instructions matched the byte sizes and SHA-256 digests in the supplied manifest. This verifies the reviewed bytes against the supplied manifest; it is not an independent collection of the remote repository state.

## 1. Disposition by decision

The table records approval of the stated policy, not approval of an unobserved implementation.

| Decision | Verdict | Assessment of the final proposal |
| --- | --- | --- |
| Taskalisk 0008 | APPROVE | Source/build identity, trusted provenance, pinned workflow dependencies and executable digest now make the controlled-cache requirement concrete without claiming reproducible builds. Actual measurements and implementation witnesses remain follow-up work. |
| Taskalisk 0009 | APPROVE | The v1 exclusion is a settled product boundary, not a disguised promise to implement a mapping later. Observed native metadata cannot change Taskalisk semantics. |
| Taskalisk 0010 | APPROVE | The board remains a table and the dependency graph remains. Column ordering and size budgets are explicit, while platform-limit verification remains honestly outstanding. |
| Taskalisk 0011 | APPROVE | The adopted procedure requires actual applicable review evidence and all supplied repository gates. It neither grants merge permission nor fabricates a READY receipt. |
| Taskalisk 0012 | APPROVE | The three refusals are separately recordable; local membership/publication does not erase external prerequisites. No new format or compiler behavior is introduced. |
| Taskalisk 0013 | APPROVE | The migration scope, failure matrix and complete board classifier resolve the original contradictions. The selected-root boundary makes omission of a global Unassigned inventory coherent. |
| agents 0001, provisional | APPROVE | Dirty installations cannot be overwritten or lose their only tracked copy without verified durable preservation. Staging, validation, activation and lock-record updates have the right failure ordering. |
| skill-revise-from-feedback 0001, provisional | APPROVE | Private visibility is a standing policy. Readiness does not authorize publication, and the proposal does not falsely claim to have inspected or changed the remote setting. |

*Table 1. Final counsel C recommendations. None requires an additional counsel round on unchanged evidence.*

The provisional external ADR numbers still require namespace checks before integration. That is an integration action, not an obstacle to recording the policies in this decision packet.

## 2. Previous objections now resolved

**Decision versus execution authority:** section 1 states precisely what is delegated, and section 2 does not treat that delegation as permission to merge, publish, or edit human content. The supplied `AGENTS.md` confirms the need for Baker Street READY, no unresolved threads or open review requests, and passing required checks or the stated no-CI alternative. The proposal preserves all three requirements. A point-in-time PR head observation remains a snapshot, not a current gate.

**Provenance:** ADR 0002's Proposed status remains intact, as does ADR 0001's separately proposed completion-evidence rule. The new decisions will be attributed to the lead assistant exercising the stated delegation, with no invented owner quotations. A recovered or fresh PR 147 review can satisfy its evidence obligation; a remembered label cannot.

**Standing policies versus deferred decisions:** excluding native-milestone integration and kanban from the present v1 contract is an actual decision. The proposal explicitly does not promise scheduled implementation or pretend a tracking issue exists. If a concrete request later opens a new decision, that exercise carries its own tracking obligations. Retaining private visibility works the same way. This resolves my earlier concern about recording DEFER while omitting durable tracking.

**Preservation of skill edits:** section 2 no longer treats an upstream commit or lock digest as proof that installed content is safe to discard. Its baseline comparison, durable preservation requirement, staged validation and successful-activation rule handle the actual loss scenario from my round 2 report. The precise digest boundary and transform identity also avoid treating unlike installations as equivalent.

**Mixed version and input changes:** section 5 checks renderer/profile identities before interpreting the input digest. A simultaneous data change cannot smuggle a renderer upgrade into the ordinary regeneration path. Additional component hashes are not required merely to recognize this case because the supplied reference already retains the relevant version metadata separately.

These are resolved policy questions. Their implementation witnesses must still be produced before enabling the affected behavior.

## 3. Assessment of ADR 0013's revised boundaries

**Local presentation failures:** I approve the distinction in Table 3.1. A malformed generated section or over-budget target does not invalidate a peer's semantic inputs when both are derived from the same complete compile. Refusing the whole affected comment while publishing independently valid peer comments is therefore consistent with the selected policy. The unsuccessful overall run and explicit per-target outcomes preserve the operational failure instead of concealing it.

The matrix correctly prevents this local exception from swallowing authorization or semantic failures. A wrong immutable comment ID or author stops the whole run. So do invalid hierarchy, inaccessible required prerequisites, unknown member state, a bulk-guard refusal and an unauthorized version transition. A renderer cannot “fix” those conditions by dropping a target or member. The proposal also explicitly requires a global refusal if the implementation cannot preserve the claimed semantic/presentation separation.

**Omitting Unassigned:** the proposed root has a declared membership traversal, not a declared inventory of every task in the repository. A global Unassigned row would require a larger, complete discovery universe that this view contract does not define. Omitting it is therefore coherent and avoids pretending that a partial search proves absence of membership. The current direct-task shape of school#75 consequently produces no generated ROADMAP until the approved migration yields a valid root.

**Board predicates:** closed-state handling now precedes open-state handling explicitly. Unknown terminal reasons cannot leak into In review or another open column merely because a linked PR remains. The compiler owns admission, PR interpretation and profile semantics; the renderer owns only the stated first-match projection. The arithmetic correction is right: closing an open task as not planned increases not-planned and reduces open, without increasing done.

**Publication outcomes:** the proposal no longer mistakes successful preflight for a multi-target transaction. This is essential when one remote write succeeds and the next times out. The retained outcome records and re-observation rule are sufficient policy commitments; the exact writer reconciliation algorithm remains implementation work.

No additional global validity certificate is needed to adopt this boundary. The implementation must demonstrate the boundary it claims before publication is enabled.

## 4. One editorial correction

There is one sentence whose shorthand can be misread even though the surrounding paragraph states the intended rule correctly. This is a clarification, not an unresolved design choice or a requirement for another round.

In section 5, replace:

> Same identities and different output require refusal, but do not prove whether a human edit, another workflow, corruption or nondeterminism caused the difference.

With:

> With renderer, profile, view kind and canonical input identities all unchanged, different generated bytes require refusal. This does not by itself identify whether the divergence came from a human edit, another workflow, corruption or nondeterminism.

The original shorthand follows a discussion of renderer/profile identities and could be read as forbidding ordinary data-driven regeneration whenever those two version identities stay the same. The replacement names the full unchanged basis and preserves the already reviewed policy.

## 5. Completion boundary

The decision packet can be recorded as complete once its own records, dispositions, source preservation and document checks are complete. It must continue to say that repository integration, live implementation witnesses, migration, enforcement of the automatic-write exemption and any merge remain separate work.

The original council helper event log was not supplied. Directly validating this document continuation and disclosing that limit is preferable to fabricating helper history or reporting a `check --complete` command that did not run. The final action ledger should identify which items concern document completion and which concern eventual implementation or external execution.

**No blocking counterexample remains within this reviewed packet.** Approval rests on the exact bounded policies reviewed here, with the optional wording clarification above; it does not certify unobserved code or authorize unrequested external effects.
