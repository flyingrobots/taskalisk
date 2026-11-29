# Taskalisk: adopted decision rulings and implementation requirements

Status: ratified by the owner on 2026-11-28, after this record was written; the text below is kept as the outside assistant wrote it. The eight design rulings below were recorded on 2026-11-28 in America/Los_Angeles by the lead assistant under the delegation described in section 1, after independent counsel on the original and revised packets. These are complete choices with implementation and integration actions still open. The four prior owner rulings remain intact. No repository mutation, message, merge, enrollment, migration or visibility change was performed in this exercise.

## 1. Evidence and authority

All reviewers received the same original nine-file packet, this proposal, and the pinned supplement. Original round 2 raw responses are preserved separately and were not shared among reviewers before their final response. Their original context includes the supplied round 1 summary. Same-model independent review is independent reasoning, not evidence of independent model families or independently collected observations.

The supplied ledger section 3 explicitly delegates the eight noncritical choices to the author after counsel, subject to owner override. James's current instruction asks for the ledger to be filled and decisions made. The lead assistant recorded these design rulings under that delegation, not attribute new verbatim approvals to James. The delegation does not establish live merge, public disclosure, or human-content edit authority.

Pinned additional evidence is in `council/evidence/` (the snapshot of agents #2 is withheld from this public repository): `views-at-9522dbd.md` from `flyingrobots/taskalisk@9522dbd25acfd581503bd97a9cc03112276c070e:docs/views.md`; `agents-at-cc89d9b.md` from `flyingrobots/taskalisk@cc89d9be4a6209b54edca94326ec089b4e820063:AGENTS.md`; normalized PR 147 and PR 148 snapshots; and School #75 and agents #2 issue snapshots. `evidence-manifest.json` records source sizes and SHA-256 digests. PR 147 was open at `9c075d356a2e4d3231469468a464f46001c08509`; PR 148 was open at `9522dbd25acfd581503bd97a9cc03112276c070e`. This is a point-in-time observation, not a current merge gate. The complete original triage report, required-check state and thread state have not been recovered or revalidated. `docs/views.md` is explicitly a proposed, unimplemented reference with superseded body-writing sections.

ADR 0002 remains Proposed in the supplied record. ADR 0001's separately proposed completion-evidence edge requirement also stays Proposed. Nothing here changes compiler admission, profile semantics or a released output schema.

## 2. The eight adopted rulings

Each ruling settles the choice now and names implementation work separately. Native-milestone integration and kanban are excluded from this v1 contract rather than promised as scheduled work: there is no separately deferred decision hidden behind APPROVE. If a concrete consumer requests either capability, the maintainer opens a new scoped proposal with the required evidence. Retaining private visibility is likewise a standing policy, not a scheduled publication.

| ADR | Exact selected option | Reason and limit |
| --- | --- | --- |
| 0008 | APPROVE request decision 5 option A: build the approved Rust source revision with locked dependencies and a controlled cache | Matches the source-build policy and Python freeze; release distribution does not block this feature. |
| 0009 | APPROVE request decision 6 option A: no native-milestone writes or mismatch diagnostics in v1 | A correspondence is absent. Observed native metadata may be displayed but affects no membership, readiness, planning or progress totals. |
| 0010 | APPROVE request decision 7 option A: Markdown table board, retaining the Mermaid dependency graph | One board representation minimizes v1 surface while the graph continues to express dependencies. |
| 0011 | APPROVE request decision 8 option A as the evidence-backed merge procedure | Recover or rerun PR 147 triage, verify the actual candidate and all repository gates, then merge under applicable authorization; revise PR 148 before focused review. This ruling is neither a READY receipt nor a merge authorization. |
| 0012 | APPROVE request decision 11 option A, with three separately named subrulings | No new gate type, no automatic container closure, no cross-repository view membership or publishing; existing external prerequisite observation remains. |
| 0013 | APPROVE request decision 12 option A, precisely narrowed by sections 3 and 4 below | Strict root hierarchy, global semantic failure, isolated target-presentation refusal, and a total single-column board classifier over compiler outputs. |
| agents 0001 (provisional) | APPROVE request decision 9 option C: hybrid source/install-record policy | Track canonical local-only source; use exact install records for repository-backed skills; refuse destructive steps on dirty installs until preservation is verified. |
| skill-revise-from-feedback 0001 (provisional) | APPROVE request decision 10 option A: retain private policy | Public sharing requires documented assumptions and a deliberate owner decision; no second-user trigger. |

_Table 2.1. The adopted outcomes settle eight present choices without claiming any implementation or external action occurred._

For 0008, the build identity includes the full approved source commit, lockfile digest, toolchain, platform/target and relevant features. Pin the reusable workflow and build actions too. The publishing job must never execute triggering PR code or a cache/build artifact whose provenance belongs to an untrusted context. A cache key alone is not attestation. Record the actual produced executable digest and build identity in an appropriate run artifact; adding public machine fields follows schema versioning. Measure a cold and warm build when implementation exists; no timing or binary reproducibility claim is made now.

For 0010, use one named compiler profile and one compiled observation set for board, graph and counts. Order members within a column by `.children` written order, escape output per medium, and test the retained graph on the actual destination. Apply the existing 60,000-character overall budget and 24,000-character section caps to the generated comment payload, including its metadata, headings, links and notices. Human issue-body length consumes none of that comment budget. The server limit and exact counting unit remain implementation verification work; these numbers are the selected conservative application budget, not a newly verified platform limit.

For 0011, the real repository gate requires Baker Street READY, no unresolved review threads or open review requests, and all required checks passing; without CI, say so and run the required offline tests on the candidate. Preserve the old PRs and review history. A missing old triage artifact can be replaced by a fresh appropriately scoped review; copying a remembered READY label cannot replace it. Do not hold the two-line ignore-rule PR behind the unrelated view design. An available `mergeable` flag does not prove these gates. New rulings, revision work, tests, reviews and merges remain separately recorded.

For the agents policy, the install record identifies repository, full resolved commit, skill path, a versioned deterministic installed-tree digest definition and any transform identity. The digest boundary must define paths, file bytes, executable modes, symlink treatment and exclusions. Compare the existing installation against its last recorded baseline before replacing it or dropping its only tracked copy. Dirty content causes refusal unless an authorized preservation operation has saved verifiably recoverable bytes to durable source or a checkpoint. Stage and validate a replacement before activating it; failed fetch/verification leaves the old installation usable, and the lock record changes only with successful activation. A lockfile is identity evidence, not a backup. Verify provisional external ADR numbers before placing these records in their own repositories; that is integration work, not an invented allocation event.

For the private skill policy, the review does not assert that remote visibility has been inspected, and does not modify visibility. Later publication preparation inventories actual assumptions, dependencies, private examples and the intended audience. Documentation completeness alone never causes automatic publication.

## 3. ADR 0013: migration and failure boundary

The migration preserves school#75 as the intended named root, whose direct children must be milestone containers and whose milestone children must be tasks. Existing milestones #424–#429 are reported in the original packet; inspect and reuse the appropriate ones, creating only missing containers. A before/after manifest must account for each selected task exactly once, preserve issue identities, dependency edges and human text, and identify changes of membership explicitly. Preview the candidate hierarchy with no mutations; apply only concrete authorized edits, then compile/read back the complete resulting hierarchy before enabling publication. Enrollment and membership edits remain outside automatic regeneration. No exact migration is claimed complete or invented from the partial inventory.

The current direct-task shape of #75 is invalid for this view contract. Until it is migrated and validated, publish no generated ROADMAP for it. Remove the promise of an Unassigned row before migration. V1 does not render a global Unassigned inventory: the strict selected-root traversal has no defined universe of unassigned tasks. An unassigned-task report would require a separately defined complete discovery scope; unrelated containers and their members are not silently absorbed into this roadmap. The at-most-one-milestone constraint applies within the selected roadmap's milestone set; it does not rewrite the core format's general container semantics.

The distinction between semantic invalidity and a presentation target problem is explicit. The classification below applies before mutation.

| Condition | Publication result | Required evidence |
| --- | --- | --- |
| Compiler-declared invalid or incomplete basis, required unresolved/inaccessible prerequisite, missing/duplicated named root, or invalid selected hierarchy including duplicate membership or foreign children | Zero writes for the run | Report the exact refusal and incomplete input; do not erase the missing edge or reinterpret it as satisfied. |
| Bulk-change guard refuses, unauthorized renderer/profile transition, or unexplained rendered-content divergence with unchanged identities | Zero writes for the run | Record the rule that refused the full intended change set before mutation. |
| A known enrolled target has malformed generated sections, an unsupported comment protocol/renderer, or an over-budget payload after allowed degradation | Refuse that whole comment; independently valid target comments may publish | Preflight every intended target; report partial intended publication and mark the overall run unsuccessful; never silently omit members from a valid peer's counts. |
| Enrollment identity fails (wrong repository, parent, immutable comment ID or author), or enrollment configuration is ambiguous | Zero writes for the run | Treat target-identity failure as an authorization-boundary failure, not harmless local formatting. |
| A member cannot be classified from the active compiler outputs, including an unknown terminal reason | Zero writes for the run | Rendering cannot certify a complete partition or roadmap totals from that basis; emit a finding. |
| API/network failure after successful preflight | Earlier writes may remain; stop or reconcile according to the writer's specified outcome policy | Record each verified, failed or unknown outcome; observe unknown outcomes before retry; claim no multi-comment transaction. |

_Table 3.1. The adopted failure matrix retains request option A's isolated presentation failures while keeping semantic, authority and bulk-guard refusals global._

This intentionally declines counsel B's stricter suggestion that every local presentation defect freeze all targets. Peers' semantic validity comes from the same complete compile, and a bad comment marker does not invalidate their inputs. A failed milestone comment does not remove that milestone's valid compiler data from the ROADMAP; the run report separately identifies publication failure. This is an explicit availability choice within the requested option A, not a claim of per-view compiler validity certificates. If the implementation cannot keep semantic validation independent of target formatting, it must refuse globally until it can satisfy this matrix. The intended outputs of a run share one observation set; the currently visible collection of comments may span several successful runs when publication is partial. The report therefore describes per-target publication state and never claims that every visible comment represents the same observation set.

Generated comments describe a successfully rendered observation snapshot, not a guarantee of current world state. Include a stable link to workflow status and explain that a failed refresh leaves the previous view unchanged. Report incomplete external observations in structured diagnostics and the run report, not by writing a deceptively fresh placeholder after a failed compile. No timestamps enter the view digest, and a failed compile alone proves neither stale nor correct: current validity is unverified. Preserve distinctions among stale input identity, observed surface drift and unverified current state.

## 4. ADR 0013: board predicates

Classify every selected task, including closed members. Closed-state handling precedes open-state predicates. For open tasks, evaluate the following compiler-derived predicates in order; no renderer reads raw PR state or reimplements admission/profile logic.

| Order | Predicate | Column/result |
| --- | --- | --- |
| 1 | Closed with compiler-normalized reason completed | Done |
| 2 | Closed with compiler-normalized reason not planned | Not planned |
| Guard | Closed with any unrecognized reason, or unsupported/incomplete compiler state | Finding; semantic refusal, never fall through into an open column |
| 3 | Open and compiler status `in-review` | In review |
| 4 | Open and compiler status `wip` or `in-progress` | Active |
| 5 | Open and compiler status `parked` | Parked |
| 6 | Open and compiler status `blocked` (including an opaque blocker when represented this way) | Blocked |
| 7 | Open, in compiler frontier Q1, and dispatchable under Q2 | Ready |
| 8 | Open, not in compiler frontier, with no earlier match | Waiting |
| Guard | Any unmatched state, including frontier but not dispatchable without a supported earlier status | Finding; do not guess Ready or Waiting |

_Table 4.1. The complete adopted first-match classifier makes the supplied order executable without treating unknown closed states as open work._

The partition is `members = done + not_planned + open`, with `open = in_review + active + parked + blocked + ready + waiting`. Closing one open task as not planned decreases open by one and increases not_planned by one; done is unchanged. A task already closed as completed stays Done even if a PR remains open. A blocked frontier member is Blocked, never Ready. Mixed draft/non-draft PR interpretation belongs to S2, and later `/3` hold behavior stays in its own profile; the renderer must not implement it early. Unknown terminal states and missing compiler observations produce a finding, not a plausible status label.

Required future witnesses cover all overlap cases above, empty milestones, unique membership, unreachable external prerequisites and profile-version transitions. These are acceptance criteria, not passing test claims.

## 5. Compatibility clarifications for the four owner rulings

These requirements implement the narrower of already adopted boundaries and correct unsupported explanations. They did not change the owner ADRs when written. On ratification, ADR 0007 was amended and ADR 0005 clarified to carry them, and neither creates a new grant of authority.

First validate the run's semantic and authorization requirements and identify targets that cannot be written. An unsupported protocol or renderer refuses that target without attempting a downgrade, migration, recreation or rebinding. For every remaining proposed write, compare the stored renderer and profile identities before interpreting the combined digest. Any recognized renderer or profile transition, alone or together with input changes, requires the explicit reviewed upgrade run; without that authorization, the run writes nothing. A target refusal never permits slicing otherwise writable targets out of the guard calculation. With versions unchanged, the existing composite digest can distinguish input changes: the retrieved reference already stores renderer and profile separately. Separate component hashes may be useful, but an additional input digest is not required merely to implement this cause classifier. Detect unexplained surface drift against known prior generated content; the specification must define that witness. If target provenance cannot be established, the authorization boundary fails and the run writes nothing. If the prior-content evidence required by the global guard is missing, the guard refuses before any mutation; a matching marker, expected author or self-reported digest alone is insufficient. With renderer, profile, view kind and canonical input identities all unchanged, different generated bytes require refusal. This does not by itself identify whether the divergence came from a human edit, another workflow, corruption or nondeterminism.

Second, the guard's zero-write guarantee applies to preflight refusal. GitHub multi-comment publication has no transaction in this design. Preserve per-target outcomes, partial success and reconciliation of unknown outcomes. Local rendering refusal may exclude that target under Table 3.1; a guard or authorization refusal may never be converted into target slicing to evade its limit. Count actual immutable comment targets, not view sections, and set the backstop from a recorded enrollment inventory. The count seven is an illustrative School topology, not a live measured enrollment inventory.

Third, precisely exclude designated generated view comments from planning and completion evidence. Do not say that all comments can never be compiler inputs: ADR 0001 allows trusted completion comments for some types under `/3`. Publishing permissions do not make the bot trusted. No trust entry is added, no App is required, and the code-level boundary checks repository, parent issue, immutable comment ID and expected author; a marker or shared bot author alone is insufficient.

Fourth, qualify the no-loss guarantee to issue bodies and human-authored comments, which the publisher does not update. The generated comment is an exclusively generated, disposable surface. Its initial enrollment and the one-time body link remain approved edits, and a missing/deleted comment is not recreated or rebound automatically. A person or privileged workflow can still alter the generated comment; unexplained drift stops ordinary publishing. The comment's metadata is evidence of renderer state only under the approved writer's provenance, not an authentication capability.

Fifth, ROADMAP aggregate inputs must include everything that can change displayed descendant counts or estimates. Explicitly record the selected milestone/task membership and derived displayed rollups, relevant title/state/order inputs and named versions; a digest over only the root's direct milestone identities is insufficient. Retaining a global Unassigned row is rejected for v1, so the narrower proposed fix to hash undefined unassigned membership is inapplicable; the broader complete-input invariant remains required.

## 6. Integration and completion boundary

The [completed ledger](decisions-ledger.md) records the eight outcomes, preserves the four owner decisions and round 1 summary, assigns implementation actions, and disposes of the six actual counsel responses. The [current request](decisions-request.md) has no unanswered design choice in this packet. The original request and the frozen round 3 proposal remain available for reconstruction.

Integrate this record and ADRs 0008–0013 into the existing PR 148 work, revise the proposed ADR 0003 and `docs/views.md`, then perform the focused review on that candidate. Keep the original owner rulings and quotations as history; link these compatibility requirements rather than rewriting the prior approval event. Provisional records for the agent hub and private skill must be placed only after checking their repository namespaces. Implementation, tests, enrollment, migration and external actions retain their own owners and completion evidence.

No design choice is left OPEN and no separately deferred feature commitment is disguised as a present approval. Native integration, kanban and public sharing are standing scope/visibility policies with explicit conditions for a future proposal; none has been scheduled. The publisher remains unimplemented in the reviewed reference, and the automatic-write exemption remains inactive until its boundary witnesses pass.

The original council helper event log was not supplied, and its helper has no import command for this handwritten ledger. This continuation preserves the original history and directly validates its documents instead of fabricating events or claiming `check --complete` ran. Document completion is recorded separately from repository integration and implementation completion.
