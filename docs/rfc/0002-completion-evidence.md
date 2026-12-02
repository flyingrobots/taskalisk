---
title: Completion evidence
summary: Propose how Taskalisk could derive task completion from machine checks and human review.
type: decision
visibility: public
status: draft
created: 2026-12-02T00:01:09-08:00
related: ['flyingrobots/taskalisk#33', 0001-native-milestones.md]
---

# RFC 0002. Completion evidence

## Summary

Taskalisk should be able to say why a task is complete and reevaluate that claim when the evidence changes. A task is eligible for accepted completion when every required Acceptance and Definition of Done item has current evidence. This proposal is a separate track from native milestones.

## Design proposal

Keep Acceptance and Definition of Done as checklists. Each required item has a stable identity and an explicit evidence mode. Taskalisk updates the displayed status of machine-checkable items from the latest verified result. A required human item remains open until an authorized person acknowledges it. A mixed checklist needs both kinds of evidence.

A maintainer can also cancel a task. Keep cancellation distinct from completion. A canceled task settles a milestone requirement only when scope removal has been explicitly accepted. A deleted issue or an unreadable dependency leaves missing evidence. An open task can become eligible for closure, and a closed task can lose eligibility. The decision about whether a GitHub issue reopens automatically is separate from the planner’s view of whether its evidence still supports completion.

## Technical design

Associate each machine result with the repository, task, requirement ID, check identity and checked input revision or artifact digest. Record the result, observation time and a verifiable source. A trusted workflow or registered checker supplies machine evidence. Issue prose and comments are data, so a checklist item cannot supply arbitrary executable commands. An authorized attestation records the reviewer and the requirement revision it covers.

Use distinct outcomes for verified, failed and unavailable evidence. A failed check clears the machine-derived checkmark. An unavailable result warns that the completion claim cannot currently be verified and follows a documented freshness policy. Editing a requirement invalidates evidence for its earlier revision. Checkboxes are projections or attestations according to their evidence mode. The issue state is a published result of the agreed policy rather than sufficient evidence by itself.

### Claim scope and validity

Report tracker state, evidence state and acceptance under the active policy separately. Give each claim an explicit subject. An artifact attestation covers the artifact digest the reviewer examined. A continuing environment check covers the named target and a defined observation window. Changing the associated criterion, subject, or applicable policy can make the claim stale. Unrelated changes outside the recorded scope leave it intact.

An outage makes a new observation unavailable. A previous result retains its original subject and time. Apply the policy’s freshness rule before using it for a current claim, and keep an unavailable observation distinct from a verified failure. Publication views can link to source evidence. Their displayed state and change logs carry no independent authority.

Begin with read-only evaluation and report discrepancies between eligible completion and GitHub state. Add authorized rendering and closure only after the authority and recovery rules are exercised. Where Taskalisk updates an existing managed checklist, keep its machine-owned updates separate from human assertions and append an edit record. A dedicated completion result may carry that projection while the issue body remains human-editable.

## Verification and rollout

Exercise tasks with machine-only, human-only and mixed requirements. Change a reviewed artifact without changing its requirement text, then compare that case with an unrelated README edit. Test successful, failing, stale and unavailable results. Cover a changed requirement, a reopened task, acknowledged cancellation and missing evidence. Compare each observed task state with the expected planner result and show why the evaluator reached it.

Use the lifecycle audit as prior work for reporting the consequences of a finding. The proof system has to establish what was verified before assigning a completion consequence. [Lifecycle audit issue #33](https://github.com/flyingrobots/taskalisk/issues/33)

## Open decisions

Specify the initial proof format, supported checks, authorized attesters and validity rules. Decide where machine checkmarks are written without racing with human body edits. Define what permits automatic closure or reopening, including how to handle outages, temporary failures and downstream work that already started. Start with a read-only prototype so those decisions can use observed evidence.
