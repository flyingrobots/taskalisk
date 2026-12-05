---
title: Taskalisk planning and execution boundary
summary: Separate deriving what must happen from advancing it, version each plan, and record why a plan was replaced.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#9
  - flyingrobots/taskalisk#10
  - flyingrobots/taskalisk#13
  - flyingrobots/taskalisk#14
  - flyingrobots/taskalisk#15
  - flyingrobots/taskalisk#193
  - flyingrobots/taskalisk#240
---

# RFC 0009 · Planning and execution boundary

**Editor's Edition — ENHANCE; approve as revised.** Preserve the TASKS/SLAPS split, but distinguish a plan's identity from its adoption history, and make failed refreshes and effect admission fail closed. This edition is ready for maintainer adoption; it does not itself approve any effect or change the repository's adopted status.

## Summary

Taskalisk compiles engineering intent into a plan and advances it against reality. Planning derives; execution coordinates; settlement judges. The historical T.A.S.K.S. + S.L.A.P.S. design (`flyingrobots/TASKS`, v8 `docs/formal-spec.md`) is conceptual prior art, not an implementation dependency. T.A.S.K.S. (Tasks Are Sequenced Key Steps) is the deterministic planning engine; S.L.A.P.S. (Sounds Like A Plan System) is the execution supervisor. Establish those boundaries inside Taskalisk now; do not revive the old implementation or require an extraction before shipping.

The plan is not a prophecy. It is a reproducible answer to a particular question against a particular basis. When facts, intent or policy change, the next answer may differ. Taskalisk records why, preserves the old answer, and reconciles work rather than improvising.

## Decision and design

| Boundary | Owns | Does not own |
| --- | --- | --- |
| Observation adapters | Capture authenticated GitHub, CI, release, claim and other facts, including failed reads | Interpret missing facts as success or grant authority |
| TASKS | Validate inputs, resolve prerequisites, derive frontier, rank, propose a batch, emit derivations and findings | Live reads during pure evaluation, external mutations, resource claims |
| SLAPS | Adopt plans, admit and supervise workers, manage waits, request fresh observations or replanning, reconcile pending effects | Rewrite intent, invent semantic edges, establish completion from execution status |
| Settlement (#263) | Evaluate approved obligations against applicable evidence and issue immutable judgments | Execute changes or grant publication authority by itself |
| Claim/lock/publisher authorities | Actual resource grants, fencing, protected external effects and read-back | Infer semantic readiness from ownership |

The live `plan` command may acquire observations and write local artifacts/receipts; its evaluation is pure over the captured inputs. The executor may request another evaluation, but it must use the same planning engine. Read-only planning remains free of GitHub writes. Repository mutations through `create`/`edit` and external effects through the trusted publisher remain separate authorized operations.

### Plan, evaluation, and adoption identity

Keep three identities distinct:

- `inv` identifies the normalized question and its inputs under the existing output contract.
- The evaluation-record digest and `artifact_hash` identify the recorded evaluation and semantic result according to the existing contract. If the record contains volatile metadata, add a versioned canonical semantic plan identity excluding that metadata; do not redefine historical hashes.
- An adoption record identifies the transition of a particular execution scope from a previously adopted plan to a new plan. Two scopes may adopt the same plan through different histories. A plan can have multiple historical predecessors without changing its semantic identity.

A plan lineage is a sequence of adoptions, not a mutable parent field on a canonical plan. Identical canonical inputs and evaluator version produce identical semantic plan identity and result; a new receipt or run ID alone need not change that identity. Record the exact evidence digests, planning profile, compiler semantics, and policy inputs. Preserve old readers and receipts.

| Adoption field | Requirement |
| --- | --- |
| `scope`, `adoption_id`, `sequence` | Stable scope identity, unique transition identity and monotonic generation within that scope |
| `plan`, `previous_adoption`, `previous_plan` | Canonical plan and evaluation reference; predecessor or explicit initial value |
| `causes[]` | Typed reasons: `initial`, `prerequisite_completed`, `settlement_changed`, `release_availability_changed`, `prerequisite_discovered`, `requirements_changed`, `policy_changed`, `operator_request`, or recorded observation refresh |
| `evidence[]`, `approval_refs[]` | Observation, approved edit, policy or request references; an observation is not an approval |
| `affected[]` | Re-evaluated active acquisitions, with `continue`, `hold`, `reconcile`, or `unknown` and a reason; unchanged work may be represented by an explicit scope/digest |

Adoption is serialized per execution scope with a generation check and durable read-back. A failed or unconfirmed adoption must not enable new admissions. On restart, recover the authoritative adoption and unresolved effects; do not guess from the latest receipt filename. Where the current authority cannot support this guarantee, keep the slice read-only. Durable identity is not itself a grant.

### When to replan

| Event | SLAPS response | TASKS response |
| --- | --- | --- |
| Resource contention, CI still running, ordinary retry | Wait, choose other eligible work, or safely suspend | No semantic graph edit |
| Worker crash, claim loss, lost acknowledgment | Stop protected effects, reconcile or recover through the authority | Refresh if relevant planning facts changed |
| Verification fails | Hold or repair according to policy; preserve evidence | Re-evaluate if satisfaction or applicability changes |
| Discovered prerequisite | Hold affected work; record a proposal | Compile the proposed delta; adopt only after the edit is approved and read back |
| Approved requirement, scope or edge change | Hold affected acquisitions | Recompile from the new approved intent |
| Settlement, capability availability or release changes | Recheck affected work | Recompute satisfaction and frontier; a contraction is valid |
| Legacy issue closes | Observe | Re-evaluate only under the explicit legacy closure profile; never call it verified settlement |
| Scheduling policy changes | Apply no unapproved policy | Recompute affected ranking/admission inputs under the new approved policy |

There are two different operations: re-evaluation against a new observation basis and revision of the intent graph. Neither implies the other. Replanning against existing approved intent does not require human approval merely because facts changed; editing requirements, edges, scope or policy does require the applicable approval.

### Discovered prerequisite protocol

1. Record the task, acquisition, plan identity, missing prerequisite hypothesis, evidence, and proposed consequence. Stop affected protected effects; keep the worktree and draft recoverable.
2. TASKS compiles the candidate delta in memory, checks trust, cycle freedom and consequences, and emits a proposed revision with its digest. Cross-repo capability delivery uses RFC 0010 and #230/#231 rather than pretending a closed producer is available.
3. Apply an authorized delta using the existing *Propose, then apply* procedure, with expected current body digests and authoritative read-back. A concurrent edit invalidates the proposal. Unknown write outcomes require reconciliation, not blind retries.
4. Capture a fresh basis and compile; publish the new adoption and reconcile affected admissions before any protected effect. Resume only when the original task is eligible and prior effects are reconciled.

A runtime hold is not an intent deferral. Use `.deferred` only for an approved planning decision, not for every transient wait or failure. Preserve claim authority and publication barriers when holding work.

### Stale plans and failed refreshes

Keep the last successful plan for diagnosis and recovery; never promote a failed plan. The last good plan is not a fallback authorization token. If required observations are unavailable, stop new admissions and protected effects within the affected scope until the current basis can be established. Unrelated scopes may continue only where their non-impact and fresh authority can be demonstrated; if impact is unknown, contain the entire affected authority scope. An isolated evidence-write failure need not kill safe local computation, but no protected effect or new admission may proceed without its required durable record. Do not release a claim on mere lease expiry if prior effects can still be in flight.

Before each protected setup, launch, publication, merge or release operation, validate current scope, adopted generation, approved body/contract, applicable satisfaction, claim acquisition, resource grant and destination authority (see #193 and #211). A fresh check is not atomic with a remote write: use the trusted publisher's fencing, expected-head/CAS where supported, and durable pending-effect reconciliation. Refuse an effect whose safety cannot be established with available primitives. A preflight check alone does not close a TOCTOU window.

## MUST / SHOULD / COULD / DON'T

### MUST

- Separate observation, pure evaluation, settlement, adoption and effect authority; use one evaluator for all readiness projections.
- Pin every dispatch, resume and protected operation to its adopted plan, contract and acquisition identity.
- Preserve lineage, causes, evidence references and affected admission decisions across restarts; stop new admissions when the record cannot be durably established.
- Hold affected work after a semantic change or loss of required knowledge; reconcile pending effects before resuming or handing off ownership.
- Archive retained plan/evidence references independently of rotating operational receipts (#262) before relying on historical lineage for audit or recovery.
- Keep legacy closure-derived semantics explicitly identified; adopt verified settlement only through a compatible versioned planning profile (#263).

### SHOULD

- Establish a typed replan-request and adoption API inside Taskalisk, with deterministic affected-cone calculation and a conservative full-scope fallback.
- Reuse compiler graph mechanics with Ambyte only after independently demonstrated interface equivalence; Echo retains its own admission/evaluation/settlement semantics.
- Show adoption deltas and runtime holds in Observatory (RFC 0017); expose explanations through RFC 0013.

### COULD

- Introduce a narrowly scoped `tasks-core` crate and a SLAPS supervisor abstraction after two real consumers demonstrate a stable common contract.
- Coalesce observation refreshes without losing their causal references or delaying urgent safety invalidations.

### DON'T

- Do not let a worker add prerequisites, rewrite an ADR, waive verification or mutate another repository merely because its plan was incomplete.
- Do not bake timestamps or adoption parentage into semantic plan equality, revive an abandoned engine wholesale, or create cross-domain semantics by analogy alone.
- Do not treat a successful plan, a valid receipt or a live process as sufficient effect authorization.

## Verification and rollout

| Fixture / acceptance boundary | Required result |
| --- | --- |
| Same canonical inputs evaluated in different runs | Same semantic plan ID/result; distinct execution receipt permitted |
| Two scopes adopt identical plan from different parents | Same plan ID; distinct, independently replayable adoption lineage |
| Two coordinators propose the same next generation | At most one authoritative adoption; loser reconciles |
| Prerequisite settles, then evidence becomes stale | New evaluation records promotion, then contraction, with causes |
| Worker reports missing prerequisite | Hold and proposal only; no graph write until approved; unrelated work continues only with fresh basis |
| Failed refresh, known affected scope | Last plan retained for display; no protected affected effects or new admission |
| Failed refresh, unknown impact | Contain the whole affected authority scope, not just the reported task |
| Changed issue body or authority between preflight and publish | Refusal or reconciled pending outcome; no unchecked publish |
| Lost adoption acknowledgment or crash between records | Read back authoritative generation; never launch twice from ambiguous state |
| Receipt rotation with retained lineage | Replay and verification still possible or explicit unavailable evidence finding |

First slice: #9/#10 emit and verify plan/admission identity in dry-run and lifecycle receipts, with no new authority. Second: durable scope adoption, re-evaluation and fail-closed reconciliation through #15/#193 and the trusted publisher; test crash and race cases. Third: approved graph deltas and targeted replan requests. Fourth: settlement/release profile integration. Each is independently mergeable; ship readers before switching profiles. Existing issue references and claim policies remain binding.

## Decisions formerly open

Runtime holds stay in execution; deliberate deferral is approved intent. A read-only operator replan needs a reason but no separate mutation approval. Retention is a referenced-evidence reachability problem, not a fixed run count: keep live/audit roots and archive the transitive closure before pruning, under explicit retention policy. Shared mechanics stay in Taskalisk until a second real consumer earns extraction. Authority transport and storage implementations may be separate ADRs; none may weaken these invariants.

## SENSEI WISDOM™

A plan is a theorem about a snapshot, not a lease on reality. Adoption is a witnessed decision; permission is a live, fenced capability. Keep those three things separate and a scheduler can change its mind without losing its integrity.

## COOL IDEAS™

- **Plan epochs and diff cones:** show exactly which assumptions invalidated which active acquisitions and which work was unaffected.
- **Replan storm detector:** flag repeated changes to the same prerequisite or requirement and propose a bounded investigation rather than thrashing the worker pool.
- **Plan time machine:** replay adoption history with causes and compare what was known at each decision with later evidence (RFC 0013/0017).
- **Domain-neutral conformance corpus:** compare graph traversal and frontier mechanics across Taskalisk and Ambyte without asserting equivalence of their evaluators.
