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

## Summary

Taskalisk now does two different kinds of work: it compiles issue frontmatter into a plan, and, through the executor issues (#9, #10, #13, #14, #15, #193), it is starting to run that plan. This RFC proposes a fixed boundary between them. Planning derives what must happen from recorded inputs, and nothing else; execution advances the plan against reality and owns every effect. Each plan gets an identity and a parent, and a plan is replaced only for a recorded cause, so an operator can always answer "which plan was this worker following, and why did it change?". The maintainer set this direction on 2026-12-04 and 2026-12-05: a plan is not a prophecy, an agent that discovers a missing prerequisite must not improvise around it, and replanning must carry its causes.

The names come from the 2025 T.A.S.K.S. + S.L.A.P.S. design. Only its v8.0 normative specification (`flyingrobots/TASKS`, `docs/formal-spec.md`; v9 renames its fields) is prior art here: T.A.S.K.S. is "responsible for understanding, decomposition, proof, and minimality", and S.L.A.P.S. for "throughput, safety, and adaptation", with a rolling frontier, ordered lock acquisition and an append-only provenance ledger. This RFC keeps that split and drops the rest of the old implementation, as earlier decisions did.

Planning answers "what can happen next?"; execution answers "what is happening, and may it continue?".

## Design proposal

The boundary is a rule about authority and inputs, not a new process. Table 1 gives each side's job, inputs and limits.

| Side | Job | Inputs | Never |
| --- | --- | --- | --- |
| Planning | Validate frontmatter, compile the reduced graph, rank the frontier, propose a batch, emit findings | Recorded observations, formats, the planning profile (ADR 0001, decision 5) | Writes to GitHub, starts work, holds a lease, reads anything not recorded in its evaluation record |
| Execution | Admit a task, take its claim, launch and supervise a worker, observe CI and review, request a new plan | A plan by identity, operator settings, claim authority (ADR 0015), live observations | Changes the graph, adds an edge, or decides readiness on its own |

_Table 1. The two sides. Planning is a pure function of recorded inputs; execution is the only side with effects._

Today `plan` already satisfies the planning column: it is read-only on GitHub, emits an evaluation record (ADR 0001, decision 5), and names its answer with `artifact_hash` and its question with `inv` (`docs/topics/output/README.md`, "Receipts, `inv` and `artifact_hash`"). The executor work splits the execution column across #9 (preflight and selection), #10 (lease, draft pull request, progress), #14 (merge gate), #15 (resume) and #193 (stopping a run when claim eligibility expires).

### Plan identity and lineage

A plan is identified by the digest of its evaluation record and its result, which already exist. This RFC adds a parent: the plan an execution was following when it asked for a new one. Execution records, for every task it admits, the plan identity it admitted against, so a dispatch can always be traced to the exact compiled graph that justified it.

### What replaces a plan

Most runtime events do not change what must happen, only when it can happen. Table 2 sorts the events the executor will meet.

| Event | Stays in execution | Requires a new plan |
| --- | --- | --- |
| A resource is contended or unavailable | Yes: wait, or pick other admissible work | No |
| A worker crashes or loses its lease | Yes: reconcile effects, then resume or release (#15, RFC 0007) | No |
| CI fails, or a review asks for changes | Yes: the task stays in flight | No |
| A retry of unchanged work | Yes | No |
| A worker reports a prerequisite the graph lacks | Hold the affected task | Yes, after the edge is approved |
| An issue body's requirements, scope or edges change | Hold work admitted against the old body | Yes |
| A task closes or a prerequisite completes | No | Yes: the next compile promotes its dependents |

_Table 2. Runtime events and where they are handled. Only a change to the graph's inputs produces a new plan._

### Replanning with recorded causes

When a worker discovers a missing prerequisite, it reports it; it does not write frontmatter and does not build the prerequisite in another repository. Execution holds the affected task and preserves its work. Planning compiles a candidate plan with the proposed edge in memory, as `edit --add-edge` already does before writing. The edge is approved and written under *Propose, then apply*. Execution then reconciles running work against the new plan: tasks whose admission still holds continue, and tasks whose admission no longer holds are held. The new plan records its parent, the observation that caused it, the approved change and the executions it affected.

Unrelated work continues wherever its assumptions remain valid.

### Shared mechanics

Ambyte and Echo may later share graph mechanics with Taskalisk: validation, cycle detection, deterministic traversal, frontier bookkeeping. They must not share execution semantics: a failed GitHub task and a failed Ambyte evaluation are different events. This RFC keeps the boundary inside Taskalisk's own crates and proposes no extraction. A shared crate is justified only once two real consumers exist and agree on a stable interface.

The boundary is drawn now so that execution never grows planning logic, and planning never grows effects.

## Technical design

The design adds one record kind and one rule to existing pieces. It does not change any current output.

### The plan record

Table 3 lists the fields of a plan lineage record, written by execution into its receipt whenever it adopts a plan.

| Field | Meaning |
| --- | --- |
| `plan` | The adopted plan's identity: its evaluation record digest and `artifact_hash` |
| `parent` | The plan execution was following before, or none for the first |
| `cause` | `initial`, `prerequisite_completed`, `prerequisite_discovered`, `requirements_changed` or `operator_request` |
| `evidence` | The observation or approved edit behind the cause, by reference |
| `affected` | Each admitted task whose admission was re-evaluated, with the result: continue or hold |

_Table 3. A plan lineage record. Each field is a reference to something already recorded; none is free text an agent can assert._

### Admission against a plan

Admission (#9, #10) records the plan identity it used. Before a protected effect, execution checks that the task is still admissible under the plan it is following; if a newer plan exists, it re-evaluates the task under that plan first. This is the same fail-closed pattern as RFC 0007's eligibility recheck and #211's destination recheck: an effect is allowed only against a current, verified basis.

### Failure behaviour

A plan that cannot be compiled (`ok: false`) never replaces the current one; execution keeps the last good plan and holds any task whose admission the failure touches. A lineage record that cannot be written stops new admissions, because an admission without a recorded basis cannot be audited.

These rules add records; they remove no behaviour, so existing plans and receipts stay valid.

## Verification and rollout

The first implementation slice is narrow: record plan lineage in the executor's dry run (#9) and lifecycle (#10) receipts, and refuse an admission whose plan identity cannot be recorded. Replanning on a discovered prerequisite comes after it.

| Case | Expected result |
| --- | --- |
| The same recorded inputs compiled twice | Identical plan identity |
| A dispatch recorded under plan A, then a prerequisite closes | Plan B records parent A and cause `prerequisite_completed`; the admitted task continues |
| A worker reports a missing prerequisite | The task is held; no edge is written before approval; the new plan records cause `prerequisite_discovered` and the approved edit |
| A new plan is `ok: false` | Execution keeps plan A and records why |
| The lineage record cannot be written | No new admission; existing workers are not stopped by this alone |

_Table 4. Verification cases for the first slices. Each runs offline against the fake GitHub fixture and a recorded bundle._

Rollout follows the executor's order: #9 and #10 adopt plan identities first; #15 and #193 then use them for resume and expiry.

## Open decisions

The following need agreement before the second slice.

- Whether a held task's preserved work is parked (`.deferred`, `issue-dag/3`) or only held in execution state.
- Whether `operator_request` replanning needs its own approval, or only a recorded reason.
- How long lineage records are kept, given that receipts rotate (`retention: 50`, `crates/taskalisk/src/parley.rs`) and flyingrobots/taskalisk#262 proposes archiving.
- Whether shared mechanics with Ambyte are worth a decision record now, or only when a second consumer asks.
