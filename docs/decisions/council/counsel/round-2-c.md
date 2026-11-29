# Round 2 counsel C: authority, evidence, and safe execution

This is independent advice from a spawned assistant, using the same model as the coordinator, on 2026-11-28. It reviews the nine immutable files extracted from packet `P514d27359e40`; the coordinator reports verifying every extracted file against its packet SHA-256. I read all nine files. I did not inspect other round 2 advice, run repository commands, inspect live pull requests, publish anything, or change the source packet. Round 1 is known only through its supplied ledger summary, not its raw responses.

**Overall recommendation: approve the proposed direction, with explicit amendments to the merge procedure, migration specification, and evidence boundaries.** The remaining eight choices do not justify another round of generic debate. Several implementation and recordkeeping obligations must remain visibly open.

## Evidence basis and limits

The sources are [the request](../source/decisions-request.md), [the existing ledger](../source/decisions-ledger.md), and ADRs [0001](../source/0001-rust-issue-dag-contract.md), [0002](../source/0002-parley-output-contract.md), [0003](../source/0003-milestone-and-roadmap-upkeep.md), [0004](../source/0004-views-live-in-a-generated-comment.md), [0005](../source/0005-publish-with-the-workflow-token.md), [0006](../source/0006-generated-writes-are-exempt-from-propose-then-apply.md), and [0007](../source/0007-the-bulk-write-guard-classifies-changes.md). References below name decisions and sections within this fixed packet, rather than asserting that the live repository still matches them.

The packet does not contain `AGENTS.md`, `docs/views.md`, the actual PR 147 triage report, the current PR heads, the proposed skill-lock implementation, or the School issue inventory. Claims about those are packet-reported. In particular, ADR 0002 says **Proposed** and says merge records acceptance; this packet does not prove that it was accepted. Preserve that status. The principles in its proposed output contract can be respected without inventing an acceptance event.

## Recommendation map

The following table answers every open question while separating the adopted policy from its eventual execution.

| Decision | Advice | Exact choice |
| --- | --- | --- |
| Taskalisk 0008 | APPROVE A; implementation requirements below | Build the approved immutable Rust source revision with locked dependencies and a controlled cache. |
| Taskalisk 0009 | APPROVE A for v1 | Native metadata may be shown as observation; no native milestone writes and no correspondence-based mismatch diagnostics. |
| Taskalisk 0010 | APPROVE A | Markdown board table, retaining the status-colored Mermaid dependency graph. |
| Taskalisk 0011 | ENHANCE A | Adopt the evidence-first merge procedure; do not treat this document as a current merge gate or as proof of permission to execute a merge. |
| Taskalisk 0012 | APPROVE A with three individually recorded subrulings | No new gate type, no automatic container closing, and no cross-repository view membership or publication in v1; preserve external prerequisite observation. |
| Taskalisk 0013 | ENHANCE A with three individually recorded subrulings | Approve migration in principle, global failure for invalid/incomplete compilation, and the listed column precedence; require precise migration and classification definitions. |
| agents 0001, provisional | APPROVE C | Repository-backed install records plus tracked canonical source for local-only skills, with a strict dirty-install preservation rule. |
| skill-revise-from-feedback 0001, provisional | APPROVE A | Keep private; publication requires readiness and a deliberate owner decision. |

*Table 1. Counsel C's recommendations. An approved direction does not mark implementation, publication, review, or merge work complete.*

The provisional cross-repository identifiers must be checked against each repository's actual ADR namespace before publication. Do not silently allocate a conflicting `0001`.

## C-01: decision 0008 — source of the sync executable

**Recommendation:** choose option A. It follows ADR 0001's source-build distribution policy and frozen Python boundary. A download-based release pipeline is unnecessary to settle this choice.

**Strongest opposing argument:** a verified release artifact gives a smaller installation surface and less build work in each consuming repository. A published, adequately verified binary could later be a better operational choice. That does not make waiting for an absent release process useful today.

**Unsupported assumptions:** the packet has no cold-build measurement, cache implementation, actual approved source revision, pinned toolchain, or verified workflow. A source SHA establishes which source is requested, not the provenance of a restored executable or bit-identical output.

**Falsifying example:** the workflow requests approved source revision R but restores a cache entry containing executable R′, or checks out a triggering PR's source and builds it in the job that carries write credentials. Logging R would not make either executable approved.

**MUST:** identify the immutable approved source revision independently of event-provided refs; use locked dependency resolution; record the build identity and cache identity; prevent a cache from a different source or trust context from satisfying the approved executable requirement. The implementation must make the write-capable phase consume only that approved executable. This is the practical enforcement of ADR 0006's approved-renderer boundary.

**SHOULD:** record toolchain/target and lockfile identity and measure one cold and one warm build. **DON'T:** describe this as a proven reproducible build or add a feature to the frozen Python implementation.

**Unanswered question:** which revision and toolchain will be approved for the first consumer? This is implementation configuration, not a reason to leave the source-build choice open.

## C-02: decision 0009 — native milestones

**Recommendation:** choose option A for v1. Displaying native metadata as observed is legitimate; diagnosing disagreement with a Taskalisk container requires a defined correspondence.

**Strongest opposing argument:** users may treat GitHub's milestone page as authoritative, so silent divergence is confusing. A future explicit mapping can address that; title matching would only conceal the missing contract.

**Unsupported assumptions:** the claimed one-milestone-per-issue limit is explicitly unverified in this packet. The decision does not require that limit. There is no approved mapping, cardinality policy, deletion/rename policy, or responsible authority for mirroring.

**Falsifying example:** a container and native milestone have the same title today, then one is renamed or a duplicate is created. A title-based mismatch diagnostic can report drift without any real relationship having existed.

**MUST:** distinguish observed native metadata from Taskalisk membership; emit neither writes nor mismatch findings derived from an invented mapping. Give any future mapping work an owner and concrete trigger, such as an actual requirement to reconcile a named native milestone with a named container.

**Tracking:** it is coherent to approve the explicit v1 exclusion now. If the ledger also records a separately deferred mapping decision or promises that work, it needs the council skill's durable tracking issue; a vague phrase such as “later” does not close the deferral. A prepared issue draft is not an existing issue.

**Unanswered question:** is future mapping actually committed work or merely an extension point? Record one of those honestly; do not use a deferral label and then omit its tracking obligations.

## C-03: decision 0010 — board representation

**Recommendation:** choose option A: a Markdown table for the board and the existing status-colored dependency graph. No graph is being discarded.

**Strongest opposing argument:** a kanban rendering better communicates parallel work and status at a glance. That could be preferable after a live rendering check, especially for small milestones. Shipping two representations immediately adds output and validation cost without answering a necessary v1 question.

**Unsupported assumptions:** neither the owner's Mermaid-version report nor any actual GitHub rendering has been checked here. The table's readability at the expected issue count is also unmeasured.

**Falsifying example:** a board classifies a task in both Ready and Blocked, or an unstable iteration order rewrites a table although the named inputs are unchanged. A simpler renderer alone does not prove a correct projection.

**MUST:** classify each included task once, use deterministic within-column ordering, and maintain the agreed degradation policy at the designated comment's size boundary. Keep totals traceable to unique task identities.

**SHOULD:** validate the retained graph on the actual destination as part of implementation. **COULD:** add kanban as a later renderer/view revision after a concrete readability and rendering check. **DON'T:** claim that Markdown requires no escaping or validation.

**Unanswered question:** what is the expected largest board? This can inform rendering tests without blocking the table choice.

## C-04: decision 0011 — merge procedure

**Recommendation:** enhance option A. Adopt the procedure, but do not convert packet-reported review history into a current merge gate.

**Strongest opposing argument:** PR 147 reportedly already has a successful triage, checks, approval, and no threads; requiring a second full review could waste effort. The answer is to recover and bind the existing evidence to the reviewed commit, then determine whether the present PR still has that basis. Another complete review is needed only if the required evidence is unavailable or no longer applies.

**Unsupported assumptions:** the actual triage receipt at `9c075d3` is absent. The packet's passing checks, approval, and no-thread claims are observations from a prior session, not current observations. The packet does not include the repository's gate instructions. Request section 10 explicitly still asks the owner to authorize merging PR 147.

**Falsifying example:** PR 147 changes after `9c075d3`; an agent posts “READY” copied from this request and merges the changed head. A historical verdict would have been laundered into evidence for unreviewed work.

**MUST:** recover the original triage result or rerun the necessary triage; retain its exact reviewed commit and evidence scope; verify current head and required gates before execution; record the result where the repository requires it. For PR 148, revise ADR 0003 and `docs/views.md` to the adopted comment-based contract before the focused review. Preserve the existing PR and review history.

**Authority:** the supplied ledger delegates the eight noncritical policy choices after counsel. That authorizes recording this route; it does not establish that missing execution authorization was supplied. The final ledger should say “procedure adopted; merge execution pending applicable authorization and current evidence,” unless the coordinator has separate, explicit session authority. Do not ask again if that separate authority already exists, but cite it accurately.

**DON'T:** invent a `READY` receipt, mark PR 147 merged, waive PR 148's review, or post a message to GitHub merely because the document requests one as future work.

**Unanswered question:** where is the original triage receipt, what is the current PR head, and what execution authority is present outside this packet? These block merge execution, not adoption of the procedure.

## C-05: decision 0012 — the three refusals

**Recommendation:** choose option A and record each subdecision separately: ordinary task edges express gates; container closure remains a person's acceptance; v1 view membership and publication remain inside the home repository.

**Strongest opposing argument:** explicit gate nodes, automatic closure, and cross-repository dashboards could reduce manual coordination. Those are plausible capabilities, but each needs a distinct contract. They are not a single all-or-nothing feature bundle.

**Unsupported assumptions:** the amount of extra modeling burden from ordinary gates has not been measured. The packet's proposed ADR 0003 decision 26 incorrectly excludes cross-repository prerequisite observation, while the newer request explicitly preserves it.

**Falsifying example:** a local task depends on an unreadable external prerequisite; the workflow drops the edge to keep its dashboard local and now renders the task Ready. It has converted missing evidence into readiness.

**MUST:** revise decision 26 so local view membership/publication does not disable external prerequisite observation. Preserve missing or inaccessible external prerequisites as incompleteness/findings; never silently discard them. Keep the current closed type set and preserve manual acceptance of container outcomes.

**SHOULD:** give the three subrulings distinct action identifiers so a future change can supersede one without reopening the other two. **DON'T:** assert that all three require a format bump; only the new value in the closed type set has that stated consequence.

**Unanswered question:** what exact existing diagnostic expresses an unavailable external prerequisite? Resolve that during reference and implementation revision; do not invent a successful read.

## C-06: decision 0013 — migration, failure scope, and precedence

**Recommendation:** enhance option A, with three independently recorded subrulings. Approve the architecture now while leaving concrete issue mutations and missing reference definitions open.

**Strongest opposing argument:** whole-run failure lets an unrelated malformed issue freeze useful views. This is a real availability cost. A smaller scope would be preferable if the compiler could prove complete dependency/membership closure for each affected view. This packet contains no such proof rule, so the narrow failure option is not currently specified.

**Unsupported assumptions:** the actual contents of school#75 and existing milestone containers were not supplied; the complete board predicate table in `docs/views.md` is also absent. The stated list of columns is known, but some exact predicates are not.

**Falsifying examples:** school#75 is still an invalid root while the document promises to show an Unassigned section in its generated ROADMAP; the run must instead fail under the global topology rule. Another example is a board that re-reads PR state on its own and overrides the compiler, creating a different meaning of Active or Blocked. A third is an invalid compile that writes a reassuring “zero work” view.

**MUST for migration:** retain school#75 as the intended root only after its children are valid milestone containers; inventory existing containers and reuse suitable ones rather than inventing duplicates. Prepare the exact proposed membership edits and a preview before applying them. Keep publication disabled for an invalid transitional root. Enrollment, body edits, membership edits, and pinning remain outside ADR 0006's automatic-write exemption. Moving membership does not authorize inventing dependency edges. Correct ADR 0003 decision 29's claim that an invalid unmigrated root can already publish the Unassigned table.

**MUST for failure scope:** write nothing on invalid/incomplete compilation or global root/topology failure. Distinguish a local designated-comment problem, which may refuse only that target, from a global bulk-guard refusal, which writes nothing. Validate all applicable targets before the first mutation. Post-mutation transport failures can still leave a partial publication; document and report that honestly. Do not call preflight validation a distributed transaction.

**MUST for precedence:** retain `Done > Not planned > In review > Active > Parked > Blocked > Ready > Waiting`, define the predicates in the revised reference, and derive them only from admitted compiler outputs and frontier information. Clarify the misleading phrase “each open task”: Done and Not planned must account for the relevant closed members too. Preserve the compiler's chosen profile semantics, even where a raw `.status` and an admitted PR would suggest different states.

**SHOULD:** provide a stable route from each generated snapshot to sync failure evidence. Refusing to update leaves old text visible; it does not automatically tell readers that the latest sync failed. This can be addressed outside the deterministic content digest, without introducing timestamp churn.

**Unanswered questions:** the exact School edit plan, the complete first-match predicates, and the local-versus-global diagnostic matrix are absent. The design direction is decidable; execution and verification are not complete.

## C-07: agents 0001 — skill installation tracking

**Recommendation:** choose option C. Canonical repository source plus a precise install record is a sensible fit for repository-backed skills; local-only skills require tracked canonical content somewhere.

**Strongest opposing argument:** checking in installed bodies makes a hub usable offline and preserves source even if a remote disappears. That is a real availability advantage. It can justify an explicit vendoring exception, but should not silently turn every installed copy into a second source of truth.

**Unsupported assumptions:** the packet establishes the reported origins of two installs, not whether their installed content is clean, committed, pushed, or recoverable. The statement “each skill is stored once” is an intended policy, not an observed property. A digest is not a backup or a promise that a remote commit remains reachable.

**Falsifying example:** an installed skill was edited locally after installation. The hub records the original upstream commit, then untracks or overwrites the installed directory. Those local changes existed only in the directory and are now lost, even though the lockfile is valid.

**MUST:** record repository, resolved immutable commit, skill path, and a defined installed-content digest. Before replacing or ceasing to track an installed body, compare its actual content with the recorded installed baseline. Preserve dirty content in a verified durable location, or refuse the destructive step; do not merely warn and continue. Reconcile source edits into the canonical repository or an explicit owned patch. Switch to the new record only after installation and verification succeed.

**SHOULD:** define whether executable bits, symlinks, generated files, and excluded local state enter the digest so different machines compare the same thing. **DON'T:** infer cleanliness from a matching repository URL, tag, or directory name.

**Unanswered question:** which current installs differ from their recorded source? That inventory is an implementation prerequisite, not a reason to reject the hybrid policy.

## C-08: skill-revise-from-feedback 0001 — visibility

**Recommendation:** choose option A: private now, with publication only when the owner chooses it and the relevant assumptions are documented.

**Strongest opposing argument:** public use could expose missing assumptions and improve the skill faster. That is a useful product argument, but the choice to expose the repository belongs to its owner, and a second user's existence supplies neither consent nor readiness.

**Unsupported assumptions:** this packet does not inspect the repository or establish what internal information it contains. It also does not establish that publication has been authorized. “Private now” is a policy ruling, not proof that a remote visibility setting has been checked or changed.

**Falsifying example:** the second user arrives while private assumptions or internal examples remain undocumented, and an automation publishes the repository because the trigger fired. The trigger does not test the stated requirement.

**MUST:** preserve private visibility; document dependencies, assumptions, and intended audience before any future publication; treat readiness and explicit owner choice as separate conditions. Keep an actual visibility change separate from approval of this policy.

**SHOULD:** define a small readiness checklist that follows the real repository content rather than inventing a generic bureaucracy. **DON'T:** create a drifting sanitized copy or automatically publish on an interest signal.

**Unanswered question:** what assumptions actually require documentation? The future publication owner can resolve that from the repository when sharing is wanted; privacy need not wait.

## C-09 through C-12: cross-cutting amendments

These findings apply to the implementation and recordkeeping surrounding the eight choices. They do not overturn the four owner decisions.

**C-09 — MUST, all decisions:** keep policy adoption, implementation, verification, and external execution as separate states. The existing sentence “No decision in this table is complete until its actions are done” obscures that distinction. A ruling can be recorded while implementation actions remain open; the council exercise itself cannot claim closure while required recordkeeping or unresolved deferrals remain.

**C-10 — MUST, 0006/0007:** any renderer/profile change needs the explicitly reviewed run, including a run where inputs also changed. The current 0007 table has an ambiguous mixed case: its first row says changed inputs write, while its second restricts only a version-only change. A simultaneous input and version change must not bypass 0006's renderer-upgrade boundary. This is an interpretation needed to implement the existing owner policy, not a new grant of authority.

**C-11 — MUST, 0004/0007/0013:** scope the all-or-nothing claim precisely. Guard rejection means no writes begin. Successful preflight does not guarantee every remote write later succeeds. Preserve per-target verified, refused, failed, and unknown outcomes; re-observe an unknown outcome before retry. Likewise, 0004's no-human-edit-loss claim is supported for issue bodies because the publisher does not write them. It should not be expanded into an unsupported platform guarantee that privileged actors cannot edit the generated comment.

**C-12 — MUST, ledger:** preserve source/ruling provenance and uncertainty. Do not mark round 1 quotations as newly verified conversations, ADR 0002 as accepted, source-reported PR observations as live, provisional cross-repository ADR identifiers as allocated, or a proposed GitHub issue as published. Record action owners, acceptance evidence, and blocking scope explicitly.

The valuable result of round 2 is a specific policy set with a credible execution ledger. A fully green ledger assembled from unobserved events would be worse than the present open one.
