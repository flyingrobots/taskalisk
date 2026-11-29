# Decisions Ledger: milestone and ROADMAP views

This ledger records every decision about the milestone and ROADMAP views proposed in [ADR 0003](0003-milestone-and-roadmap-upkeep.md). Twelve issues were put to counsel. After round 1, the owner decided four of them, all CRITICAL, on 2026-11-28. Eight remain open in the [Decisions Request](decisions-request.md). The process is the `decisions-by-counsel` skill.

## 1. Ledger

This section is the whole state of the exercise in one table. Each issue has its own ADR number, which it keeps whatever its conclusion. Four rows are decided and eight are open.

| ADR | Issue | Conclusion | Remarks | Action(s) Required |
| --- | --- | --- | --- | --- |
| [0004](0004-views-live-in-a-generated-comment.md) | Where the generated views live (request decision 2, CRITICAL) | APPROVED: one designated generated comment per container, linked from the body | Decided by the owner. Reverses the body placement in ADR 0003. | Rewrite `docs/views.md` for a comment surface. Revise ADR 0003 decisions 4, 5 and 19. Both open. |
| [0005](0005-publish-with-the-workflow-token.md) | Publishing identity and trust scope (request decision 1, CRITICAL) | APPROVED: `GITHUB_TOKEN`, with no trust entry | Decided by the owner. Follows from 0004: comments are not compiler input. | Remove the trust entry from ADR 0003 decision 16. No change to the trust gate. Open. |
| [0006](0006-generated-writes-are-exempt-from-propose-then-apply.md) | Exempting generated writes from propose-then-apply (request decision 3, CRITICAL) | APPROVED: updates to the enrolled generated comment only | Decided by the owner. | Add the exemption to `AGENTS.md` once the boundary tests pass. Open. |
| [0007](0007-the-bulk-write-guard-classifies-changes.md) | The bulk-write guard (request decision 4, CRITICAL) | APPROVED: classify why each view changed, with a measured count of targets as a backstop | Decided by the owner, whose words were "Revise it". Read as approving the revised guard; the flat five is withdrawn. | Rewrite ADR 0003 decision 30. Measure the target inventory to set the backstop. Both open. |
| 0008 | Where the sync tool comes from in CI (request decision 5) | OPEN | Recommended: build the pinned revision from source. Counsel agreed, 3 of 3. | None until decided. |
| 0009 | Native GitHub milestones (request decision 6) | OPEN | Recommended: no writes and no mismatch diagnostics until a mapping exists. | None until decided. |
| 0010 | The board form in v1 (request decision 7) | OPEN | Recommended: a table for the board; the Mermaid graph stays. Counsel agreed, 3 of 3. | None until decided. |
| 0011 | The merge path for PR 147 and PR 148 (request decision 8) | OPEN | Recommended: record the triage result on PR 147, then merge; revise PR 148, then review it. | None until decided. |
| 0012 | Three refusals: gate type, automatic closing, cross-repository views (request decision 11) | OPEN | Recommended: accept all three. Counsel agreed, 3 of 3. | None until decided. |
| 0013 | Three ADR design points: school#75, fail-closed scope, column precedence (request decision 12) | OPEN | Recommended: confirm the ADR's positions. Added after round 1, so counsel has not seen it. | None until decided. |
| agents 0001 (provisional) | Whether the agent hub tracks installed skills (request decision 9; `flyingrobots/agents#2`) | OPEN | Belongs to another repository, which has no ADR series yet. | None until decided. |
| skill-revise-from-feedback 0001 (provisional) | Visibility of `skill-revise-from-feedback` (request decision 10) | OPEN | Belongs to another repository. | None until decided. |

_Table 1.1. The ledger after round 1. The four CRITICAL issues are decided, and each one leaves work open in ADR 0003 or its reference page._

No decision in this table is complete until its actions are done. ADR 0003 and `docs/views.md` still describe body publishing, and they carry a notice saying so.

## 2. Decisions made

This section is the record of each decision: when it was made, who made it, and why. All four were made by the owner on 2026-11-28, in reply to the author's recommendations after round 1.

### 2.1 ADR 0004: views live in a generated comment

The owner's words were "I accept your recommendation. Approved." The recommendation was one designated generated comment per container, linked from the issue body. The reason is that the body write protocol in ADR 0003 could overwrite a concurrent human edit and still report success, which counsel A traced and the author confirmed. A comment is never written over human text. The owner had earlier said they liked the views in the body, and chose the comment with that trade-off stated.

### 2.2 ADR 0005: publish with the workflow token

The owner's word was "Agreed." The publisher uses the workflow's `GITHUB_TOKEN`, and no identity is added to the trust allowlist. Comments are not compiler input, so the publisher never becomes an editor of an issue body. The dedicated GitHub App that the author first recommended is withdrawn.

### 2.3 ADR 0006: generated writes are exempt from propose-then-apply

The owner's word was "OK." The configured publisher may update the designated generated comment of an enrolled container in the home repository, using validated view inputs and an approved renderer. Nothing else is exempt.

### 2.4 ADR 0007: the bulk-write guard classifies changes

The owner's words were "Revise it." The author read this as approval of the revised guard. A change caused by new inputs is written. A change caused only by a renderer or profile version needs an explicit run. A text change with neither cause is always refused. A count of targets is the backstop, and it is measured, not chosen. If the owner meant something else, this entry is reopened.

These four decisions settle where views are published, by whom, and under what limits. They supersede ADR 0003's decisions 4, 5, 16, 19, 20 and 30.

## 3. Open and deferred

This section lists what remains. Eight issues are open, and none is deferred, so no deferral issue has been filed.

The open issues are ADRs 0008 to 0013 and the two provisional ADRs for other repositories. Their sections are in the [Decisions Request](decisions-request.md). None of them is CRITICAL. Under the skill's rules, the author may decide them after counsel responds, and the owner may overrule any of them.

The next round begins when the owner brings counsel's responses to the reduced request.

## Appendix A: round 1

This appendix captures the advice from round 1 and the verdict on each piece. Three advisors, labelled A, B and C by arrival order, responded on 2026-11-28 to the first Decisions Request. A verdict here is on the advice, not on the issue: APPROVE means the advice was taken, REJECT means it was not, and DEFER means it waits. The item-by-item record is the receipt in Reader's inbox, `3408c379-1985-48b8-b781-ef8fdedbe6ce`.

| Issue | Advisor | Advice | Verdict | Rationale |
| --- | --- | --- | --- | --- |
| 0004 | A | Publish to one designated comment per container, linked from the body | APPROVE | Removes the lost-edit risk. Adopted as the recommendation, and chosen by the owner. |
| 0004 | A | The body protocol's recovery claim is false | APPROVE | VERIFIED: the protocol compares its read-back with its own earlier read, so an edit between them is lost unseen. |
| 0004 | B | Keep the body, and post a comment when a conflict is detected | REJECT | The body was not chosen. The conflict comment would have applied only there. |
| 0004 | C | Keep the body; the risk is tiny and recoverable | REJECT | Its reason relied on conflict detection that the protocol does not perform. |
| 0005 | A | Use `GITHUB_TOKEN` with no trust grant | APPROVE | Follows from 0004. Chosen by the owner. |
| 0005 | B | Admit `github-actions[bot]` only for region-confined edits | REJECT | Sound, and its premises were VERIFIED, but it applies only to body publishing. |
| 0005 | C | Use a dedicated GitHub App, with an actor guard | REJECT | No identity needs trust under comment publishing. |
| 0005 | A, B, C | The App needs no server, is not exclusive to one job, and may retrigger workflows | APPROVE | The request was corrected. The first point is CITED; the other two are UNVERIFIED. |
| 0006 | A | Reword the exemption to name its target, renderer and inputs | APPROVE | Adopted, and chosen by the owner. |
| 0006 | B, C | Exempt region writes | APPROVE | The same substance, now applied to the comment. |
| 0007 | A | Count targets, restrict to enrolled containers, never publish part of a change | APPROVE | Adopted. |
| 0007 | B | Classify why a view changed; keep a count as a backstop | APPROVE | Adopted as the guard's shape. |
| 0007 | C | Keep five regions, with an override flag | REJECT | CONTRADICTED: two milestones and the ROADMAP is seven regions. |
| 0008 | A, B, C | Build the pinned revision from source, with locked dependencies | APPROVE | Matches the recommendation. The issue itself is still open. |
| 0009 | A | Defer mismatch diagnostics as well as writes | APPROVE | A mismatch needs a mapping. The request was corrected. |
| 0009 | B, C | Report mismatches only | REJECT | Repeats the first request's own contradiction. |
| 0010 | A, B, C | A table for the board in v1 | APPROVE | Matches the recommendation. A adds that the graph stays, which the request now says. |
| 0011 | A, B | Revise PR 148 before its focused review | APPROVE | A review now would examine a contract that has since changed. |
| 0011 | C | Run the focused review now | REJECT | The same reason. |
| 0011 | A | Locate the triage result for PR 147 before merging | APPROVE | The result exists only in a session report. |
| 0012 | A, B, C | Accept the three refusals | APPROVE | Matches the recommendation. A's narrower cross-repository scope was adopted. |
| 0013 | B | Three owner-level points were missing from the request | APPROVE | Added as request decision 12. |
| agents 0001 | A | Preserve local changes before reinstalling a skill | APPROVE | Added to the recommendation. |
| agents 0001 | B | Say whether `footprint` has a repository | APPROVE | VERIFIED: it does. |
| skill-revise-from-feedback 0001 | A | Publish on readiness, not on a second user | APPROVE | Adopted. |
| skill-revise-from-feedback 0001 | B, C | Keep the "second user" trigger | REJECT | A second user says nothing about readiness. |
| All | C | Approve all eleven decisions as written | REJECT | Four of the eleven rested on errors in the first request. |

_Table A.1. Round 1 advice and its verdicts. Eighteen of the twenty-seven entries were taken, and every rejection has a checked reason._

Two bias notes belong to this round. On ADR 0004, two advisors recommended the body and one the comment; the comment was recommended on the evidence, and the owner chose it knowing it went against their own earlier preference. On the whole request, advisor C's verdict to approve everything was not followed.

Round 1 also corrected eight statements in the first request, all the author's own. The most serious was the claim that a lost edit would be detected and recorded.
