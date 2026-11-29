# Taskalisk council, round 3 — counsel B

Date: 2026-11-28. Reviewer: independently spawned assistant counsel B, using the same model as the lead assistant. This is the final bounded review of proposal SHA-256 `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`. I read the proposal, the evidence manifest, the pinned `docs/views.md` and `AGENTS.md`, and the PR 147 and school#75 snapshots. I verified the proposal digest and all fifteen manifest entries. I did not read other counsel reports or perform external actions.

## Verdict

**APPROVE the revised decision packet.** The earlier blocking ambiguities are resolved at the policy level. I found no remaining counterexample requiring another decision round. Implementation, repository integration and live merge gates remain open obligations exactly as the proposal states.

The following table covers each of the eight choices so that unchanged decisions do not disappear from the final review record.

| Decision | Verdict | Reason |
| --- | --- | --- |
| 0008 | APPROVE | The source, workflow, dependency, build and executable identities are explicit; cache provenance is distinguished from a cache key, and no reproducibility result is invented. |
| 0009 | APPROVE | Native milestones are an explicit v1 exclusion, with observed metadata prevented from becoming a second authority. |
| 0010 | APPROVE | The board remains a table, the dependency graph remains, and budget ownership correctly moves to the comment payload. |
| 0011 | APPROVE | It settles the merge procedure without inventing a current READY receipt or permission to execute a merge; the actual repository gate is now present. |
| 0012 | APPROVE | Membership, prerequisite observation and publishing are separated; unreadable necessary prerequisites cannot become silently satisfied dependencies. |
| 0013 | APPROVE | The root migration, missing Unassigned universe, failure matrix and total board classifier are now explicit and compatible. |
| agents 0001, provisional | APPROVE | Dirty-install detection, verified preservation, staged activation and lock update ordering specify an actual preservation policy. |
| skill-revise-from-feedback 0001, provisional | APPROVE | Private visibility is a standing policy, not an automatic publication timer or a claim about inspected remote settings. |

_Table 1. Final counsel B verdicts. Approval concerns the specified choices, not an attestation that their implementation has passed its acceptance criteria._

The compatibility clarifications in section 5 also receive **APPROVE**. They preserve the four original owner records, narrow unsupported claims and do not add trust or publication authority.

## Resolution of the substantive round 2 objections

### Local versus global failures

The revised matrix supplies the distinction missing from the original packet. Semantic incompleteness, invalid hierarchy, unclassifiable members, identity failures and guard refusals stop the run before writing. A malformed or oversized generated comment is a presentation problem in a known target, and the proposal explicitly permits independently valid peer comments to publish from the complete observation set while recording an unsuccessful, partially published run.

I originally preferred the stricter policy that every target preflight defect freeze all targets. The lead assistant declined that preference and supplied a coherent alternative with the missing boundaries. I accept that alternative. My stricter suggestion should remain in the record as declined counsel, not be rewritten as if I originally recommended partial publication.

A useful falsifying fixture is a valid root with milestones A and B, where B's designated comment has malformed markers. A and the ROADMAP may publish; B's comment must remain unchanged; the ROADMAP's counts must still include B's valid compiler data; and the report must say the intended publication was partial and unsuccessful. Change the defect from malformed markers to a missing required prerequisite, foreign membership or wrong comment identity, and no target may be written. The proposal gives the right answer in both cases.

This distinction is valid without inventing per-view compiler certificates: all peer content is based on the same complete compile, and the failure is in a publishing surface. The specification still needs its implementation witnesses, but those are follow-up work rather than missing authority for the ruling.

### Migration and Unassigned

The proposal removes the impossible promise of a conforming ROADMAP before school#75's direct-task shape is migrated. It also removes the undefined global Unassigned inventory instead of guessing a discovery universe. The pinned school#75 snapshot supports the reported flat shape, while the proposal honestly avoids fabricating the complete new membership assignment.

The selected-root scope of membership uniqueness is particularly useful: this is a view constraint, not a new global law against overlapping Taskalisk containers. Reusing suitable existing milestone containers before creating new ones is also a better migration policy than blindly creating another set.

### Board predicates and arithmetic

The pinned reference provides the previously missing predicate table. The proposal makes its terminal-state guard effective by placing it before open-state predicates and expressly requiring open state for activity, parking, blocking, readiness and waiting classifications. It also corrects the reference's erroneous witness that an open task closing as not planned changes the completed count.

Concrete overlapping cases now have clear outcomes: a completed task with an open pull request is Done; a not-planned task is excluded from Done; a blocked frontier member is Blocked; a task with mixed pull-request states follows compiler S2; and an unknown closed reason refuses publication instead of falling through to In review or Active. The stated partition and the profile boundary are sound.

An unknown or incomplete compiler state must remain a finding rather than being absorbed into Waiting. Section 4 already states that requirement, so this is a witness to implement, not a reason to reopen the decision.

### Identity, drift and publication guarantees

The existing reference stores renderer and profile identities separately from the composite input digest. Comparing those identities first is sufficient to detect a version transition even when inputs also change. A separate input hash may improve diagnostics, but the decision does not require it to implement the rule.

The revised no-loss statement is appropriately limited to issue bodies and human-authored comments. The generated comment is designated as disposable output, and metadata is not treated as an authorization credential. The exclusion of designated view comments from completion evidence also corrects the earlier overstatement that no comment can ever be compiler input.

The proposal now distinguishes old visible output from current correctness. A static workflow-status link and explicit failed-refresh semantics provide a status path without putting timestamps into the deterministic view digest. Nothing claims that a failed refresh proves the old output is either currently correct or stale.

### Procedure and skill preservation

The pinned `AGENTS.md` confirms three merge requirements: Baker Street READY, a clean review state and passing required checks or the prescribed no-CI alternative. The proposal does not claim the PR snapshots establish those results, and the procedure can recover old evidence or replace it with a new review of the actual candidate. It also avoids making the unrelated ignore-rule PR wait for the view design.

The installed-skill policy now covers the dangerous transition as well as the normal installation: compare with the recorded baseline, preserve modified bytes durably before destructive action, stage and validate a replacement, and update the lock only with successful activation. An unavailable upstream cannot turn the currently usable installation into an empty directory under this rule.

## Exact wording improvements

These are **SHOULD** corrections for precision during final document production. They do not change the approved choices, grant authority or require another council round.

**R3-B01 — make “same identities” unambiguous.** Section 5 currently says:

> Same identities and different output require refusal, but do not prove whether a human edit, another workflow, corruption or nondeterminism caused the difference.

Replace it with:

> If the view kind, renderer identity, profile identity and canonical input identity are unchanged but the generated text differs from the known prior generated text, refuse publication; this observation alone does not establish whether the cause was a human edit, another workflow, corruption or nondeterminism.

This avoids accidentally interpreting “same identities” as renderer/profile only, which would reject ordinary input-driven updates.

**R3-B02 — scope the version-transition gate to an attempted write.** Section 5 currently says:

> Any renderer or profile change, alone or together with input changes, requires the explicit reviewed upgrade run.

Replace it with:

> Writing a target with a renderer or profile identity different from its recorded identity requires the explicit reviewed upgrade run, whether or not its inputs also changed; an unsupported target that is refused under Table 3.1 is not upgraded, and its local refusal does not authorize an unreviewed version transition in another target.

This makes the transition gate read cleanly with the matrix's local refusal of an unsupported comment renderer.

**R3-B03 — state the consistency boundary of partial publication.** Add after the paragraph explaining that a failed milestone comment does not remove its compiler data from the ROADMAP:

> The intended outputs of a run share one observation set; the currently visible collection of comments may span several successful runs when publication is partial. The report therefore describes per-target publication state and never claims that every visible comment represents the same observation set.

This is already implied by the proposal's permitted partial publication and per-target outcomes. Saying it explicitly prevents old “all views agree” prose from surviving into the revised reference as a stronger guarantee.

The normative failure table, proposed classifier and merge scope stand on their own even before these editorial clarifications are incorporated.

## Implementation and integration obligations

The final action list should retain the following observable work. None is evidence of a defect in the revised ruling itself.

| Follow-up | Required result |
| --- | --- |
| Revise ADR 0003 and `docs/views.md` | Replace superseded body, trust, local-topology-skip, Unassigned, count-change and partial-consistency text with the adopted contract. |
| Implement failure matrix | Demonstrate the valid-A/malformed-B case and the semantic/identity-failure variants above. |
| Implement classifier | Demonstrate every overlap and terminal-state guard, and verify the partition over the complete selected member set. |
| Implement digest and drift witnesses | Show descendant count and membership changes alter affected ROADMAP inputs; show unchanged input/version identity does not hide unexplained output drift. |
| Implement publishing boundary | Verify repository, parent issue, immutable comment ID and author, and preserve per-target unknown outcomes without blind retry. |
| Implement installation preservation | Demonstrate dirty, unavailable-source, invalid-replacement and failed-activation cases without losing the old bytes. |
| Integrate records and execute authorized work | Check external ADR numbering; perform live reviews and merge checks; obtain concrete migration authority; never substitute this packet for execution evidence. |

_Table 2. Remaining acceptance and integration work. These are future witnesses and actions, not tests performed by this counsel._

The final packet can record the decisions as settled under the stated delegation while keeping all those implementation actions open. It should disclose that it is continuing a document-based council without the original helper event log, exactly as the proposal requires.
