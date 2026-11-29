# Taskalisk council, round 2: counsel A

This is independent advice from a spawned assistant of the same model as the lead assistant, dated 2026-11-28 in the user's timezone. It reviews packet `P514d27359e40`, the nine immutable source files extracted under `../source/`; the lead assistant verified their supplied SHA-256 digests. I read all nine files. I did not inspect another round-2 review, live repository state, pull-request checks, issue bodies, `docs/views.md`, or the original round-1 responses. The supplied ledger's round-1 summary is shared context, so this is independent reasoning over shared evidence, not independent evidence collection.

My advice is APPROVE the direction of all eight choices, with ENHANCE required for the precise publication, merge, and board contracts. The strongest remaining risks are incomplete change classification, overstated transaction guarantees, and reliance on a board predicate table that was not supplied. Every recommendation below is advice; the authorized author records the ruling.

## 1. ADR 0008: the sync tool's source in CI

**Recommendation: APPROVE option A, building the approved full source revision with locked dependencies and a cache.** This follows ADR 0001's existing source-build policy and Python freeze. Waiting for distribution work does not buy an immediate safety improvement, while extending Python would violate the accepted division of work.

The strongest opposing argument is operational: repeated source builds may become expensive or unreliable enough that publishing tested binaries should precede adoption. The packet explicitly labels build time unverified; no numerical performance claim is justified. One representative cold build and warm build would resolve that uncertainty without blocking the architectural choice.

**A-08-01 — MUST:** Treat the approved executable and workflow as the authority boundary. Build a full approved commit, never a triggering pull request's revision. Record the resolved source revision; a movable branch or tag is not the execution identity. Cache reuse must be bound to the source revision, dependency lockfile, toolchain and target, and a privileged publishing job must not execute an artifact whose provenance can be replaced by an untrusted build. These are implementation acceptance criteria, not an instruction to change repository settings in this review.

**A-08-02 — SHOULD:** Record the toolchain, lockfile digest and produced executable digest with the build evidence. Describe the result as identifiable source and a witnessed build. Pinned source alone does not prove reproducible binary output. If these become public Parley output fields, follow ADR 0002's schema-version rule instead of modifying a released schema in place.

**Falsifying example:** A cache supplies an executable built from a different source revision, while the run reports the approved SHA merely because that SHA was an input. The source-pin check would then attest the wrong executable. A deliberate wrong-revision artifact probe should be refused.

**Unanswered question:** What are the observed cold/warm build times and which approved CI inputs identify the toolchain? These affect implementation and future distribution work, not the present choice of source over a nonexistent release binary.

Evidence: request §7; ADR 0001 decisions 2 and 8 and its Consequences; ADR 0002 decision 2; ADR 0003 decision 15.

## 2. ADR 0009: native GitHub milestones

**Recommendation: APPROVE option A for v1: no native-milestone writes and no mismatch diagnostics; native metadata, if displayed, is labelled as observed.** A mismatch predicate requires a declared correspondence. Without it, a purported mismatch is an ungrounded inference.

The strongest opposing argument is that users already look at native milestone pages and will find divergent progress confusing. That can justify a subsequent explicit mapping decision, but it cannot define the mapping retrospectively by matching titles or numbers.

**A-09-01 — MUST:** Distinguish the approved v1 exclusion from the disposition of future mapping work. If the ledger records a formal DEFER, it needs an owner, a concrete revisit trigger and a durable tracking issue under the council process. An alternative is to approve the v1 contract outright and state that adding a mapping requires a later proposal; that is a scope decision rather than a claim that an unspecified future feature has already been scheduled.

**A-09-02 — SHOULD:** Use the trigger “a concrete consumer requests native-milestone drift reporting and identifies the correspondence it needs,” rather than “later.” A future mapping should use stable identities and define multiplicity and lifecycle behavior before reporting drift.

**Falsifying example:** Two containers share a title, or a container is renamed. Title matching silently selects the wrong native milestone. This invalidates the implicit-match alternative without needing to verify how many native milestones GitHub permits on one issue.

**Unanswered question:** Is there currently an actual consumer requiring native-milestone comparison? The packet provides none. The packet's unverified single-native-milestone claim is unnecessary to this ruling and should not be promoted to verified evidence.

Evidence: request §8; ADR 0003 decision 25.

## 3. ADR 0010: board presentation

**Recommendation: APPROVE option A, a Markdown table for the v1 board while retaining the status-colored Mermaid dependency graph.** The board and dependency graph communicate different facts. Nothing in choosing a table implies removing the graph.

The strongest opposing argument is that a kanban view is more immediately legible as a work board. If a live target render succeeds and a user finds it materially clearer, a subsequent view version is a cheap reversal. The supplied Mermaid version is owner-reported, not independently verified.

**A-10-01 — MUST:** Both board counts and graph styling must consume the same compiled observations and explicitly named profile. The table choice does not permit a second readiness implementation in the renderer.

**A-10-02 — SHOULD:** Preserve usable issue identifiers, stable ordering and escaping in the table. Prove the graph's rendering separately; choosing a table does not verify the remaining Mermaid surface.

**Falsifying example:** The table classifies a blocked frontier member as Ready while the graph classifies it as Blocked. A perfect Markdown render would still communicate contradictory state.

**Unanswered question:** Has the retained graph's exact syntax been rendered on the actual destination? That is a presentation acceptance check, not a reason to postpone the table decision.

Evidence: request §9; ADR 0003 decisions 8, 12, 13 and 21.

## 4. ADR 0011: merge sequence

**Recommendation: ENHANCE option A, then APPROVE the procedure: recover and record PR 147's real triage result, verify its applicability to the current revision, then follow the repository's merge gate; settle and revise PR 148, then run its focused review.** This approves a sequence, not a finding that either PR is currently merge-ready, and not a claim that a merge occurred.

The strongest opposing argument is that a focused review now could reveal broader defects before revision work. That may be useful as preliminary advice, but it cannot substitute for reviewing the revised contract that would actually merge. The already settled placement and identity choices make an immediate final review of the old body publisher especially wasteful.

**A-11-01 — MUST:** Preserve the actual triage artifact and the reviewed revision `9c075d3`; do not manufacture a READY report from the sentence that says one existed. Compare that reviewed revision with the PR's actual candidate revision. If the original artifact cannot be recovered, or material changes invalidate it, obtain a new review under the repository's real gate.

**A-11-02 — MUST:** Read current checks, required approvals and unresolved discussions before an actual merge. Treat the supplied “checks pass, one approval, no threads” as packet claims at an unspecified observation time, not live evidence. The repository's AGENTS.md and gate implementation were not provided.

**A-11-03 — MUST:** Revise all stale body-publishing references in PR 148, including the size budget, marker semantics, writer steps, permission rationale, migration instructions and consequences; merely changing the six numbered clauses explicitly listed in the warning will leave contradictions elsewhere.

**Falsifying example:** PR 147 receives another commit after `9c075d3`, but the earlier READY label is copied forward as if it covered the new code. The gate then accepts an unreviewed candidate. An applicable-review check must catch that.

**Unanswered question:** Does the user intend actual merge execution in this session, and what is the current authorized gate? The current deliverable can settle the procedure without asserting either answer. The request itself explicitly identifies merge authorization as a separate owner action.

Evidence: request §10; ADR 0003 warning and decisions 11, 15, 19, 22, 26 and 30; ADRs 0004–0007.

## 5. Agents ADR 0001, provisional: skill installation records

**Recommendation: APPROVE option C, recording exact installs for repository-backed skills and tracking canonical source for local-only skills.** The two categories represent two different sources of authority. A copied installation is a derived artifact; local-only source is the only authoritative copy.

The strongest opposing argument is that tracking every installed body provides a simple offline recovery story and snapshots disappearing upstream repositories. The hybrid policy deliberately does not provide that guarantee. Calling a lockfile a backup would conceal the trade-off.

**A-AG-01 — MUST:** A repository-backed record identifies the canonical source repository, resolved commit, skill subpath and digest of the installed content. The digest needs an explicit deterministic rule covering relative paths and bytes; hashing file contents alone does not identify a directory layout. If install transformation is permitted, record enough to reproduce and verify it rather than conflating source and installed digests.

**A-AG-02 — MUST:** Detect modifications against the recorded installed baseline before upgrade or reinstall. Refuse replacement until local edits are preserved in a verifiable checkpoint, committed source or equivalent durable record. Merely copying them to an unnamed temporary directory is not preservation. A clean reinstall can proceed without a new user prompt under existing authorization.

**A-AG-03 — SHOULD:** State the recovery limitation explicitly and allow an intentional durable mirror or artifact cache if offline recovery becomes a requirement. Such a cache is separate from the source-of-truth rule.

**Falsifying example:** An installed skill contains the only new instructions, its lockfile still identifies the previous version, and reinstall overwrites the edited directory. Matching the desired source commit does not prevent loss of those changes.

**Unanswered question:** What canonical digest algorithm and dirty-install behavior does `sync-agents` currently implement? The source was not supplied. The choice can be adopted now while implementation remains open.

Evidence: request §11; ledger's round-1 agents entries. The packet reports `footprint` as repository-backed; this review did not independently inspect its origin.

## 6. skill-revise-from-feedback ADR 0001, provisional: visibility

**Recommendation: APPROVE option A: private until the owner deliberately chooses to share it and the assumptions are documented.** A second user is not a technical readiness criterion and must not silently publish anything.

The strongest opposing argument is that publishing early may expose useful defects and gain collaborators. The owner can choose that trade-off intentionally after understanding what private conventions or material the repository contains. An automated second-user trigger does not supply that judgment.

**A-SK-01 — MUST:** Record this as the current visibility policy, not a promise to change visibility on a future event. Publication remains a separate owner-authorized action.

**A-SK-02 — SHOULD:** Document the operational assumptions and remove or replace private-only examples before any future public release. Record actual reviewed content at that point. Do not claim this review inspected the repository or established publication readiness.

**Falsifying example:** A second user appears while the instructions still depend on unexplained private tooling. The abandoned trigger would publish an unusable or unintended disclosure without resolving the stated concern.

**Unanswered question:** Which assumptions are currently undocumented? No skill-repository source is included in the packet, so that inventory is future work.

Evidence: request §12.

## 7. ADR 0012: three refusals

**Recommendation: APPROVE option A, with three explicitly scoped policies: no new gate type in the existing closed format; no automatic container closing; and no cross-repository view membership or publishing in v1.** Preserve the compiler's existing external-prerequisite observation capability.

The strongest opposing argument is that cross-repository projects would be more useful with a single combined roadmap. That is a legitimate future capability, but it needs separate authorization, identity and completeness rules. Adding it implicitly to v1 would reopen ADR 0005's home-repository publisher boundary.

**A-12-01 — MUST:** Correct ADR 0003 decision 26, whose assertion that v1 grants no cross-repository prerequisite observation contradicts the reduced request. Missing external prerequisites are unresolved input, not an absent edge.

**A-12-02 — MUST:** Keep the reasons separate. A new member of the closed task-type set needs an appropriate format version. Closing policy and rendering capability do not automatically require a new format. Do not extend the type-version argument to all three refusals.

**A-12-03 — MUST:** Reconcile “the view must say” when an external prerequisite cannot be read with the fail-closed rule. If the compile is incomplete, the run writes no generated view. It reports the unavailable prerequisite in its structured diagnostics and run result; it cannot also refresh the invalid view without an explicitly separate approved failure-status surface.

**Falsifying example:** An inaccessible external blocker is filtered out during gathering, so the local task appears Ready. That silently changes the dependency graph and violates both the refusal's scope and the complete-input rule.

**Unanswered question:** Can the proposed observation identity distinguish unreadable, not found and absent by design? The renderer must inherit that distinction from the compiler, not guess.

Evidence: request §13; ADR 0001 decisions 4 and 7; ADR 0003 decisions 18, 24 and 26; ADR 0005.

## 8. ADR 0013: migration, failure scope and column precedence

**Recommendation: ENHANCE option A by recording its three parts separately.** Approve the root/milestone/task topology and a previewed migration plan; approve global refusal for invalid or incomplete compilation with local presentation failures isolated where they do not compromise valid peers; approve the stated first-match column order only after making its domain explicit. Do not pretend that the unseen reference table has been reviewed.

The strongest opposing argument to global refusal is availability: one unrelated malformed issue could freeze every view. The packet gives no per-view completeness proof, so a narrower validity policy is presently ungrounded. Keep global refusal as the v1 rule and revisit only on observed operational burden with a concrete per-view validity design.

**A-13-01 — MUST:** School already has milestone containers #424–#429 according to ADR 0003's Context. The migration plan must inspect and reuse them where correct, account for every current task, and define any Unassigned row without treating #75's current direct-task shape as a valid root. “Create milestone containers” must not imply duplicating existing containers blindly.

**A-13-02 — MUST:** Previewing and approving the migration plan does not authorize frontmatter or body writes under ADR 0006's generated-update exemption. Enrollment, membership changes and migration edits retain the existing propose-then-apply boundary.

**A-13-03 — MUST:** Correct “each open task” in ADR 0003 decision 8. Done and Not planned are terminal categories, so the partition must apply to every selected task, including terminal tasks. The disclosed order is Done → Not planned → In review → Active → Parked → Blocked → Ready → Waiting; exactly one column must result, and counts must partition that same task set.

**A-13-04 — MUST:** Define and test the actual predicates using the compiler's authoritative status and frontier. The packet does not include `docs/views.md` and does not establish how simultaneous PR, parked and blocked observations are reduced. Confirming an order is not evidence that the hidden predicate table is correct. At minimum, include overlaps involving a closed task with an open PR, a task with both parked and active observations, and a blocked frontier member.

**A-13-05 — SHOULD:** Make failure observable through the run report and structured output. No timestamps in stable generated text is compatible with separate run-status freshness information. Withholding updates leaves an older view visible; fail-closed behavior alone does not make that stale content visibly stale. Do not claim it does.

**Falsifying examples:** Filtering out closed tasks before classification makes Done permanently empty. Creating new milestones for tasks already represented by #424–#429 can produce duplicate membership and double counts. Writing partial placeholders after an incomplete compile violates the approved fail-closed boundary.

**Unanswered questions:** What is the actual `docs/views.md` predicate table, how are unassigned tasks represented while #75 is invalid, and what current task membership would the migration change? Those require source or live evidence before implementation and migration can be certified.

Evidence: request §14; ADR 0003 Context and decisions 1, 2, 8, 18 and 29; ADR 0006.

## 9. Cross-cutting compatibility findings

The existing owner rulings remain the governing choices. Their implementation needs the following clarifications; none justifies restoring the body publisher or granting new trust to `github-actions[bot]`.

**A-G01 — MUST, ADRs 0006–0008:** A simultaneous input change and renderer/profile change must require the explicit upgrade run. ADR 0007's first row says to write if inputs changed, while its second row covers “only” a version change. Applying that literally would bypass the renderer-change exception in ADR 0006. Evaluate version approval independently of input movement. A test must cover all four combinations of input changed/unchanged and version changed/unchanged.

**A-G02 — MUST, ADR 0007:** A single digest over inputs, renderer and profile does not reveal which constituent changed. Preserve separately comparable input identity, renderer identity and profile identity, plus enough prior rendered-content identity to distinguish source changes from unexplained surface drift. The combined digest may remain the aggregate content address.

**A-G03 — MUST, ADR 0007:** Text divergence with unchanged input and version identities must be refused, but “this is a renderer fault” is an unsupported diagnosis. A different workflow or a person with access may have modified the designated generated comment. Say “unexplained divergence” until evidence identifies the cause.

**A-G04 — MUST, ADRs 0003 and 0007:** Separate preflight refusal from network transaction atomicity. If preflight guard validation fails, write zero targets. After writes begin, a later API error can leave earlier targets published; report per-target written/verified/refused/failed/unknown outcomes, reconcile unknown outcomes before retry, and never promise rollback or multi-comment atomicity without a mechanism. ADR 0003 acknowledges partial publication; ADR 0007's “never publishes part of a change” must not erase that truth.

**A-G05 — MUST, ADRs 0001, 0004 and 0005:** Narrow “comments are not compiler input” to “these designated generated comments are excluded from planning and completion evidence.” ADR 0001's accepted /3 policy permits trusted comments linking durable records as evidence of completion for some task types. A blanket assertion that comments never enter planning is therefore too broad. Do not add publisher trust merely to resolve the wording.

**A-G06 — SHOULD, ADRs 0004–0006:** State the ownership guarantee precisely: the publisher never updates issue bodies or human-authored comments, and the enrolled comment is a disposable generated surface. Its application code constrains writes; the broad `issues: write` permission itself is not a per-comment capability. Another workflow using the same author identity is not excluded merely by expected-author matching. Enrollment identity must include repository, parent issue, immutable comment ID and expected author, and publisher boundary tests must exercise wrong IDs, wrong parents and wrong repositories.

**A-G07 — MUST, ledger and evidence status:** The supplied ADR 0002 says “Status: Proposed,” with merge recording acceptance. This review cannot silently relabel it accepted. Treat its output rules as the supplied proposed contract unless acceptance evidence is retrieved. Likewise, the ledger's round-1 findings are preserved reports, not measurements made in this round.

These changes keep decisions, follow-up implementation and proof of completion distinct. The eight open choices can be substantially resolved now; live merge, migration and publication readiness must remain evidence-backed follow-up work.
