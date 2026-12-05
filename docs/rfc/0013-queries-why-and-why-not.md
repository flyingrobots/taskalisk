---
title: "Queries: why, why-not and derivations"
summary: Answer questions about the backlog with results that carry their derivation, starting with why-not over a recorded bundle.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#240
  - flyingrobots/taskalisk#263
  - flyingrobots/taskalisk#230
---

# RFC 0013 · Queries: why, why-not and derivations

## Summary

People and agents ask Taskalisk questions such as "why is this task not ready?" and "what depends on this release?". Today one such question has an answer: `taskalisk plan --explain OWNER/REPO#N` explains why one issue is or is not on the frontier or in the batch, against a live plan. This RFC proposes a small typed query interface that answers more questions the same way, where every answer carries the derivation that produced it.

The first slice is narrow: `why-not` over a recorded observation bundle, extending what `--explain` already computes. A query language is not proposed first. A Rust query API with a command-line projection is enough to learn which queries matter.

The source is the maintainer's direction of 2026-12-05. A query result should carry its derivation, not just its answer. Missing information must stay distinct from negative information: "I cannot establish that a package is available" is not "the package is unavailable".

## Design proposal

Each query names its class, its subject and the snapshot it reads, and returns an answer with a derivation. Table 1 lists the query classes from the maintainer's direction, with an example of each and whether existing data can answer it.

| Class | Example | Answerable from today's data |
| --- | --- | --- |
| State | What is on the frontier? | Yes: the plan |
| Causal | Why is this task not ready? | Partly: `--explain`, live plans only |
| Evidential | What establishes that this task is complete? | Partly: issue closure only, until settlement (flyingrobots/taskalisk#263) |
| Negative | Which requirements remain unproven? | No: needs settlement |
| Temporal | What was the frontier yesterday? | Yes, if that run's bundle or record was retained |
| Comparative | What changed between two plans? | Yes: `compare-plans` |
| Impact | What depends on this task? | Yes: the graph's descendants |
| Counterfactual | What becomes ready if this settles? | Yes, as a deduction over the graph |
| Diagnostic | Why has this workstream stopped advancing? | Partly |
| Authority | Who approved this body or this run? | Partly: approval digests and receipts |
| Falsification | What evidence would invalidate this settlement? | No: needs RFC 0012 |

_Table 1. Query classes and what they need. Several are answerable now from plans, bundles and receipts; the rest wait on settlement and falsification._

Four operations come first. `why` explains why a proposition holds, `why-not` why it does not, `prove` lists the evidence for it, and `challenge` names the evidence that would overturn it. Each answer has three parts, shown in Table 2.

| Part | Content |
| --- | --- |
| Answer | Holds, does not hold, or cannot be established |
| Derivation | The rules applied and the facts used, each fact citing its observation or record |
| Basis | The snapshot read: a live run ID, or a bundle or record digest |

_Table 2. The shape of a query answer. The derivation lets a reader check the answer instead of trusting it._

"Cannot be established" is a first-class answer. A fact that could not be observed, such as a failed read or an opaque issue, leads to "cannot be established" with the missing fact named. It never leads to "does not hold". This follows the compiler's existing fail-closed rule: a failed query is never treated as an empty result.

The interface is a query API with a CLI projection, answering a fixed set of questions with derivations, before any general query language exists.

## Technical design

The query layer reads what the compiler already produces and adds no new GitHub reads. Its inputs are a compiled plan (live, or replayed from a bundle with `plan --offline --from-bundle` or from an evaluation record with `--from-record`) and the run's receipt.

`--explain` already computes most of `why-not` for one issue. Its result, `taskalisk.explanation`, carries a `status` (such as `blocked`, `holds_conflict`, `semaphore_full`, `opaque`, `untrusted` or `unknown`) and the facts behind it: `blocker_edges`, `frontier_blockers`, `hold_conflicts`, `semaphore_conflicts` and `dispatch_hold`. Today `--explain` requires a live plan and refuses to combine with other views. The first slice lifts that restriction for recorded inputs, so an explanation is reproducible from a bundle.

Recursive questions, such as "everything this task transitively waits on, with the edge that causes each wait", are naturally expressed as Datalog-style rules over facts. Datalog is a fit because its results are deterministic and each derived fact can carry its provenance. The first slice does not need an engine: the graph traversals already exist in the compiler. An engine is worth considering only once several query classes need joins the compiler does not already perform.

Answers are Parley result lines under a new versioned schema, like every other output. The `--human` projection prints the answer, then the derivation as a numbered list, then the basis.

## Verification and rollout

The first slice is `taskalisk why-not OWNER/REPO#N --from-bundle FILE` (or `plan --explain` accepting a recorded input), producing the same explanation a live run would have produced from the same observations. Table 3 gives reproducible cases.

| Case | Expected result |
| --- | --- |
| A bundle captured with `plan --capture-bundle`, explained offline | The answer and derivation equal the live `--explain` result for the same run |
| A task blocked by an open prerequisite | Does not hold; the derivation names the blocking edge and the frontmatter that declares it |
| A task blocked by an opaque or untrusted issue | Does not hold; the derivation names the issue by reference only, never its title (threat model C3) |
| A task whose prerequisite could not be read | Cannot be established; the missing observation is named |
| An unknown issue | Cannot be established, with the existing `unknown` status |

_Table 3. Verification cases for the first slice. Every case runs offline from fixtures._

After the first slice, `why` and `prove` follow from the same derivation records. `challenge` and the negative and falsification classes wait on settlement and RFC 0012.

## Open decisions

These need agreement before the query layer grows past its first slice.

| Question | Why it matters |
| --- | --- |
| A new `why-not` command, or recorded inputs for `plan --explain`? | One surface is easier to learn; a new command can grow into the other operations |
| Is a Datalog engine adopted, written, or avoided? | Determinism and provenance versus a dependency and its maintenance |
| How much history is retained for temporal queries? | Receipt retention keeps about the newest 50 runs per working directory (flyingrobots/taskalisk#262 proposes archiving) |
| Which query answers may appear in public comments? | Derivations can name untrusted issues and machine-local paths |

_Table 4. Open decisions for queries. The first slice can proceed without settling the engine question._

The decision to settle first is the command surface, because the first slice depends on it.
