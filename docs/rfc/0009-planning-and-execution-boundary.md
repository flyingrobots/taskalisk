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

## Contents

This RFC is long, so it opens with signposts: the contents below, a topic map, and an executive summary that states the conclusion before the detail.

- [Topic map](#topic-map)
- [Executive summary](#executive-summary)
- [Decision and design](#decision-and-design)
- [MUST / SHOULD / COULD / DON'T](#must--should--could--dont)
- [Verification and rollout](#verification-and-rollout)
- [Decisions formerly open](#decisions-formerly-open)
- [SENSEI WISDOM™](#sensei-wisdom)
- [COOL IDEAS™](#cool-ideas)
- [Appendix A. Glossary](#appendix-a-glossary)
- [Appendix B. Prior art](#appendix-b-prior-art)

Read the executive summary first; every later section can be read on its own.

## Topic map

The RFC has five branches: who owns what at the boundary, how plans and adoptions are identified, when to replan, how failures stay closed, and how the work ships. Figure 1 shows them.

```mermaid
mindmap
  root((RFC 0009 planning and execution boundary))
    Boundaries
      Observation adapters
      TASKS evaluation
      SLAPS execution
      Settlement
      Claim, lock and publisher authorities
    Identity
      Question identity inv
      Semantic plan identity
      Adoption lineage per scope
    Replanning
      Re-evaluation on a new basis
      Revision of approved intent
      Discovered prerequisite protocol
    Failing closed
      Stale plans
      Failed refreshes
      Protected effect admission
    Rollout
      Four independently mergeable slices
```

_Figure 1. The topics this RFC covers. Identity and failing closed are the two places this edition strengthens the original TASKS/SLAPS split._

Each branch has its own section below.

## Executive summary

Taskalisk should keep planning pure, keep execution the only side with effects, and record every change of plan as an adoption with its causes. The two paragraphs below are the maintainer's summary of that decision.

Taskalisk compiles engineering intent into a plan and advances it against reality. Planning derives; execution coordinates; settlement judges. The historical T.A.S.K.S. + S.L.A.P.S. design (`flyingrobots/TASKS`, v8 `docs/formal-spec.md`) is conceptual prior art, not an implementation dependency. T.A.S.K.S. (Tasks Are Sequenced Key Steps) is the deterministic planning engine; S.L.A.P.S. (Sounds Like A Plan System) is the execution supervisor. Establish those boundaries inside Taskalisk now; do not revive the old implementation or require an extraction before shipping.

The plan is not a prophecy. It is a reproducible answer to a particular question against a particular basis. When facts, intent or policy change, the next answer may differ. Taskalisk records why, preserves the old answer, and reconciles work rather than improvising.

The rest of the RFC specifies the boundary, the identities, the replanning rules and the rollout that make this hold.

## Decision and design

Five owners share the work, and each has a hard limit on what it may do. Table 1 lists them, and Figure 2 shows how information and authority flow between them.

| Boundary | Owns | Does not own |
| --- | --- | --- |
| Observation adapters | Capture authenticated GitHub, CI, release, claim and other facts, including failed reads | Interpret missing facts as success or grant authority |
| TASKS | Validate inputs, resolve prerequisites, derive frontier, rank, propose a batch, emit derivations and findings | Live reads during pure evaluation, external mutations, resource claims |
| SLAPS | Adopt plans, admit and supervise workers, manage waits, request fresh observations or replanning, reconcile pending effects | Rewrite intent, invent semantic edges, establish completion from execution status |
| Settlement (#263) | Evaluate approved obligations against applicable evidence and issue immutable judgments | Execute changes or grant publication authority by itself |
| Claim/lock/publisher authorities | Actual resource grants, fencing, protected external effects and read-back | Infer semantic readiness from ownership |

_Table 1. The five owners at the boundary. Each column of "does not own" is what keeps a component from quietly taking another's authority._

```mermaid
flowchart LR
  OBS["Observation adapters<br/>capture facts and failed reads"] --> TASKS["TASKS<br/>pure evaluation over captured inputs"]
  SET["Settlement<br/>immutable judgments"] --> TASKS
  TASKS --> PLAN["Plan<br/>semantic identity and result"]
  PLAN --> ADOPT["SLAPS adoption<br/>one record per execution scope"]
  ADOPT --> ADMIT["SLAPS admission and supervision"]
  ADMIT --> AUTH["Claim, lock and publisher authorities<br/>fenced protected effects"]
  ADMIT -. "replan request with causes" .-> TASKS
```

_Figure 2. Conceptual flow across the boundary, simplified: real runs interleave these steps. Authority to change the world appears only at the right-hand end, after adoption and admission._

The live `plan` command may acquire observations and write local artifacts/receipts; its evaluation is pure over the captured inputs. The executor may request another evaluation, but it must use the same planning engine. Read-only planning remains free of GitHub writes. Repository mutations through `create`/`edit` and external effects through the trusted publisher remain separate authorized operations.

The subsections below define the identities, the replanning rules, the discovered-prerequisite protocol and the fail-closed rules that hold this boundary in place.

### Plan, evaluation, and adoption identity

Three identities must stay distinct, because conflating them either breaks reproducibility or loses history. The maintainer's rule follows.

Keep three identities distinct:

- `inv` identifies the normalized question and its inputs under the existing output contract.
- The evaluation-record digest and `artifact_hash` identify the recorded evaluation and semantic result according to the existing contract. If the record contains volatile metadata, add a versioned canonical semantic plan identity excluding that metadata; do not redefine historical hashes.
- An adoption record identifies the transition of a particular execution scope from a previously adopted plan to a new plan. Two scopes may adopt the same plan through different histories. A plan can have multiple historical predecessors without changing its semantic identity.

A plan lineage is a sequence of adoptions, not a mutable parent field on a canonical plan. Identical canonical inputs and evaluator version produce identical semantic plan identity and result; a new receipt or run ID alone need not change that identity. Record the exact evidence digests, planning profile, compiler semantics, and policy inputs. Preserve old readers and receipts.

Table 2 lists the fields an adoption record carries.

| Adoption field | Requirement |
| --- | --- |
| `scope`, `adoption_id`, `sequence` | Stable scope identity, unique transition identity and monotonic generation within that scope |
| `plan`, `previous_adoption`, `previous_plan` | Canonical plan and evaluation reference; predecessor or explicit initial value |
| `causes[]` | Typed reasons: `initial`, `prerequisite_completed`, `settlement_changed`, `release_availability_changed`, `prerequisite_discovered`, `requirements_changed`, `policy_changed`, `operator_request`, or recorded observation refresh |
| `evidence[]`, `approval_refs[]` | Observation, approved edit, policy or request references; an observation is not an approval |
| `affected[]` | Re-evaluated active acquisitions, with `continue`, `hold`, `reconcile`, or `unknown` and a reason; unchanged work may be represented by an explicit scope/digest |

_Table 2. The fields of an adoption record. Every field is a reference or a typed value, so lineage can be replayed without trusting free text._

Adoption is serialized per execution scope with a generation check and durable read-back. A failed or unconfirmed adoption must not enable new admissions. On restart, recover the authoritative adoption and unresolved effects; do not guess from the latest receipt filename. Where the current authority cannot support this guarantee, keep the slice read-only. Durable identity is not itself a grant.

Figure 3 shows the life of one adoption under these rules.

```mermaid
stateDiagram-v2
  [*] --> Candidate: plan evaluated for a scope
  Candidate --> Adopted: generation check and durable read-back succeed
  Candidate --> Refused: generation conflict
  Candidate --> Unconfirmed: write outcome unknown
  Unconfirmed --> Adopted: authoritative read-back finds it
  Unconfirmed --> Refused: authoritative read-back does not
  Adopted --> Superseded: a later adoption in the same scope
  Refused --> [*]
  Superseded --> [*]
```

_Figure 3. Conceptual lifecycle of one adoption. Only the Adopted state may enable new admissions; Unconfirmed is resolved by reading back the authoritative generation, never by guessing._

A plan's semantic identity stays fixed while its adoptions record how each execution scope came to follow it.

### When to replan

Most runtime events change when work can happen, not what must happen. Table 3 sorts the events by which side responds and how.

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

_Table 3. Runtime events and each side's response. Only a change to facts, approved intent or approved policy reaches TASKS; everything else stays in execution._

There are two different operations: re-evaluation against a new observation basis and revision of the intent graph. Neither implies the other. Replanning against existing approved intent does not require human approval merely because facts changed; editing requirements, edges, scope or policy does require the applicable approval.

Re-evaluation follows the facts freely; revision of intent always waits for approval.

### Discovered prerequisite protocol

When a worker finds that its task needs something the graph does not record, it must not improvise. The four steps below hold the work, propose the change, apply it only with approval, and resume on a fresh basis; Figure 4 shows them as a sequence.

1. Record the task, acquisition, plan identity, missing prerequisite hypothesis, evidence, and proposed consequence. Stop affected protected effects; keep the worktree and draft recoverable.
2. TASKS compiles the candidate delta in memory, checks trust, cycle freedom and consequences, and emits a proposed revision with its digest. Cross-repo capability delivery uses RFC 0010 and #230/#231 rather than pretending a closed producer is available.
3. Apply an authorized delta using the existing *Propose, then apply* procedure, with a pre-write reread against the expected body digest and authoritative read-back. A concurrent edit detected before the `PATCH` invalidates the proposal; because GitHub issue updates are unconditional (threat model T13), an edit arriving between the final reread and the `PATCH` can still be overwritten and is only detected on a subsequent read-back or plan rather than prevented. Unknown write outcomes require reconciliation, not blind retries.
4. Capture a fresh basis and compile; publish the new adoption and reconcile affected admissions before any protected effect. Resume only when the original task is eligible and prior effects are reconciled.

```mermaid
sequenceDiagram
  participant W as Worker
  participant S as SLAPS
  participant T as TASKS
  participant A as Approver
  participant G as GitHub
  W->>S: Report the missing prerequisite with evidence
  S->>S: Hold affected work and stop protected effects
  S->>T: Request a candidate delta
  T-->>S: Proposed revision and its digest
  S->>A: Propose the edit under Propose, then apply
  A-->>S: Approval
  S->>G: Apply the edit against the expected body digest
  G-->>S: Authoritative read-back
  S->>T: Compile on a fresh basis
  T-->>S: New plan
  S->>S: Publish the adoption and reconcile admissions
  S-->>W: Resume once the task is eligible and effects are reconciled
```

_Figure 4. The discovered-prerequisite protocol as a sequence (conceptual; a refused approval or a concurrent edit detected before the PATCH ends it early). No graph write happens before approval, and no work resumes before reconciliation._

A runtime hold is not an intent deferral. Use `.deferred` only for an approved planning decision, not for every transient wait or failure. Preserve claim authority and publication barriers when holding work.

A missing prerequisite becomes an approved edge, never a worker's private workaround.

### Stale plans and failed refreshes

A stale or failed plan must never become permission to act. The two paragraphs below state how Taskalisk contains the affected scope and what it checks before every protected effect.

Keep the last successful plan for diagnosis and recovery; never promote a failed plan. The last good plan is not a fallback authorization token. If required observations are unavailable, stop new admissions and protected effects within the affected scope until the current basis can be established. Unrelated scopes may continue only where their non-impact and fresh authority can be demonstrated; if impact is unknown, contain the entire affected authority scope. An isolated evidence-write failure need not kill safe local computation, but no protected effect or new admission may proceed without its required durable record. Do not release a claim on mere lease expiry if prior effects can still be in flight.

Before each protected setup, launch, publication, merge or release operation, validate current scope, adopted generation, approved body/contract, applicable satisfaction, claim acquisition, resource grant and destination authority (see #193 and #211). A fresh check is not atomic with a remote write: use the trusted publisher's fencing, expected-head/CAS where supported, and durable pending-effect reconciliation. Refuse an effect whose safety cannot be established with available primitives. A preflight check alone does not close a TOCTOU window.

When the basis is uncertain, Taskalisk contains the scope and refuses the effect rather than acting on an old answer.

## MUST / SHOULD / COULD / DON'T

The maintainer's normative rules for this boundary follow, grouped by strength. They are the requirements a conforming implementation is checked against.

### MUST

These rules are mandatory for every slice.

- Separate observation, pure evaluation, settlement, adoption and effect authority; use one evaluator for all readiness projections.
- Pin every dispatch, resume and protected operation to its adopted plan, contract and acquisition identity.
- Preserve lineage, causes, evidence references and affected admission decisions across restarts; stop new admissions when the record cannot be durably established.
- Hold affected work after a semantic change or loss of required knowledge; reconcile pending effects before resuming or handing off ownership.
- Archive retained plan/evidence references independently of rotating operational receipts (#262) before relying on historical lineage for audit or recovery.
- Keep legacy closure-derived semantics explicitly identified; adopt verified settlement only through a compatible versioned planning profile (#263).

An implementation that breaks any of these is not a conforming one.

### SHOULD

These rules are expected unless a recorded reason says otherwise.

- Establish a typed replan-request and adoption API inside Taskalisk, with deterministic affected-cone calculation and a conservative full-scope fallback.
- Reuse compiler graph mechanics with Ambyte only after independently demonstrated interface equivalence; Echo retains its own admission/evaluation/settlement semantics.
- Show adoption deltas and runtime holds in Observatory (RFC 0017); expose explanations through RFC 0013.

Departing from one of these needs a written reason.

### COULD

These are permitted options, not obligations.

- Introduce a narrowly scoped `tasks-core` crate and a SLAPS supervisor abstraction after two real consumers demonstrate a stable common contract.
- Coalesce observation refreshes without losing their causal references or delaying urgent safety invalidations.

Either may be taken up once its precondition holds.

### DON'T

These are prohibited.

- Do not let a worker add prerequisites, rewrite an ADR, waive verification or mutate another repository merely because its plan was incomplete.
- Do not bake timestamps or adoption parentage into semantic plan equality, revive an abandoned engine wholesale, or create cross-domain semantics by analogy alone.
- Do not treat a successful plan, a valid receipt or a live process as sufficient effect authorization.

Each prohibition closes a route by which execution could quietly take planning's authority, or the reverse.

## Verification and rollout

Each acceptance boundary below is a fixture with a required result, and the work ships in four independently mergeable slices. Table 4 lists the cases.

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

_Table 4. Acceptance fixtures and their required results. Half of the cases are failures and races, because the boundary's value is in how it fails._

First slice: #9/#10 emit and verify plan/admission identity in dry-run and lifecycle receipts, with no new authority. Second: durable scope adoption, re-evaluation and fail-closed reconciliation through #15/#193 and the trusted publisher; test crash and race cases. Third: approved graph deltas and targeted replan requests. Fourth: settlement/release profile integration. Each is independently mergeable; ship readers before switching profiles. Existing issue references and claim policies remain binding.

The first slice adds identity without authority, so it can merge before any of the harder slices.

## Decisions formerly open

The draft's open questions are now settled. The maintainer's rulings follow.

Runtime holds stay in execution; deliberate deferral is approved intent. A read-only operator replan needs a reason but no separate mutation approval. Retention is a referenced-evidence reachability problem, not a fixed run count: keep live/audit roots and archive the transitive closure before pruning, under explicit retention policy. Shared mechanics stay in Taskalisk until a second real consumer earns extraction. Authority transport and storage implementations may be separate ADRs; none may weaken these invariants.

No question from the earlier draft remains open.

## SENSEI WISDOM™

The maintainer's one-paragraph statement of the principle behind this RFC follows.

A plan is a theorem about a snapshot, not a lease on reality. Adoption is a witnessed decision; permission is a live, fenced capability. Keep those three things separate and a scheduler can change its mind without losing its integrity.

The rest of this RFC is the machinery that keeps those three things apart.

## COOL IDEAS™

Four ideas build on this boundary but are not part of it. Table 5 lists them.

| Idea | What it would do |
| --- | --- |
| **Plan epochs and diff cones** | Show exactly which assumptions invalidated which active acquisitions and which work was unaffected. |
| **Replan storm detector** | Flag repeated changes to the same prerequisite or requirement and propose a bounded investigation rather than thrashing the worker pool. |
| **Plan time machine** | Replay adoption history with causes and compare what was known at each decision with later evidence (RFC 0013/0017). |
| **Domain-neutral conformance corpus** | Compare graph traversal and frontier mechanics across Taskalisk and Ambyte without asserting equivalence of their evaluators. |

_Table 5. Ideas that build on adoption lineage. Each depends on the identities this RFC introduces and none is required for it._

Each idea is a candidate for its own issue once the second slice ships.

## Appendix A. Glossary

The terms below are used with a specific meaning in this RFC. Table 6 defines them.

| Term | Meaning |
| --- | --- |
| TASKS | T.A.S.K.S. (Tasks Are Sequenced Key Steps): the deterministic planning engine inside Taskalisk. |
| SLAPS | S.L.A.P.S. (Sounds Like A Plan System): the execution supervisor inside Taskalisk. |
| `inv` | The identity of the normalized question and its inputs, under the existing output contract. |
| `artifact_hash` | With the evaluation-record digest, the identity of a recorded evaluation and its semantic result. |
| Semantic plan identity | The identity of a plan's meaning, excluding volatile metadata such as run IDs and timestamps. |
| Adoption | The recorded transition of one execution scope from a previously adopted plan to a new plan. |
| Execution scope | The unit within which adoptions are serialized and generations increase. |
| Basis | The set of observations a plan was evaluated against. |
| Protected effect | An operation that changes the world: setup, launch, publication, merge or release. |
| Runtime hold | A pause decided by execution; distinct from `.deferred`, which is approved planning intent. |

_Table 6. Terms with a specific meaning in this RFC. Identity, adoption and basis are the three that the rest of the design depends on._

These definitions apply throughout the RFC.

## Appendix B. Prior art

This RFC builds on one earlier design and several existing Taskalisk documents. Table 7 says what it takes from each and what it does differently.

| Source | What it contributes | What this RFC does differently |
| --- | --- | --- |
| T.A.S.K.S. + S.L.A.P.S. v8.0 specification (`flyingrobots/TASKS`, `docs/formal-spec.md`) | The split between a deterministic planner and an execution supervisor | Treats it as conceptual prior art only; no code or extraction is revived |
| RFC 0007 and ADR 0015 (task claiming) | Claim authority, acquisitions and receipts | Pins every protected operation to an adopted plan as well as a claim |
| RFC 0010 (capability contracts) | Cross-repository capability delivery | Used by step 2 of the discovered-prerequisite protocol |
| RFC 0013 and RFC 0017 (queries, Observatory) | Explanations and views | Consume adoption lineage rather than define it |
| flyingrobots/taskalisk#263 (settlement) | Verified completion | Adopted only through a versioned planning profile |

_Table 7. Prior art and how this RFC uses it. The T.A.S.K.S. v8 specification supplies the vocabulary; Taskalisk's own claim and settlement work supplies the authority model._

Only the v8 (and v9-renamed) T.A.S.K.S. specification counts as prior art; earlier drafts of that design do not.
