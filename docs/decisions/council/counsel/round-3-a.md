# Taskalisk council, round 3: counsel A

I reviewed the frozen proposal with SHA-256 `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`, the evidence manifest, the pinned `docs/views.md` and `AGENTS.md`, and my own round-2 findings against the original packet. I verified the proposal digest and all fifteen manifest entries locally. I did not read another counsel response or perform a repository mutation, merge, enrollment, migration, visibility change or external message.

**Verdict: APPROVE the eight narrowed design rulings.** No blocking counterexample remains in the proposed choices. The publication implementation still owes concrete witnesses and a precise writer specification, as the proposal explicitly records. Those are implementation obligations, not evidence that must exist before choosing these policies. Two nonblocking wording clarifications below make the approved boundaries harder to misread.

## 1. Rulings

The final proposal resolves the material defects identified in my original review without asserting that the feature or merge gate has been completed.

| Decision or materially changed contract | Verdict | Reason |
| --- | --- | --- |
| ADR 0008: approved source build and controlled cache | APPROVE | Full source identity, locked dependencies, toolchain and target identification, actual executable digest and provenance restrictions address the cache-substitution counterexample; no binary reproducibility or build-time claim is invented. |
| ADR 0009: no native integration in v1 | APPROVE | This is a complete present scope decision. It no longer disguises an untracked deferred decision, and observed metadata has no authority over membership or planning. |
| ADR 0010: table board with dependency graph | APPROVE | One compiled basis and named profile govern all representations; generated-comment budget accounting replaces the obsolete body budget. |
| ADR 0011: merge procedure | APPROVE | The pinned repository gate is now available, the procedure requires the actual applicable review and checks, and the ruling explicitly supplies neither READY evidence nor merge authorization. |
| ADR 0012: three scoped refusals | APPROVE | External prerequisite observation remains supported; unavailable prerequisites are reported without dropping edges or publishing incomplete views. |
| ADR 0013: migration and selected-root scope | APPROVE | Existing milestones are reconciled rather than blindly replaced; the invalid root remains unpublished, and the undefined global Unassigned inventory is removed. |
| ADR 0013: failure matrix | APPROVE | Semantic, authorization and guard failures are global; independent presentation defects may leave a target unchanged while valid peers publish, with unsuccessful overall status and explicit outcomes. |
| ADR 0013: board classifier | APPROVE | Closed members are included, unknown closed reasons cannot fall through to open columns, compiler outputs remain authoritative, and the counts form an explicit partition. |
| Agents provisional ADR 0001: hybrid source/install policy | APPROVE | The policy defines identity and dirty-install preservation, stages replacements before activation, preserves the old installation on failure and distinguishes a lockfile from a backup. |
| Skill visibility provisional ADR 0001 | APPROVE | Private is the standing policy, and publication remains a deliberate owner action after preparation, rather than an automatic event. |
| Compatibility clarifications for ADRs 0004–0007 | APPROVE | The proposal preserves the original owner rulings and narrows unsupported guarantees without creating trust, enrollment or publishing authority. |

_Table 1. Final advice on the narrowed rulings. The decisions can be recorded now while implementation and external actions remain separately tracked._

The supplied delegation supports design rulings by the lead author after counsel. The proposal correctly avoids attributing fresh quoted approvals to James or treating a decision document as authority to change human issue text, merge a PR or publish private material.

## 2. Resolution of the previous blockers

The pinned reference resolves the uncertainty about stored version metadata. Its marker record already contains renderer, profile and combined digest separately. Therefore, after proving the metadata belongs to the approved writer's recognized target, the implementation can compare renderer and profile identities first. If those are unchanged, a change in the combined digest distinguishes an input change under the selected canonical recipe. A separate input digest is optional for that classifier. My earlier objection to an opaque combined hash does not require adding a new hash now that the actual metadata is available.

The mixed-change bypass is closed: any recognized renderer or profile transition requires the explicit reviewed upgrade run, even when inputs change simultaneously. Input movement cannot launder a renderer change into an ordinary update. The no-transition/input-change case can publish normally, and the no-transition/no-input-change/content-divergence case must refuse.

The proposal also fixes the overbroad comment claim. Generated view comments are excluded from planning and completion evidence; trusted completion comments allowed by ADR 0001's /3 policy retain their separately defined role. No bot trust is inferred from publishing permission, expected author or a metadata marker.

The no-loss guarantee is now properly bounded. The publisher does not update issue bodies or human-authored comments. The designated comment is a disposable generated surface; it is not a protected store for manual prose. Unexplained alterations cause ordinary publishing to stop, and a missing target is not automatically recreated or rebound.

Publication atomicity is stated honestly. A semantic, authority or bulk-guard refusal occurs before mutation and yields zero writes. A transport failure after writes begin may leave a partial result. Per-target verification and observing unknown outcomes before retry are retained. This resolves the contradiction between the original guard's “never publishes part” wording and the reference's separate partial-publication behavior.

The supplied classifier previously allowed an unknown closed state to satisfy an earlier status rule before reaching its final finding row. The revised closed-state guard makes that impossible. A completed issue with an open PR stays Done; an unknown closed issue is refused, not relabelled In review. The corrected not-planned arithmetic also removes the erroneous witness in the old reference that claimed the completed count changes when an open member closes as not planned.

These are substantive repairs supported by the frozen supplement, not a change of vote caused by another reviewer's conclusion.

## 3. Local failures, version transitions and Unassigned scope

The proposed distinction between local formatting failure and semantic invalidity is coherent. A malformed marker in one enrolled comment does not make the compiler's complete observation set incomplete. Publishing valid peers, retaining the failed target unchanged and marking the run unsuccessful is an explicit availability choice. The ROADMAP may still summarize that milestone's valid compiler data; the failed publication is a separate observation. There is no need to invent per-view semantic certificates to justify that separation.

**A3-01 — SHOULD, wording clarification, not a new ruling prerequisite:** Make the precedence between an unsupported renderer on an unwritable target and a recognized version transition explicit. Table 3.1 calls an unsupported renderer a local refusal, while section 5 says any version change requires the global gate. Their intended scopes are compatible, but a literal implementation could interpret the same newer target renderer both ways.

Replace the opening of section 5's first paragraph, through the sentence ending “requires the explicit reviewed upgrade run,” with:

> First validate the run's semantic and authorization requirements and identify targets that cannot be written. An unsupported protocol or renderer refuses that target without attempting a downgrade, migration, recreation or rebinding. For every remaining proposed write, compare the stored renderer and profile identities before interpreting the combined digest. Any recognized renderer or profile transition, alone or together with input changes, requires the explicit reviewed upgrade run; without that authorization, the run writes nothing. A target refusal never permits slicing otherwise writable targets out of the guard calculation.

This replacement expresses the proposed matrix's existing intent. It does not grant a new exception to the guard or allow an unknown renderer to be silently overwritten. The corresponding future tests should pair one unsupported target with one valid input-only update, and separately pair one recognized unauthorized renderer transition with one valid input-only update; only the first case permits the valid peer's publication.

Removing Unassigned from the v1 ROADMAP is also sound. The selected-root traversal supplies a membership universe; it does not supply a complete global universe of nonmembers. An inventory of everything outside that root needs a discovery contract of its own. The at-most-one-milestone rule is now explicitly scoped to this selected roadmap rather than silently redefining all containers in the core format.

The root migration remains a separate authorized operation. Retaining #75 as the intended root does not assert that its current direct-task shape is valid or authorize the publisher to rewrite its membership automatically.

## 4. Remaining implementation obligations

The remaining work does not prevent adopting these policies. It prevents claiming that a safe publisher, migration or merge already exists.

**A3-02 — SHOULD, wording clarification:** State the fallback for missing provenance or a missing prior-content witness. The proposal requires a witness but leaves failure behavior implied. Add the following sentence after section 5's sentence “the specification must define that witness”:

> If the target's provenance cannot be established, refuse the run as an authorization-boundary failure. If required prior-content evidence is missing and the guard therefore cannot classify the proposed change, refuse the run as a guard failure. Report the missing evidence; a matching marker, expected author or self-reported digest alone is insufficient.

This is a conservative application of the existing evidence boundary. It does not prescribe a new persistence architecture. The writer implementation can choose the witness mechanism, but it must test the claimed property and record its scope. Metadata carried only in a comment is not independently authenticated simply because it calls itself generated.

The action ledger should retain the following substantive obligations, with concrete acceptance evidence when implemented:

| Obligation | Required future evidence |
| --- | --- |
| Version and input cause classification | All four input/version-change combinations; unsupported target behavior; no downgrade or implicit version transition. |
| Surface drift and provenance | A defined, verifiable prior-content witness; refusal on altered content, missing witness or unauthorized rebinding; no attribution of every drift to a renderer bug. |
| Whole-comment publication boundaries | Wrong ID, wrong parent, wrong repository, wrong author, deletion and ambiguous enrollment are refused under the selected global/local matrix. |
| Partial remote outcomes | A successful first write followed by a failed or unknown later write is reported truthfully, and unknown outcomes are observed before retry. |
| Board partition | Closed-state guards, mixed PR observations through S2, blocked frontier members, empty milestones and exact count arithmetic. |
| Complete aggregate identity | Membership, descendant state/estimates, displayed rollups, ordering and titles affect the appropriate view identities; unrelated changes do not. |
| Skill installation safety | Dirty changes survive verified preservation; failed download or verification leaves the old active installation and lock state intact; successful activation updates both consistently. |
| Merge eligibility | Applicable Baker Street READY, no unresolved threads or open review requests, and required checks or the stated offline fallback on the actual merge candidate. |

_Table 2. Evidence still owed by implementation. No row is represented as already passing._

The source-build measurements, actual platform text-counting behavior, exact migration inventory and final external ADR numbering are likewise implementation or integration work. They should remain honestly open actions rather than reasons to rerun identical architectural counsel.

## 5. Completion assessment

The proposal supplies enough evidence and precision to fill the ledger and write the eight durable decision records. The existing author delegation is sufficient for those decisions. It does not authorize an actual PR merge or the other external operations the proposal excludes.

The completed packet should say that the decisions were recorded, retain all raw counsel responses, preserve the prior owner ADRs unchanged, and show the remaining actions and their owners. It should not claim that an unavailable historical event log was reconstructed or that a helper closure command ran when it did not. Direct structural checks of the continued documents are the appropriate stated validation for this artifact.

There is no need for another council round on the same facts. The two suggested sentences clarify implementation behavior within the approved choices; the remaining work is to record those choices and then obtain the evidence required before execution can be called complete.
