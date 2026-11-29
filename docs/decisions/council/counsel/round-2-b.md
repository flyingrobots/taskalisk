# Taskalisk council, round 2 — counsel B

Date: 2026-11-28. Reviewer: independently spawned assistant counsel B, using the same model as the lead assistant. This is advice, not an adopted ruling. I read all nine files extracted from packet `P514d27359e40`; the lead assistant verified each extraction against the packet's SHA-256. I did not inspect other reviewers' reports, live repositories, pull requests, `docs/views.md`, `AGENTS.md`, or the original round 1 responses. The round 1 evidence available here is its ledger summary. Repository-state claims below are packet reports, not current verification.

## Overall recommendation

Approve the narrow v1 direction. The substantive problem is ADR 0013: the packet asks for confirmation of a failure policy and board predicates that it does not fully contain, and its migration description promises a generated view that its own topology rule forbids. Approve the visible principles and repair those contradictions before the focused review of PR 148.

The table distinguishes advice on the decision from proof that its implementation or publication has happened.

| Decision | Advice | Exact choice |
| --- | --- | --- |
| Taskalisk 0008 | APPROVE with implementation requirements | Request decision 5 option A: build an approved immutable Rust revision with locked dependencies and cache by build identity. |
| Taskalisk 0009 | APPROVE | Request decision 6 option A: no native milestone writes or mismatch diagnostics in v1; observed native metadata is explicitly non-authoritative. |
| Taskalisk 0010 | APPROVE | Request decision 7 option A: Markdown board table, retaining the status-colored Mermaid dependency graph. |
| Taskalisk 0011 | ENHANCE, then APPROVE the process | Request decision 8 option A, narrowed to a review and merge procedure; the packet does not establish current readiness or owner authorization to execute either merge. |
| Taskalisk 0012 | APPROVE with scope clarification | Request decision 11 option A: no new gate type, no automatic container closure, no cross-repository membership or publishing for these views; preserve core cross-repository prerequisite observation. |
| Taskalisk 0013 | ENHANCE | Split the bundled confirmation: approve explicit migration and the visible column order; make the preflight failure boundary precise and remove the impossible pre-migration Unassigned promise. |
| agents 0001, provisional | APPROVE with a concrete dirty-install policy | Request decision 9 option C: lock records for repository-backed skills, tracked source for local-only skills; refuse destructive replacement of modified installs. |
| skill-revise-from-feedback 0001, provisional | APPROVE | Request decision 10 option A: retain private visibility; documented assumptions plus an explicit owner sharing decision are prerequisites for any future publication. |

_Table 1. Counsel B's recommendation for all eight open decisions. ENHANCE identifies an incomplete or overbroad formulation, not opposition to the underlying v1 direction._

The record should not turn an approved procedure into a claim that its gates passed. It should also not mark ADR 0002 accepted: its actual status line in this packet is Proposed, unlike ADR 0001 and ADRs 0004–0007.

## ADR 0008: build the sync tool from source

**Recommendation:** option A. This follows ADR 0001's frozen Python feature boundary and source-build distribution policy. Waiting for a new release distribution mechanism supplies no additional functionality now, while adding the writer to Python would reopen an accepted decision.

**Strongest opposing argument:** trusted release binaries would avoid compiling code in a job with publishing authority and could reduce build time and dependency exposure. That is a real operational advantage, but the packet provides no available release pipeline or measured build time. It does not justify holding this feature for one.

**Unsupported assumptions:** the workflow, binary source, dependency lock, toolchain and cache identity have not been supplied or inspected. A workflow pinned by SHA does not by itself prove that a separately installed binary is pinned to an approved commit. A cached executable is not trustworthy merely because it is a cache hit. `--locked` is not a proof of bit-for-bit reproducibility.

**Falsifying example:** the reusable workflow is pinned but its install step resolves a moving branch, or it restores an old executable under a broad cache key. The declared source identity and executable can then differ without any repository source change.

**MUST — B01:** bind the executable to a full approved source commit, dependency lock digest, selected toolchain, compilation target and relevant build features; record these in an appropriate run artifact or Parley record. Do not execute triggering pull-request code, build scripts, or substituted cached binaries in the publishing path. A cache miss builds from the approved source; a cache hit must match that build identity. This is an implementation acceptance condition, not evidence that the current workflow satisfies it.

**SHOULD — B02:** measure cold and warm build durations once the workflow exists. Keep release binary distribution as separately scoped follow-up rather than a prerequisite to this decision.

**Open question:** does the selected source commit already contain the approved renderer and writer boundary? The packet cannot answer that; the workflow implementation and review must.

## ADR 0009: native GitHub milestones

**Recommendation:** option A. `.children` determines view membership. Native milestone data may be displayed as an observed annotation, but it must not affect membership, readiness, ranking, counts or mismatch findings without an explicit mapping.

**Strongest opposing argument:** users can see different groupings on GitHub's native milestone pages and Taskalisk's views, and the absence of a diagnostic can confuse them. That is an interface cost. An undefined correspondence, however, cannot produce a defensible mismatch test.

**Unsupported assumptions:** the packet marks GitHub's one-milestone-per-issue limit unverified, and contains no mapping contract. The choice does not need either fact to be resolved: absence of a mapping is already enough to reject correspondence claims.

**Falsifying example:** a native milestone and container share a title today but are unrelated, or a title changes while identity remains stable. Title matching can invent or lose the alleged mismatch.

**MUST — B03:** say expressly that native milestone metadata is observational only. Add a fixture showing that altering native milestone data changes neither `.children` membership nor compiler planning results and emits no correspondence diagnostic.

**SHOULD — B04:** distinguish an approved v1 exclusion from a deferred design decision. If the ledger promises a later mapping design as DEFER, name an owner, observable trigger and tracking action. Otherwise the settled choice is simply option A for v1; a later mapping proposal reopens the capability under a successor decision.

**Open question:** what concrete user need will justify designing the correspondence? A request for trustworthy drift reporting is a useful trigger; a passing resemblance of titles is not.

## ADR 0010: the v1 board

**Recommendation:** option A. Ship the board as a Markdown table and retain the Mermaid dependency graph. The graph expresses dependency structure; the table expresses mutually exclusive status buckets. They serve different purposes.

**Strongest opposing argument:** a Kanban view may be easier to scan and closer to the desired presentation. That benefit is credible, but it is not evidence that the current destination supports the exact syntax, sizes, escaping and accessibility behavior required here.

**Unsupported assumptions:** the owner-reported Mermaid version has not been independently verified. The packet also does not include a rendered large board or the detailed escaping rules in `docs/views.md`.

**Falsifying example:** a board of real issue titles or a large node count renders poorly even though a tiny Kanban sample succeeds. Conversely, a real render could remove much of the reason to postpone Kanban; it still would not remove the need for output-size and escaping checks.

**MUST — B05:** preserve graph output, common classification semantics and exact identifier escaping when implementing the table. Adapt the size budget to the designated generated comment selected by ADR 0004, not the issue body described in the superseded ADR 0003 language.

**SHOULD — B06:** consider Kanban as an additional versioned view after a representative destination render is checked. Do not make it a second source of status classification or counts.

**Open question:** how many tasks can the normal School board contain before graceful degradation is needed? This is an implementation measurement, not a reason to keep the presentation choice open.

## ADR 0011: merge procedure for PRs 147 and 148

**Recommendation:** option A as a process. For PR 147, recover or rerun the triage evidence and associate the result with the commit actually being merged. For PR 148, resolve decisions, revise ADR 0003 and its reference page, then perform the required focused review on that revised artifact.

**Strongest opposing argument:** another review step delays work already described as ready, and PR 148 has a warning describing its stale sections. Neither a reported past result nor a warning proves that the current candidate satisfies its merge gate. Reviewing obsolete body-publishing text is also poor use of the reviewer.

**Unsupported assumptions:** current pull-request heads, checks, approvals, unresolved threads, applicable `AGENTS.md`, and merge authorization are absent. The packet reports a PR 147 triage at `9c075d3`; it does not contain the triage artifact itself. It expressly asks the owner for authorization to merge PR 147. The present document exercise should not silently fill that evidentiary gap.

**Falsifying example:** PR 147 has advanced after `9c075d3`, or the session's READY report applies to a different tree. Posting that old label without checking applicability would manufacture current readiness.

**MUST — B07:** make the ledger outcome “approve the merge procedure,” not “PR 147 is ready/merged.” Require the review artifact and candidate revision to match, or rerun the appropriate review; record whatever live gates are actually required before execution. Preserve the distinction between deciding the procedure, authorizing an external action and observing its completion.

**MUST — B08:** revise all superseded body-placement, trust, enrollment, budget and publication text before the focused review of PR 148. A warning banner does not resolve contradictory normative instructions. The reviewed artifact should also include the exact failure matrix and board predicates discussed under ADR 0013.

**Open question:** can the original triage report be recovered with its revision identity? If not, a fresh triage is the smallest reliable replacement. This review has not performed one.

## ADR 0012: gate type, container closure and repository scope

**Recommendation:** option A, with the cross-repository refusal confined precisely to this view feature.

**Strongest opposing argument:** a gate type is more immediately expressive, automatic closing reduces maintenance, and cross-repository views fit an ecosystem whose compiler already follows such dependencies. Each benefit is real. Each also introduces a separate contract: a closed type-set change, an acceptance authority, or cross-repository observation and publishing capabilities. They need not be bundled into v1.

**Unsupported assumptions:** the request says the view must disclose an unreadable external prerequisite, while the ADR says an incomplete compile writes nothing. Those are compatible only if disclosure can occur in the failed run's findings or receipt rather than in a newly published generated view.

**Falsifying example:** a local task depends on `other/repo#42`, the workflow cannot observe that issue, and it silently omits the edge. The local view can then call the task Ready even though its prerequisite is unknown. That is a semantic failure, not a harmless missing decoration.

**MUST — B09:** retain external prerequisites in the compiler's graph model and required observation set. When a prerequisite needed for the selected view cannot be observed, report an incomplete basis and refuse publication under the selected fail-closed policy. Never reinterpret unreadable as absent, satisfied, or excluded. The existing comment can remain unchanged; failure diagnostics must state what prevented refresh.

**MUST — B10:** ordinary gate tasks use existing supported task types and ordinary `.blocked_by` edges. Do not make containers blockers or allow `.blocked_by: []` on a container: ADR 0001 specifically preserves the prohibition on the key's presence. Completion policy follows the existing type, and a generated count never supplies human acceptance of a milestone outcome.

**MUST — B11:** revise ADR 0003 decision 26, which currently says v1 grants none of cross-repository membership, prerequisite observation or writes. That is broader than the corrected request and would wrongly remove the compiler capability. State separately: same-repository view membership; same-repository publishing; existing prerequisite observation preserved subject to available authorized access and completeness.

**Open question:** what constitutes the complete prerequisite observation set for a selected root under the active profile? The compiler, not a second ad hoc renderer traversal, should answer it.

## ADR 0013: migration, fail-closed scope and board precedence

**Recommendation:** ENHANCE rather than approve “all three as the ADR states them.” These are three separable choices. The supplied text supports a precise migration policy and label precedence, but not blanket acceptance of unseen predicates or an ambiguous failure matrix.

### Migration of school#75

Approve the explicit migration to root → milestone containers → tasks. Keep `.children` as the only membership source. The migration must be a reviewed issue-body change, because ADR 0006 expressly excludes membership edits and enrollment from the regeneration exemption.

**Strongest opposing argument:** school#75 already works as a hand-maintained flat roadmap, so adding an intermediate layer costs maintenance. The existing hierarchy is nevertheless the adopted view contract; silently accepting a different root shape would add an undocumented second interpretation.

**MUST — B12:** remove or rewrite ADR 0003 decision 29's sentence promising an Unassigned ROADMAP before migration. A root listing tasks directly violates decision 1 and therefore cannot produce a valid generated ROADMAP under decision 18. Until the migration validates, synchronization must refuse that root; the existing manual content remains existing content, not a fresh conforming view.

**MUST — B13:** review a before/after membership manifest identifying every task exactly once, preserving issue identities, prerequisites and human text. Update the declared root only when the resulting topology is valid. Creating milestone containers and linking the generated comments are distinct authorized mutations, not a side effect of view regeneration.

**SHOULD — B14:** define the scope of the one-milestone membership rule. It should be a projection rule over the selected root's milestone set, not a new universal prohibition on Taskalisk container membership. An unrelated container elsewhere must not silently change the core DAG's validity. If an Unassigned category is retained for a valid root, define its task discovery universe and completeness instead of deriving “unassigned” from a traversal that discovers only assigned tasks.

### Failure scope

Approve whole-run refusal for invalid or incomplete compile, missing or duplicate root, invalid selected topology, or any publication-guard refusal. Do not approve the request's unspecified “local finding skips only affected views” formulation until it has an explicit matrix distinguishing semantic incompleteness, safety refusals, isolated presentation failure and transport outcomes.

**Strongest opposing argument:** one defective target can freeze healthy views. That is a legitimate availability cost. Narrowing failures safely requires proving which outputs remain supported and honestly labeling partial publication; “local” is not enough of a contract.

**MUST — B15:** define preflight failure behavior before mutation. My conservative v1 choice is zero writes if any intended target fails its enrollment, identity, supported-version, rendering or budget preflight. This avoids introducing an unreviewed per-view validity model and is consistent with ADR 0007's whole-change-set guard. If the owner prefers local rendering failures to permit other targets, record that explicitly with exact categories; never allow this to override an invalid/incomplete compile or a guard refusal.

**MUST — B16:** distinguish all-or-none preflight policy from transactionality. Once writes begin, a network or API failure can leave a partially published run, which must be reported per target. Do not claim atomic multi-comment publication or hide “outcome unknown.” ADR 0004 retains per-target outcomes; ADR 0007 forbids publishing after its guard refuses.

**MUST — B17:** remove the argument that whole-run failure itself makes stale views visibly stale. With zero writes, existing comments remain visible exactly as they were. Report refresh failure in the run's diagnostics and receipt and expose an intelligible status path; distinguish the last successfully published observation from current truth. This does not require putting timestamps into deterministic view digests or altering the adopted no-timestamp policy.

### Board precedence

Approve the visible first-match order: Done → Not planned → In review → Active → Parked → Blocked → Ready → Waiting. It must classify canonical compiler results under their named profile, and a member must contribute to exactly one bucket. Closed members are in the board domain too; ADR 0003's “each open task” wording is inconsistent with Done and Not planned buckets.

**Strongest opposing argument:** prioritizing Active or In review over Parked or Blocked may hide a hold. That might be a real product problem, but the renderer cannot repair it by secretly reinterpreting raw frontmatter or pull requests. If current activity and dispatch eligibility must both be shown, expose them as separate reported facts, or make a separately versioned compiler/profile change.

**MUST — B18:** supply and review the actual predicate table in `docs/views.md`, which is absent from this packet. The chosen order alone does not establish what Done, Not planned, Parked or Waiting mean. Require terminal-state versus pull-request overlap, active-plus-hold, blocked-in-frontier, missing-observation, and empty-milestone cases. Counts must partition the declared member set; Not planned must never inflate completed work.

**MUST — B19:** preserve active profile semantics. ADR 0003 reports S2 pull-request override behavior; ADR 0001 describes later `/3` hold policy and a separately proposed completion-evidence edge rule. A view must neither implement `/3` early nor treat the proposed completion rule as accepted. Classify compiler status and frontier without a second pull-request interpretation.

**Unanswered questions:** the exact predicate table, current failure categories, and full meaning of Unassigned cannot be recovered from the supplied files. These are concrete missing artifacts, not grounds to reopen the broad v1 direction.

## Agents 0001: installed skill tracking

**Recommendation:** option C, with abort-on-dirty replacement as the safest default. Repository-backed skills have an installation record; local-only skills retain tracked source. A lock is identity evidence, not retention of the source bytes.

**Strongest opposing argument:** tracking installed bodies is more self-contained and continues to work after the upstream disappears. That resilience is real. It does not require presenting duplicated installed trees as the canonical editable source of every repository-backed skill; backup or source mirroring can be a separate concern.

**Unsupported assumptions:** no installation tool, lock schema, digest definition, restore behavior or handling of generated files/symlinks was supplied. “Preserve before replacing” is not sufficiently precise to guarantee preservation.

**Falsifying example:** an installed file contains the only local fix, an upgrade rewrites it, and the tool records the old commit but saves no recoverable modified bytes. The commit identity cannot recover the local modification.

**MUST — B20:** record repository, full resolved commit, skill path and content digest with a defined content boundary. Detect a dirty installed tree before replacement and stop without mutation unless a documented operation first preserves those bytes and permits recovery. A failed fetch or validation must leave the current installation usable. Never infer successful preservation from a lock entry alone.

**SHOULD — B21:** document whether local edits should be promoted to their source repository or converted into an explicitly managed local-only skill. Verify ADR numbering in `flyingrobots/agents` before converting the provisional number into a repository claim.

**Open question:** what files constitute the installed content digest, including modes and symlinks? This must be defined in implementation before lock verification can be an acceptance test.

## Skill visibility 0001: skill-revise-from-feedback

**Recommendation:** option A. Retain private visibility now. Future publication requires the owner's explicit sharing decision and documentation of the internal assumptions needed to use the skill.

**Strongest opposing argument:** public users could improve the skill and supply useful feedback sooner. That upside does not establish that the current content is intended for public disclosure or understandable independently.

**Unsupported assumptions:** I have not seen this repository, its history, current visibility, license or assumptions. This recommendation is about policy; it is not an attestation of current settings or readiness.

**Falsifying example:** a second user arrives but the skill still embeds undocumented internal conventions. Conversely, the owner may choose to publish a documented, suitable skill before any second user exists. Headcount tests neither condition.

**MUST — B22:** record “retain private” as the current decision, not a scheduled future visibility change. Documentation alone must not trigger publication automatically; the owner chooses the audience. Preserve the provisional ADR identity until the repository's numbering is inspected.

**Open question:** which assumptions need to be made explicit for an external user? That can be enumerated during preparation for a future sharing decision; it need not delay retaining privacy.

## Recordkeeping and compatibility findings

The ledger is close to useful, but its states should distinguish a ruling from work required to make an implementation conform. The following findings apply across the decisions.

**MUST — B23:** preserve the four owner-approved rulings and the exact round 1 summary without claiming to possess its raw counsel responses. Any correction to a currently accepted guarantee should be a linked clarification or successor decision, not a rewritten historical quote. The sentence “No decision in this table is complete until its actions are done” conflates settled choices with implementation completion; separate those states.

**MUST — B24:** retain ADR 0002's actual Proposed status and ADR 0001's explicitly Proposed edge-completion rule. The task description's shorthand “accepted ADRs 0001–0002” is not evidence that the source status changed. A frozen packet review must not upgrade either silently.

**SHOULD — B25:** assign owners, acceptance criteria and evidence status to each action. Actions such as checking PR readiness, migrating school#75, updating `AGENTS.md`, measuring the target inventory and editing other repositories remain unperformed by this counsel. The design report can be complete while implementation remains open, but recordkeeping and any expressly deferred decisions still need the closure treatment required by the chosen council process.

The strongest result here is a narrowed, explicit contract: one input model, one set of classifier semantics, one approved publishing surface, and evidence that names exactly which part was observed. The remaining work is predominantly specification repair and implementation verification, with ADR 0013 requiring real wording changes before PR 148's focused review.
