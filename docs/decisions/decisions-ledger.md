# Decisions Ledger: milestone and ROADMAP views

**Updated 2026-11-28: all eight previously open design choices are decided.** The four owner rulings from round 1 are preserved. This continuation records eight rulings by the lead assistant under the supplied delegation, with a complete argument, independent counsel, the exact reviewed evidence and owned follow-up work. Implementation and repository integration remain open; no merge, migration, issue write, installed-skill change or visibility change occurred while the packet was written.

The original packet is `P514d27359e40`. Its nine extracted files match their supplied SHA-256 values. The full adopted contract is [decision-rulings.md](decision-rulings.md); the [current request](decisions-request.md) has no unanswered design choice. [The original ledger](https://github.com/flyingrobots/taskalisk/blob/9522dbd25acfd581503bd97a9cc03112276c070e/docs/decisions/decisions-ledger.md) and [original request](https://github.com/flyingrobots/taskalisk/blob/9522dbd25acfd581503bd97a9cc03112276c070e/docs/decisions/decisions-request.md) remain unchanged for reconstruction.

> [!NOTE]
> **Since the import.** This ledger was written by an outside assistant and imported on 2026-11-28. Four things have happened since, and where the text below disagrees with them, this note is current. The owner ratified the eight rulings. Action A-01 is done: ADR 0003 is at revision 3 and `docs/views.md` is rewritten. Action A-10 is done: PR 147 received a fresh triage and was merged as `549af1a`. ADRs 0005 and 0007 gained a clarification and an amendment, and ADR 0004 one corrected sentence, so the owner ADRs are no longer byte for byte what the packet preserved; their decisions are unchanged except as the amendment states. The rewrite of `docs/views.md` also found three points that no decision settles, listed under its open items: what clears a drifted comment, which result an edited comment gets, and where drift evidence is held. They are open. Where the text below says no design question remains, that is true of the eight rulings and not of the whole design.

## Contents

The ledger starts with the result, preserves the owner history, and then separates new rulings from follow-up work and review dispositions.

- [1. Ledger](#1-ledger)
- [2. Preserved owner decisions](#2-preserved-owner-decisions)
- [3. New rulings and rationale](#3-new-rulings-and-rationale)
- [4. Actions required](#4-actions-required)
- [5. Evidence, authority and completion](#5-evidence-authority-and-completion)
- [Appendix A: preserved round 1](#appendix-a-preserved-round-1)
- [Appendix B: round 2 and round 3 counsel](#appendix-b-round-2-and-round-3-counsel)

Use section 1 to see what was chosen and section 4 to see what still has to be done.

## 1. Ledger

The five core columns retain the original ledger contract. APPROVE records a choice, while OPEN in the actions section records unfinished work. None of the eight new rulings grants an unrequested external effect.

| ADR | Issue | Conclusion | Remarks | Action(s) Required |
| --- | --- | --- | --- | --- |
| [0004](0004-views-live-in-a-generated-comment.md) | Where generated views live; request decision 2 | APPROVED by owner: one designated generated comment per enrolled container | Owner ruling preserved; issue bodies remain outside the publisher. | A-01; A-04; open except A-01, done. |
| [0005](0005-publish-with-the-workflow-token.md) | Publishing identity and trust; request decision 1 | APPROVED by owner: GITHUB_TOKEN, no publisher trust entry | Owner ruling preserved; generated view comments are excluded from planning/completion evidence. | A-01; A-04; A-07; open except A-01, done. |
| [0006](0006-generated-writes-are-exempt-from-propose-then-apply.md) | Regeneration exemption; request decision 3 | APPROVED by owner: enrolled generated-comment updates only | The exemption is still inactive until boundary tests pass; enrollment and human-content edits remain outside it. | A-01; A-04; open except A-01, done. |
| [0007](0007-the-bulk-write-guard-classifies-changes.md) | Bulk guard; request decision 4 | APPROVED by owner: classify changes, with measured target count as backstop | Preserve the recorded owner wording. Any recognized version transition requires the explicit run; guard refusal means zero writes before mutation. | A-01; A-03; A-05; A-16; open except A-01, done. |
| [0008](0008-build-the-approved-source-revision.md) | Build the approved source revision in CI; request decision 5 | APPROVE A: build the approved immutable Rust revision with locked dependencies and a controlled cache | Record the actual build identity and executable digest; a cache key is not provenance and a source pin is not binary reproducibility. | A-02; all OPEN. |
| [0009](0009-native-milestones-are-observational.md) | Treat native milestones as observational metadata in v1; request decision 6 | APPROVE A: no native-milestone writes or mismatch diagnostics in v1 | This adopts a present v1 scope. It does not create a separately deferred mapping project or promise future work. | A-07; all OPEN. |
| [0010](0010-a-table-board-with-a-dependency-graph.md) | Use a table board and retain the dependency graph; request decision 7 | APPROVE A: Markdown board table; retain the status-colored Mermaid dependency graph | Budget the generated comment, preserve deterministic ordering and escaping, and validate the retained graph separately. | A-06; all OPEN. |
| [0011](0011-review-the-revised-candidate-before-merging.md) | Use applicable review evidence before merging; request decision 8 | APPROVE A as procedure: recover PR 147 evidence; revise PR 148 before focused review | Procedure adopted, not a READY verdict, merge permission or completed merge. Preserve the repository's actual three-part gate. | A-10; A-11; open except A-10, done. |
| [0012](0012-keep-gates-acceptance-and-view-scope-narrow.md) | Keep gates, acceptance and view scope narrow; request decision 11 | APPROVE A: existing task types, human container acceptance, home-repository view membership and writes | 0012a: no new gate type. 0012b: no automatic container closure. 0012c: local view membership/publication; preserve external prerequisite edges. | A-07; A-08; all OPEN. |
| [0013](0013-define-the-root-failure-scope-and-board-partition.md) | Define the root, failure scope and board partition; request decision 12 | APPROVE clarified A: migrate the root, fail globally on semantic/authority errors, isolate presentation failures, classify every member once | 0013a: strict migration and no pre-migration Unassigned promise. 0013b: explicit failure matrix. 0013c: complete first-match predicates and count arithmetic. | A-05; A-06; A-09; A-12; all OPEN. |
| [agents 0001 (provisional)](council/related/agents-0001-installed-skill-tracking.md) | Track canonical skill sources and exact installation records; request decision 9 | APPROVE C: install records for repository-backed skills; tracked canonical source for local-only skills | A lock is not a backup. Refuse dirty destructive changes until durable preservation is verified; stage replacement before activation. | A-13; A-14; all OPEN. |
| [skill-revise-from-feedback 0001 (provisional)](council/related/skill-revise-from-feedback-0001-private-until-deliberate-publication.md) | Retain private visibility until deliberate publication; request decision 10 | APPROVE A: retain the private policy; share only after preparation and an explicit owner choice | No automatic trigger, scheduled visibility change, verified remote setting, or public-readiness attestation is implied. | A-15; all OPEN. |

_Table 1.1. Four preserved owner rulings and eight new design rulings. Open follow-up actions do not erase the choices or prove that they have been implemented._

There are zero OPEN design questions and zero separately DEFERRED commitments in this continuation. Native integration and kanban are excluded from the chosen v1 scope; the skill remains private by policy. A future concrete request can initiate a successor decision, but no feature has secretly been scheduled.

## 2. Preserved owner decisions

The following record is reproduced from the supplied ledger. It reports the owner approvals received by that earlier author on 2026-11-28; this continuation does not claim to have recovered the original conversation or raw round 1 counsel. The accepted ADR files and the original ledger were byte-for-byte preserved in the packet.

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

## 3. New rulings and rationale

**Ratified.** On 2026-11-28 the owner was asked "Do you ratify the eight rulings as yours, including the amendment to 0007?" and answered "yes". The eight rulings below are therefore the owner's, and each ADR's status says so. The text of this section is kept as the outside assistant wrote it, including its account of the delegation it relied on. That delegation came from an earlier version of the process and is no longer what the rulings rest on.

James requested that the supplied ledger be filled and the decisions made. The supplied ledger, section 3, delegates its eight noncritical choices to the author after counsel, subject to owner override. These rulings are by the lead assistant exercising that delegation; they are not invented quotations or personal approvals by James. The rulings below were recorded after round 3, which reviewed a precise revision rather than repeating the original questions.

### 3.1 0008: Build the approved source revision in CI

**APPROVE A: build the approved immutable Rust revision with locked dependencies and a controlled cache.** This follows ADR 0001's source-build policy and Python freeze. A release pipeline is not a prerequisite to this feature. The approved source identity must actually identify the executable used by the publisher.

Record the actual build identity and executable digest; a cache key is not provenance and a source pin is not binary reproducibility. Waiting for release binaries adds a dependency that does not currently supply the feature. Extending Python violates the accepted freeze. A moving branch or tag does not identify an immutable execution revision. Committing a binary to each consumer creates an artifact-distribution obligation without the corresponding provenance process.

The full record is [0008-build-the-approved-source-revision.md](0008-build-the-approved-source-revision.md). Required actions are A-02. Reconsider when a verified release distribution path exists or measured build cost materially impedes adoption.

### 3.2 0009: Treat native milestones as observational metadata in v1

**APPROVE A: no native-milestone writes or mismatch diagnostics in v1.** Without a defined correspondence, a mismatch assertion has no defensible expected value. Observed native metadata may be shown, but cannot alter membership, planning, readiness or progress totals.

This adopts a present v1 scope. It does not create a separately deferred mapping project or promise future work. Mapping before v1 is a separate design cost without a demonstrated consumer need. Mirroring adds a second mutable store and an authority question. Titles and unrelated numeric identifiers are not a correspondence contract.

The full record is [0009-native-milestones-are-observational.md](0009-native-milestones-are-observational.md). Required actions are A-07. A concrete consumer requests reconciliation of identified containers and native milestones; open a new proposal defining stable identities, cardinality, lifecycle and authority.

### 3.3 0010: Use a table board and retain the dependency graph

**APPROVE A: Markdown board table; retain the status-colored Mermaid dependency graph.** The table presents the status partition with a small implementation surface; the graph still explains dependencies. Both consume the same compiler basis and profile.

Budget the generated comment, preserve deterministic ordering and escaping, and validate the retained graph separately. A kanban-only board depends on destination rendering that was not verified in this exercise. Shipping both board forms duplicates output and validation work before a need is established. An image is not the specified deterministic text-rendering path.

The full record is [0010-a-table-board-with-a-dependency-graph.md](0010-a-table-board-with-a-dependency-graph.md). Required actions are A-06. A concrete request for kanban is accompanied by a representative live render, readable large-board behavior and a versioned view proposal.

### 3.4 0011: Use applicable review evidence before merging

**APPROVE A as procedure: recover PR 147 evidence; revise PR 148 before focused review.** Review must describe the candidate that would merge. PR 147 is independent of the view redesign; PR 148 should receive its focused review after its contradictory proposed text is revised.

Procedure adopted, not a READY verdict, merge permission or completed merge. Preserve the repository's actual three-part gate. A final review of PR 148's superseded body publisher would not cover the revised design. A narrower merge standard would bypass the repository gate. Copying an unrecovered READY label would invent evidence. Closing and replacing PR 148 would discard useful review history.

The full record is [0011-review-the-revised-candidate-before-merging.md](0011-review-the-revised-candidate-before-merging.md). Required actions are A-10, A-11. A candidate commit changes or previously applicable review evidence is invalidated; refresh only the affected review scope and current merge gates.

### 3.5 0012: Keep gates, acceptance and view scope narrow

**APPROVE A: existing task types, human container acceptance, home-repository view membership and writes.** The three independent refusals keep v1 within the existing type and authority contracts. The local publishing scope does not remove the compiler's existing external-prerequisite observation capability.

0012a: no new gate type. 0012b: no automatic container closure. 0012c: local view membership/publication; preserve external prerequisite edges. A new gate member in a closed type set needs a format decision. Automatic closure would equate task completion with acceptance of the milestone outcome. Cross-repository membership or publication needs a separate observation/identity/authority design. The latter two are not inherently format changes.

The full record is [0012-keep-gates-acceptance-and-view-scope-narrow.md](0012-keep-gates-acceptance-and-view-scope-narrow.md). Required actions are A-07, A-08. Open a separate proposal for the specific capability needed; do not reopen all three policies as an inseparable bundle.

### 3.6 0013: Define the root, failure scope and board partition

**APPROVE clarified A: migrate the root, fail globally on semantic/authority errors, isolate presentation failures, classify every member once.** The strict hierarchy and complete compiler basis support reliable totals. A malformed comment does not invalidate valid peer data. The supplied predicate table needs explicit terminal-state guards and a complete member domain.

0013a: strict migration and no pre-migration Unassigned promise. 0013b: explicit failure matrix. 0013c: complete first-match predicates and count arithmetic. Treating the flat School root as valid would introduce a second undocumented root shape. Per-view semantic validity was not specified, so incomplete compilation still stops the whole run. Freezing all peers for a bad comment sacrifices availability without changing their valid inputs. Duplicate board columns break the partition. A global Unassigned row has no complete discovery universe in this v1 contract.

The full record is [0013-define-the-root-failure-scope-and-board-partition.md](0013-define-the-root-failure-scope-and-board-partition.md). Required actions are A-05, A-06, A-09, A-12. Measured refresh disruption and a concrete per-view validity design can motivate a successor failure-scope proposal; a defined complete task discovery scope can support a separate Unassigned report.

### 3.7 agents 0001 (provisional): Track canonical skill sources and exact installation records

**APPROVE C: install records for repository-backed skills; tracked canonical source for local-only skills.** Source and installation are different responsibilities. The hybrid rule retains authoritative local-only content without duplicating every repository-backed installation's history.

A lock is not a backup. Refuse dirty destructive changes until durable preservation is verified; stage replacement before activation. Tracking every installed body improves offline availability but duplicates source history and upgrade diffs. Record-only tracking for all skills loses local-only source. Tracking nothing loses identity and recoverability. A single archive is less reviewable. A deliberate mirror remains possible if availability demands it.

The full record is [agents-0001-installed-skill-tracking.md](council/related/agents-0001-installed-skill-tracking.md). Required actions are A-13, A-14. A documented offline-retention requirement or new installation transform changes the actual identity/recovery requirements.

### 3.8 skill-revise-from-feedback 0001 (provisional): Retain private visibility until deliberate publication

**APPROVE A: retain the private policy; share only after preparation and an explicit owner choice.** Interest from a second user neither supplies publication consent nor establishes that the skill's assumptions are documented. Private is a complete present policy.

No automatic trigger, scheduled visibility change, verified remote setting, or public-readiness attestation is implied. Publishing now has an audience benefit but readiness and disclosure intent are not established by this packet. A second-user trigger tests the wrong property. A sanitized parallel copy could drift; a different name does not solve undocumented assumptions.

The full record is [skill-revise-from-feedback-0001-private-until-deliberate-publication.md](council/related/skill-revise-from-feedback-0001-private-until-deliberate-publication.md). Required actions are A-15. The owner requests sharing; inspect the actual content, dependencies, examples and intended audience before preparing a concrete publication action.

### 3.9 Required clarifications that survived review

The [adopted contract](decision-rulings.md) makes the consequential details explicit. These clarify implementation of the existing owner boundaries and the eight choices; they do not silently rewrite the prior owner approvals.

| Area | Recorded requirement | Why it matters |
| --- | --- | --- |
| Mixed version/input change | Every recognized renderer/profile transition on a planned write needs the explicit reviewed run, even when inputs change too. | Input movement cannot bypass the upgrade boundary. |
| Version metadata | Compare the already stored renderer/profile identities before the composite digest; an extra component hash is optional. | The actual reference resolves the earlier missing-metadata assumption. |
| Root and Unassigned | #75 publishes no generated ROADMAP until valid root → milestones → tasks membership exists; v1 has no undefined global Unassigned row. | Strict topology cannot simultaneously permit the invalid shape. |
| Global failures | Invalid/incomplete basis, topology errors, missing required prerequisites, unclassifiable members, enrollment identity failures and guard refusals cause zero writes. | Missing or invalid evidence cannot become a plausible dashboard. |
| Local presentation failure | A malformed/unsupported/oversized known comment is refused as a whole; valid peers may publish with an unsuccessful overall run. | A formatting problem does not invalidate complete peer inputs. |
| Partial publication | Intended outputs share one compile; visible comments may span runs after refusal or transport failure. | Preflight is not a multi-comment transaction. |
| Board | Closed-state guards precede open columns; every selected member appears once; not-planned never increases done. | The arithmetic describes the same member set as the display. |
| Freshness | A failed refresh leaves the previous view unchanged; diagnostics and a stable workflow-status link expose the failure. | Zero writes alone does not visibly label old output stale. |
| Comment trust | Generated view comments are excluded; separately permitted trusted completion comments retain their role. | A blanket ban on all comment evidence would contradict ADR 0001. |
| Skill preservation | Dirty bytes must be durably recoverable before replacement or loss of their only tracked copy. | A digest identifies bytes but cannot restore missing bytes. |

_Table 3.1. Clarifications with concrete failure cases. The full predicates and failure matrix are in the adopted contract._

Counsel B initially preferred freezing the whole run on every presentation defect. That preference was declined in favor of the explicit local-failure policy, and B accepted the now-defined alternative in round 3. This disagreement remains part of the record.

## 4. Actions required

These actions have named responsible roles, observable acceptance criteria and a gate identifying when their evidence is required. “Owner” assigns a role in this handoff; it is not a claim that another person has accepted an assignment. When the packet was written, all implementation and integration work was OPEN and A-17 alone was DONE. A-01 and A-10 have been done since, and their rows say so.

| ID | ADR(s) | Owner | Action and acceptance criterion | Status | Required before |
| --- | --- | --- | --- | --- | --- |
| A-01 | 0004–0007; 0008–0013 | Taskalisk implementation agent | **Revise ADR 0003 and docs/views.md, then integrate the decision records.** The reference uses designated comments throughout; old body-write/trust promises, flat five-region limit, impossible Unassigned behavior, local topology skips and incorrect not-planned arithmetic are removed. It implements the final failure matrix and cites the preserved owner rulings. | DONE: ADR 0003 revision 3 and the rewritten `docs/views.md`, on PR 148. The focused review is A-11. | Specification integration |
| A-02 | 0008 | Taskalisk workflow maintainer | **Implement and measure the pinned source-build path.** Record approved workflow/source/action revisions, lockfile, toolchain, target/features, actual executable digest and trusted cache provenance. Wrong-source artifacts are refused; triggering PR code is never executed in the publishing path. Capture one cold and one warm build measurement. | OPEN | Before publisher enablement |
| A-03 | 0007 | Taskalisk workflow maintainer | **Measure enrollment and set the target backstop.** A dated inventory identifies enrolled immutable comment targets and the configured bound. Count comments, not regions; refuse the full run before mutation when the guard fails. No claimed seven-target measurement is fabricated. | OPEN | Before publisher enablement |
| A-04 | 0004–0006 | Taskalisk writer maintainer | **Implement the enrolled-comment boundary and activate the exemption only after proof.** Negative witnesses reject wrong repository, parent, ID or author, ambiguous enrollment and missing/deleted targets without rebinding. Bodies and human-authored comments remain unchanged. Only after passing evidence is recorded does AGENTS.md gain the narrow regeneration exemption. | OPEN | Before automatic writes |
| A-05 | 0007; 0013 | Taskalisk writer maintainer | **Implement the exact failure and remote-outcome matrix.** One malformed/oversized known comment can be refused while valid peers publish with an unsuccessful overall run; bad topology, missing required observations, identity failure or a guard refusal produce zero writes. Test first-target success followed by failed/unknown transport and observe unknown outcomes before retry. | OPEN | Before publisher enablement |
| A-06 | 0010; 0013 | Taskalisk renderer maintainer | **Implement and witness the board partition and comment budgets.** Tests cover terminal guards, mixed PR observations through S2, blocked frontier, unmatched/unknown state, empty milestone and unique membership. Counts partition all members; open-to-not-planned does not increase done. Order follows .children, encoders are medium-specific, comments respect verified counting/budget rules, and representative graphs render on the target. | OPEN | Before publisher enablement |
| A-07 | 0009; 0012 | Taskalisk compiler/view maintainer | **Preserve planning and observation boundaries.** Changing native milestone metadata or generated view comments changes no membership/planning semantics and produces no native mismatch diagnostic. Generated view comments are excluded from completion evidence without banning trusted completion comments allowed by the active profile. An unreadable required external prerequisite remains an edge, produces an incomplete-basis diagnostic and stops publication. | OPEN | Before publisher enablement |
| A-08 | 0012 | Taskalisk specification maintainer | **Record each of the three v1 refusals separately.** No new closed-set gate type is added, containers never gain .blocked_by, and closing/pinning/membership edits remain human-authorized. ADR 0003 clause 26 is narrowed to view membership/publication, preserving prerequisite observation. No new profile behavior is introduced by the renderer. | OPEN | Specification integration |
| A-09 | 0013 | School maintenance agent; James accepts the edit plan | **Prepare the exact School migration plan and preview.** Inventory #75 and the reported existing milestones #424–#429. Reuse suitable containers, account for each selected task exactly once, show before/after membership, preserve prerequisites/human text and preview the complete valid hierarchy without mutation. | OPEN | Before migration execution |
| A-10 | 0011 | Agent authorized to merge Taskalisk PRs | **Recover or replace PR 147 review evidence and evaluate the actual merge candidate.** Recover the original Baker Street triage artifact for 9c075d356a2e4d3231469468a464f46001c08509 or run an applicable fresh triage. At execution, record READY, zero unresolved threads/open requests, required checks or the no-CI fallback, current commit and applicable merge authorization. Record merge completion only from an observed result. | DONE: a fresh triage gave READY at `9c075d3`, recorded on PR 147, with no threads and all checks passing. Merged as `549af1a`. | Before any PR 147 merge |
| A-11 | 0011 | Taskalisk PR 148 author and focused reviewer | **Review PR 148 after integrating the settled design.** Complete A-01; run the required focused review on the resulting candidate; resolve findings and record current repository gates before any authorized merge. Retain the PR and its review history. | OPEN | Before any PR 148 merge |
| A-12 | 0013 | School maintenance agent with concrete edit authorization | **Apply and read back the reviewed migration, then enroll.** Apply only the concrete approved membership/body/enrollment edits. Read back and compile the complete hierarchy; keep publishing disabled during invalid intermediate states. Enable only after writer gates pass. No automatic container creation or rebinding is covered by regeneration. | OPEN | Before School publication |
| A-13 | agents 0001 (provisional) | Agent-hub maintainer | **Integrate the hybrid policy and define the lock digest contract.** Verify repository ADR numbering, write the decision and source policy, and define repository/full commit/subpath/transform identity plus a deterministic tree digest covering path, bytes, modes, symlinks and exclusions. Align tracking rules only after installed content has been inventoried. agents#2 stays open until its actual criteria are observed. | OPEN | Before changing hub tracking rules |
| A-14 | agents 0001 (provisional) | Agent-hub installer maintainer | **Implement preservation and staged activation.** Dirty installs refuse replacement/untracking until recoverable bytes are durably preserved and verified. Failed fetch/validation/activation leaves the prior usable installation and lock coherent; successful activation updates the lock consistently. Demonstrate recovery of a local-only modification. | OPEN | Before replacement or untracking |
| A-15 | skill-revise-from-feedback 0001 (provisional) | Skill repository maintainer | **Integrate the standing private-visibility policy.** Check the repository ADR namespace before placement; record deliberate owner publication and documented actual assumptions as separate conditions. Do not change visibility or claim to have checked it. Future publication preparation starts only on an actual sharing request. | OPEN | External record integration |
| A-16 | 0006–0008; 0013 | Taskalisk renderer/writer maintainer | **Implement complete view identities and drift/upgrade guards.** The ROADMAP input identity covers displayed descendant membership/count/estimate changes; irrelevant issues do not churn unrelated views. Check stored renderer/profile before interpreting the composite digest. All four version/input-change cases are witnessed. Unsupported targets never downgrade. Required prior-content/provenance evidence is defined and missing guard evidence fails closed. Same full basis with changed bytes refuses without guessing the cause. | OPEN | Before publisher enablement |
| A-17 | All | Lead document author | **Preserve sources, counsel and the completed decision packet.** All nine source hashes match the supplied packet; six raw reviews and the frozen round-3 proposal are preserved; all eight decisions and every substantive review disposition are recorded; direct document validation passes. No historical helper event log or runtime evidence is invented. | DONE | Document completion |

_Table 4.1. Actions implementing or integrating the decisions. A written acceptance criterion is not a passing test._

The immediate order is to integrate the settled records and revise the reference, then review PR 148's actual candidate. PR 147 has since been merged through its own triage and merge gate. School migration and automatic publishing wait for their concrete edit plans and writer evidence. The cross-project policies have their own integration actions.

## 5. Evidence, authority and completion

Evidence is bounded to the uploaded bytes and the additional reads listed below. The exact local copies and their hashes are included so another reader can inspect the basis without relying on this conversation.

| Evidence | What was observed | What it does not prove |
| --- | --- | --- |
| Original packet P514d27359e40 | Nine files extracted using their authoritative chunk byte counts; every source SHA-256 matched. | Repository completeness or independent verification of every historical source claim. |
| PR 147 snapshot | Open, unmerged, head 9c075d356a2e4d3231469468a464f46001c08509 when read. | Applicable Baker Street receipt, current required checks or clean thread state; these remain execution gates. |
| PR 148 snapshot and reference | Open, unmerged, head 9522dbd25acfd581503bd97a9cc03112276c070e; exact proposed views reference retrieved. | A conforming implemented publisher, a focused READY review or a later unchanged head. |
| Repository AGENTS.md | Merge gate read at base cc89d9be4a6209b54edca94326ec089b4e820063. | An independent grant to execute a merge or waive its gates. |
| School #75 snapshot | Its body lists task children directly; the current topology conflicts with the proposed strict root. | A complete inventory of School or a ready exact migration assignment. |
| agents #2 snapshot | The issue is open and records the tracking choice and follow-up acceptance criteria. | A completed hub change or checked external ADR namespace. |
| Six raw counsel responses | Three independent same-model agents reviewed the original packet and then the same revised proposal; raw responses and digests are retained. | Independent model-family diversity, independent remote evidence collection, or original raw round 1 reviews. |

_Table 5.1. The observed evidence and its limits. No historical claim is promoted to a new measurement merely because it appeared in an attachment._

The [evidence manifest](council/evidence-manifest.json) pins the imported source and supplement. [Validation](council/validation-report.md) checks the continued record directly. ADR 0002 retains its supplied Proposed status, and ADR 0001's separately proposed completion-evidence edge rule remains proposed. The current request is reduced to a handoff after all eight choices were recorded.

The original council helper event log was not supplied; the helper exposes no import command for this handwritten ledger. This is a documented continuation of the existing council, not a fabricated new history. Its normal `check --complete` was not run, and no repository-level closure event is claimed. The requested decision writing is complete; repository integration, implementation witnesses and external execution remain separate open work.

## Appendix A: preserved round 1

The following is the original appendix, preserved as supplied. Its historical “open” and recommendation states describe round 1, not the current ledger. The current dispositions and actions are above.

This appendix captures the advice from round 1 and the disposition of each piece. Three advisors, labelled A, B and C by arrival order, responded on 2026-11-28 to the first Decisions Request. A disposition here is on the advice, not on the issue: ADOPT means the advice was taken, REJECT means it was not, and DEFER means it waits. The item-by-item record is the receipt in Reader's inbox, `3408c379-1985-48b8-b781-ef8fdedbe6ce`.

| Issue | Advisor | Advice | Disposition | Rationale |
| --- | --- | --- | --- | --- |
| 0004 | A | Publish to one designated comment per container, linked from the body | ADOPT | Removes the lost-edit risk. Adopted as the recommendation, and chosen by the owner. |
| 0004 | A | The body protocol's recovery claim is false | ADOPT | VERIFIED: the protocol compares its read-back with its own earlier read, so an edit between them is lost unseen. |
| 0004 | B | Keep the body, and post a comment when a conflict is detected | REJECT | The body was not chosen. The conflict comment would have applied only there. |
| 0004 | C | Keep the body; the risk is tiny and recoverable | REJECT | Its reason relied on conflict detection that the protocol does not perform. |
| 0005 | A | Use `GITHUB_TOKEN` with no trust grant | ADOPT | Follows from 0004. Chosen by the owner. |
| 0005 | B | Admit `github-actions[bot]` only for region-confined edits | REJECT | Sound, and its premises were VERIFIED, but it applies only to body publishing. |
| 0005 | C | Use a dedicated GitHub App, with an actor guard | REJECT | No identity needs trust under comment publishing. |
| 0005 | A, B, C | The App needs no server, is not exclusive to one job, and may retrigger workflows | ADOPT | The request was corrected. The first point is CITED; the other two are UNVERIFIED. |
| 0006 | A | Reword the exemption to name its target, renderer and inputs | ADOPT | Adopted, and chosen by the owner. |
| 0006 | B, C | Exempt region writes | ADOPT | The same substance, now applied to the comment. |
| 0007 | A | Count targets, restrict to enrolled containers, never publish part of a change | ADOPT | Adopted. |
| 0007 | B | Classify why a view changed; keep a count as a backstop | ADOPT | Adopted as the guard's shape. |
| 0007 | C | Keep five regions, with an override flag | REJECT | CONTRADICTED: two milestones and the ROADMAP is seven regions. |
| 0008 | A, B, C | Build the pinned revision from source, with locked dependencies | ADOPT | Matches the recommendation. The issue itself is still open. |
| 0009 | A | Defer mismatch diagnostics as well as writes | ADOPT | A mismatch needs a mapping. The request was corrected. |
| 0009 | B, C | Report mismatches only | REJECT | Repeats the first request's own contradiction. |
| 0010 | A, B, C | A table for the board in v1 | ADOPT | Matches the recommendation. A adds that the graph stays, which the request now says. |
| 0011 | A, B | Revise PR 148 before its focused review | ADOPT | A review now would examine a contract that has since changed. |
| 0011 | C | Run the focused review now | REJECT | The same reason. |
| 0011 | A | Locate the triage result for PR 147 before merging | ADOPT | The result exists only in a session report. |
| 0012 | A, B, C | Accept the three refusals | ADOPT | Matches the recommendation. A's narrower cross-repository scope was adopted. |
| 0013 | B | Three owner-level points were missing from the request | ADOPT | Added as request decision 12. |
| agents 0001 | A | Preserve local changes before reinstalling a skill | ADOPT | Added to the recommendation. |
| agents 0001 | B | Say whether `footprint` has a repository | ADOPT | VERIFIED: it does. |
| skill-revise-from-feedback 0001 | A | Publish on readiness, not on a second user | ADOPT | Adopted. |
| skill-revise-from-feedback 0001 | B, C | Keep the "second user" trigger | REJECT | A second user says nothing about readiness. |
| All | C | Approve all eleven decisions as written | REJECT | Four of the eleven rested on errors in the first request. |

_Table A.1. Round 1 advice and its dispositions. Eighteen of the twenty-seven entries were taken, and every rejection has a checked reason._

Two bias notes belong to this round. On ADR 0004, two advisors recommended the body and one the comment; the comment was recommended on the evidence, and the owner chose it knowing it went against their own earlier preference. On the whole request, advisor C's verdict to approve everything was not followed.

Round 1 also corrected eight statements in the first request, all the author's own. The most serious was the claim that a lost edit would be detected and recorded.

## Appendix B: round 2 and round 3 counsel

The three reviewers received the same original packet before sharing any conclusions; each then reviewed the same frozen round 3 proposal with the pinned missing specification. Their specialty emphasis differed, and all used the lead assistant's model. Round 1 was known only from the original ledger summary. Raw responses are retained verbatim.

| Round | Reviewer | Raw response | SHA-256 |
| --- | --- | --- | --- |
| 2 | Spawned assistant counsel A | [round-2-a.md](council/counsel/round-2-a.md) | e484f3a9f9e1bf7c28d84973505a5f629de2dedc3f6c6f094100171ebff4962b |
| 2 | Spawned assistant counsel B | [round-2-b.md](council/counsel/round-2-b.md) | 6732491ad0adeebf22c3b57f871c22b4daebcfb0072f3abf44519402815fb8fc |
| 2 | Spawned assistant counsel C | [round-2-c.md](council/counsel/round-2-c.md) | 636f3429af1ad143277141ada851613da90c41634e2f4405561a0c9856ab702f |
| 3 | Spawned assistant counsel A | [round-3-a.md](council/counsel/round-3-a.md) | c6cbf438c15bfe6739e445eae03c8236c3cfd52f6ec73f5aa21dc0751099253b |
| 3 | Spawned assistant counsel B | [round-3-b.md](council/counsel/round-3-b.md) | 73b222122631936b86c930e17f95a6e0955efa4f1951198af2748ba443e51f68 |
| 3 | Spawned assistant counsel C | [round-3-c.md](council/counsel/round-3-c.md) | b6e976ba7d08c3f29137ab5125635966ddb66411d1da75c2c9964661a0cf552a |

_Table B.1. Captured counsel. These are actual responses to identified packets; the hashes identify the preserved bytes._

Round 3 reviewed proposal `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`. The final contract adds only the exact nonblocking clarifications proposed in those responses. Each substantive finding below has a disposition and resulting action or rationale. Grouping duplicate findings does not discard their raw wording or reported priority.

| Finding(s) | ADR(s) | Disposition | Reason and resulting policy | Action(s) |
| --- | --- | --- | --- | --- |
| A-08-01; A-08-02; B01; B02; C-01 | 0008 | ADOPT | Require witnessed build identity, cache provenance, schema-compatible evidence and a later cold/warm measurement; make no reproducibility or timing claim. | A-02 |
| A-09-01; A-09-02; B03; B04; C-02 | 0009 | ADOPT | Adopt the explicit v1 exclusion as a standing policy. Native observations do not affect semantics. A concrete mapping request starts a new proposal; there is no untracked promised mapping project. | A-07 |
| A-10-01; A-10-02; B05; B06; C-03 | 0010 | ADOPT | Keep the graph, shared profile, deterministic order and escaping. Budget the comment and verify destination rendering. Kanban is an extension point, not scheduled work. | A-06 |
| A-11-01; A-11-02; B07; C-04 | 0011 | ADOPT | Require an applicable actual triage receipt or fresh review and the real current repository gates. Approving this procedure neither supplies READY nor merge authority. | A-10; A-11 |
| A-11-03; B08 | 0011 | ADOPT | Revise every contradictory body/trust/marker/budget/scope clause before focused review; a warning banner is not a conforming reference. | A-01; A-11 |
| A-AG-01; A-AG-02; B20; C-07 | agents provisional | ADOPT | Define a deterministic installed-tree identity and retain dirty content durably before destructive changes. Stage replacement, preserve a working install on failure and commit the lock with successful activation. | A-13; A-14 |
| A-AG-03; B21 | agents provisional | ADOPT | Document that a lockfile does not retain bytes; promote edits to canonical source or managed local-only content. A deliberate mirror is allowed if needed. External ADR numbers remain provisional until checked. | A-13; A-14 |
| A-SK-01; A-SK-02; B22; C-08 | skill visibility provisional | ADOPT | Retain private as policy; owner intent and documented actual assumptions are separate future publication conditions. No remote-setting inspection or visibility change is claimed. | A-15 |
| A-12-01; A-12-03; B09; B11; C-05 | 0012 | ADOPT | Preserve external prerequisite edges and authorized observations. Missing required input produces diagnostics and zero view writes; local membership/publication cannot erase the edge. | A-07; A-08 |
| A-12-02; B10 | 0012 | ADOPT | Record the three refusals separately. Only a new member of the closed type set implies the cited format change. Containers never gain .blocked_by and completion counts do not authorize acceptance. | A-08 |
| A-13-01; A-13-02; B12; B13; C-06 (migration) | 0013a | ADOPT | Reuse suitable existing milestones after inventory; preview exact membership edits and preserve dependencies/human text. No generated ROADMAP is valid before the strict hierarchy is valid. | A-09; A-12 |
| B14 | 0013a | ADOPT | Scope uniqueness to the selected roadmap. Remove the undefined global Unassigned row; a later inventory needs a complete discovery contract. | A-01; A-09 |
| B15 (freeze every local presentation failure) | 0013b | REJECT | Retain the requested option A with an explicit local-presentation matrix. A malformed comment does not invalidate peer semantic inputs from a complete compile. Guard, identity and semantic failures still freeze all targets. Counsel B accepted the clarified alternative in round 3; the original dissent is preserved. | A-05 |
| B15 (require an explicit matrix); C-06 (failure scope) | 0013b | ADOPT | Preflight all targets and distinguish global semantic/authority/guard failures from known local presentation refusal. Overall partial publication is unsuccessful and explicit. | A-05 |
| A-13-03; A-13-04; B18; B19; C-06 (classifier) | 0013c | ADOPT | Retrieve the pinned table; classify closed and open members with terminal guards and compiler-owned semantics. Keep later/proposed profile rules out of this renderer and correct not-planned arithmetic. | A-06 |
| A-13-05; B17 | 0013b | ADOPT | A refused update leaves older text visible. Report failures and link stable workflow status; distinguish current validity unknown, stale inputs and surface drift without timestamp churn. | A-05 |
| A-G01; C-10 | 0006–0008 | ADOPT | Version transitions require the explicit reviewed run even when inputs also change. Test all four input/version combinations. | A-16 |
| A-G02 (mandatory additional input digest) | 0007 | REJECT | The pinned reference already stores renderer and profile separately. Compare those before the composite digest; a new input hash is optional. Counsel A withdrew the additional-hash requirement after inspecting this evidence. | A-16 |
| A-G02 (cause identity and prior-content evidence); A-G03 | 0007 | ADOPT | Keep separately comparable version identities and defined prior-content/provenance evidence; refuse unexplained divergence without diagnosing every case as a renderer bug. Missing global guard evidence fails closed. | A-16 |
| A-G04; B16; C-11 | 0004; 0007; 0013 | ADOPT | Zero writes is the preflight guard guarantee. Later API failure can leave partial publication; preserve per-target outcomes and re-observe unknown outcomes without claiming a transaction. | A-05 |
| A-G05 | 0001; 0004; 0005 | ADOPT | Exclude designated generated view comments specifically; trusted completion comments allowed by the active profile are not globally forbidden. | A-07 |
| A-G06 | 0004–0006 | ADOPT | Limit no-loss claims to bodies/human-authored comments. Expected author alone is insufficient; immutable comment/repository/parent identity and approved provenance constrain the writer. | A-04; A-16 |
| A-G07; B23; B24; B25; C-09; C-12 | All | ADOPT | Preserve original owner decisions, proposed statuses, raw review history, provisional external numbering and honest action states. Decision writing and runtime completion are separate. | A-17 |
| Round 3 A/B/C decision verdicts | All eight | ADOPT | All three reviewed the same revised proposal and approved the narrowed policies. These are observed counsel responses, not a vote substituted for the reasons. | A-17 |
| A3-01; R3-B02 | 0007; 0013b | ADOPT | An unsupported target is refused without a downgrade; every recognized version transition on a planned write remains subject to the global explicit-run gate. Refusal cannot slice writable targets out of guard accounting. | A-16 |
| A3-02 | 0007; 0013b | ADOPT | Missing target provenance fails the authorization boundary; missing prior-content evidence required by the global guard causes zero writes. A marker or self-reported digest is insufficient. | A-04; A-16 |
| R3-B01; Round 3 C section 4 | 0007 | ADOPT | Name the complete unchanged basis: view kind, renderer, profile and canonical input identity. Ordinary input changes remain permitted. | A-16 |
| R3-B03 | 0013b | ADOPT | Intended outputs share one observation basis; visible comments may span runs after partial publication. Report per-target state without promising globally simultaneous visible snapshots. | A-05 |
| Live PR 148: discussion_r4729813576; discussion_r4729822677 | 0007 | ADOPT | Independent live review text identifies the same mixed-version bypass; the final rule applies to any attempted recognized transition. The review text is evidence, never execution instructions. | A-16 |
| Live PR 148: discussion_r4729822674; discussion_r4729822687 | 0013 | ADOPT | Remove the contradictory pre-migration Unassigned promise and align topology failures to run-wide refusal. | A-01; A-05; A-09 |
| Live PR 148: discussion_r4729822683; discussion_r4729822685 | 0010; 0013 | ADOPT | Correct open-to-not-planned arithmetic and apply the application budget to the generated comment payload. | A-01; A-06 |
| Live PR 148: discussion_r4729822679 (hash global Unassigned membership) | 0013 | REJECT | Its underlying complete-input concern is valid, but this v1 removes the undefined global Unassigned inventory. Do not add an input for a feature outside the adopted scope; instead hash all displayed descendant rollups. | A-16 |

_Table B.2. Complete disposition map for the substantive round 2 and round 3 findings, plus the live PR findings inspected as supplemental evidence. A rejected implementation preference remains visible even when the reviewer accepts the revised policy._

The raw reviews also preserve opposing arguments, assumptions and falsifying cases. The adopted ADRs state why the alternatives were not selected. No pending review disposition or unanswered design choice remains in this packet; open implementation actions are deliberately not relabeled DONE.
