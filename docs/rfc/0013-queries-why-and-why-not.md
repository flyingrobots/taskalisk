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

**Editor's Edition — ENHANCE; approve as revised.** Keep the small typed Rust API and extend the existing explanation surface first. Explicitly identify which predicate is being queried, separate epistemic truth from operational refusal, and make every answer traceable to the same evaluator that derives readiness. Do not build a second planner or adopt a general query language prematurely.

## Contents

This RFC is long, so this list routes to each part; the executive summary gives the conclusion first.

- [Topic map](#topic-map)
- [Executive summary](#executive-summary)
- [Summary](#summary)
- [Design proposal](#design-proposal)
  - [Typed propositions, not ambiguous questions](#typed-propositions-not-ambiguous-questions)
  - [Query record](#query-record)
  - [Handling missing and contradictory facts](#handling-missing-and-contradictory-facts)
- [Technical design](#technical-design)
  - [Confidentiality and authority](#confidentiality-and-authority)
- [MUST / SHOULD / COULD / DON'T](#must--should--could--dont)
- [Verification and rollout](#verification-and-rollout)
- [Decisions formerly open](#decisions-formerly-open)
- [SENSEI WISDOM™](#sensei-wisdom)
- [COOL IDEAS™](#cool-ideas)
- [Appendix A. Glossary](#appendix-a-glossary)
- [Appendix B. Prior art](#appendix-b-prior-art)

Each section opens with its point and closes with its conclusion, so a reader can stop after any paragraph.

## Topic map

The proposal has four branches: the classes of question, the typed proposition each question names, the record every answer carries, and the rules for missing or conflicting facts. Figure 1 shows them.

```mermaid
mindmap
  root((Queries with derivations))
    Query classes
      State and causal
      Evidential and negative
      Temporal and comparative
      Impact and counterfactual
      Diagnostic, authority, falsification
    Typed propositions
      ready
      in_batch
      admitted
      satisfied
      github_closed
    Query record
      Request and basis
      Truth and disposition
      Derivation and completeness
      Redaction
    Missing and conflicting facts
      Unknown is not false
      Contested keeps both
      No negation by absence
```

_Figure 1. The four branches of the query proposal (conceptual). Every answer names a typed predicate and carries a derivation from the same evaluator that derives readiness._

The rest of the RFC develops each branch in this order.

## Executive summary

Extend `plan --explain` to recorded bundles first, behind a small typed Rust query API, and add general query surfaces only when measured needs justify them. Every query names one predicate, such as readiness, batch selection, admission, satisfaction or a GitHub observation, because none implies the others. Every answer carries its basis, a deterministic derivation and a statement of completeness. "Cannot establish" is reported as `unknown`, never as false, and an operational refusal is kept separate from the truth of the proposition. Queries are read-only and never authorize an effect. No Datalog engine is adopted yet.

The recommendation is to approve this edition as revised and ship recorded `plan --explain` as the first slice.

## Summary

Taskalisk should answer questions about the project with reproducible derivations, not opaque status labels. `taskalisk plan --explain OWNER/REPO#N` already explains frontier and batch membership on a live plan. The first slice extends this to recorded bases. Later queries expose capability witnesses (RFC 0010), settlement (#263), falsification (RFC 0012), releases (#230), forecasts (RFC 0014) and execution observations (RFC 0015).

"Cannot establish that a package is available" is not "the package is unavailable". A query that returns `unknown` can still justify refusing an operation, because that operation requires positive evidence. The refusal is an operational judgment, not proof of the negated world-state proposition.

An answer is useful only when it says which proposition it judged and on what basis.

## Design proposal

The design starts from eleven classes of question, each answered from a specific basis. Table 1 lists them with an example and the basis or dependency each needs.

| Query class | Example | Basis / dependency |
| --- | --- | --- |
| State | Which tasks are on the frontier? | Canonical plan, selected profile |
| Causal | Why is this task not ready or admitted? | Existing explanations and obligation witnesses |
| Evidential | What establishes this invariant? | Settlement and evidence ledger; legacy closure separately labeled |
| Negative | Which obligations remain unproven? | Approved contract and complete relevant observations |
| Temporal | What was known at a prior run? | Retained snapshot/evaluation, not current observations |
| Comparative | What changed between two plans? | `compare-plans`, identity and profile diff |
| Impact | What depends on a capability? | Full typed requirement graph, not only reduced drawing |
| Counterfactual | What would become ready if a release were available? | RFC 0014 hypothetical namespace |
| Diagnostic | Why is this workstream stalled? | Derived execution/report facts and temporal thresholds |
| Authority | Who approved or owns this operation? | Authority records and verified acquisition scope |
| Falsification | What would invalidate this judgment? | Contract predicates, applicability and RFC 0012 findings |

_Table 1. Query classes and the basis each needs. Several classes wait on later work (#263, RFC 0012, RFC 0014); state and causal queries can be answered from today's plan._

The subsections define how a question becomes a typed proposition, what an answer records, and how incomplete facts are handled.

### Typed propositions, not ambiguous questions

A question becomes answerable only once it names one predicate. A request names a query kind, predicate, subject, basis, profile and optional bounded traversal scope. `ready(task)` is a planning predicate. `in_batch(task)` is a particular selection result. `admitted(task, acquisition)` is an execution-authority predicate. `satisfied(requirement, basis)` is a settlement/availability predicate. `github_closed(issue)` is an observation. None implies the others by default. A `why-not` request must state whether it refers to readiness, selection, admission, availability or settlement; the first `plan --explain` slice can return readiness and batch as separately named predicates using the existing explanation record.

Listing 1 shows the proposed future CLI convenience operations.

```text
taskalisk plan --explain OWNER/REPO#N --from-bundle FILE
taskalisk query why --predicate ready --subject OWNER/REPO#N --from-bundle FILE
taskalisk query why-not --predicate satisfied --subject O-17 --from-record FILE
taskalisk query prove --predicate available --subject RELEASE_REF --from-bundle FILE
taskalisk query challenge --predicate satisfied --subject O-17 --from-bundle FILE
```

_Listing 1. Proposed future query commands (illustrative). None of these forms exists today; the first line is the recorded `plan --explain` of the first slice, and the `query` spellings may change._

Spelling beyond the first recorded explanation is illustrative; it must not imply an operation exists before release. `prove` enumerates applicable evidence and derivation, not universal mathematical proof. `challenge` describes known invalidation conditions or missing witness strength; actually launching a falsifier is a distinct authorized effect. Counterfactual results use the RFC 0014 result schema/namespace and cannot be fed into dispatch.

Naming the predicate is what keeps "not ready", "not selected" and "not admitted" from being confused.

### Query record

Every answer is a versioned record that carries its request, basis, truth, derivation and completeness. Table 2 lists its fields.

| Field | Required contents |
| --- | --- |
| Request | Predicate, stable subject identity, arguments, query schema/version and traversal bounds |
| Basis | Evaluation/plan digest, observation and evidence references, planning/profile/policy versions and capture provenance |
| Truth | `holds`, `does_not_hold`, `unknown`, or `contested` when applicable evidence conflicts; historical/profile-relative labels where needed |
| Operational disposition | Where relevant, eligible/held/refused/not selected, with independent reason; otherwise N/A |
| Derivation | Stable rule IDs/version, facts with their provenance, intermediate conclusions and links to requirement/edge witnesses |
| Completeness | Observation coverage, missing facts, known/unknown scope, and any traversal truncation |
| Redaction | Projection/access policy and indication of omitted sensitive evidence; no fabricated proof of redacted details |

_Table 2. The query record. Truth and operational disposition are separate fields, so a refusal never reads as a disproof._

Derivations may form a DAG of shared proof nodes. Canonical ordering and IDs make repeated evaluations comparable. Every fact names its source or derivation rule; an unsupported assertion is not a root fact. Distinguish alternative sufficient witnesses from conjunctions of necessary obligations. A list of all ancestors is not necessarily a minimal blocker set. The initial explanation may report a witnessed set of blockers; label minimality only if demonstrated under the declared predicate/policy. For recursive traversal, detect cycles in evidence references, use memoized identities and enforce explicit size/depth limits. Truncation must not become an assertion that no other evidence exists. Figure 2 shows a `why-not` derivation for readiness.

```mermaid
flowchart TD
    Q["why-not ready(task) on a recorded basis"] --> P{"Plan valid on this basis?"}
    P -- "no" --> R["Refuse the readiness claim; report labeled diagnostic facts"]
    P -- "yes" --> E["Evaluate each declared prerequisite with the planning evaluator"]
    E --> K{"Any prerequisite known unsatisfied?"}
    K -- "yes" --> F["does_not_hold, with the witnessed blocker edges"]
    K -- "no" --> U{"Any required observation missing?"}
    U -- "yes" --> N["unknown, with the missing facts listed"]
    U -- "no" --> C{"Applicable evidence conflicts?"}
    C -- "yes" --> X["contested, with both sides retained"]
    C -- "no" --> H["holds: the task is ready; ask in_batch or admitted separately"]
```

_Figure 2. A why-not derivation for readiness (conceptual). The evaluator's own semantics decide precedence; the figure shows that missing facts yield unknown and conflicts yield contested, never a silent false or true._

A record built this way can be replayed, compared and audited without trusting the prose that summarizes it.

### Handling missing and contradictory facts

Incomplete and conflicting observations each have a defined answer, and none of them is a silent negative. Table 3 lists the behaviour for each case.

| Observation | Query behavior |
| --- | --- |
| Known unsatisfied prerequisite | Readiness does not hold, with the witnessed blocker |
| Opaque or untrusted prerequisite | Known policy refusal/hold if rule establishes it; underlying capability truth unknown, with safe issue reference only (C3) |
| Required observation failed | `unknown` for propositions requiring it; operational refusal if applicable |
| One decisive false conjunct and another unknown | Readiness can be known false if the approved evaluator's semantics justify it; still disclose incomplete derivation |
| Applicable conflicting evidence | `contested` or explicit conflict, according to #263; no silent positive selection |
| Issue outside captured universe | Unknown/not in captured scope; do not equate with nonexistent |
| Invalid or incomplete plan | Refuse claims requiring valid plan; allow clearly labeled diagnostic facts that can still be established |

_Table 3. Query behaviour for missing and contradictory facts. Absence of a fact is reported as unknown or out of scope, never as its negation._

Do not build a different three/four-valued logic in the query UI. Reuse the canonical evaluator's predicate results and explicit truth tables; RFC 0012/#263 define applicable evidence states. An explanation may display an independently proven blocker even if a plan cannot be compiled, but must not manufacture a valid frontier from partial reads. No open-world negation by database absence unless a complete scope and a rule authorize that conclusion.

The query layer reports what the evaluator can establish and labels everything else as incomplete.

## Technical design

The implementation extends the existing explanation record and replay inputs instead of building a second planner. Use existing `taskalisk.explanation` facts: `status`, `blocker_edges`, `frontier_blockers`, `hold_conflicts`, `semaphore_conflicts`, `dispatch_hold`. Extend them through versioned rule/provenance records rather than reimplementing them. `plan --explain` will accept recorded inputs through the existing replay inputs (`--from-bundle` / `--from-record`, offline mode as appropriate), which today refuse `--explain`. No network reads during replay. The same semantic inputs and profile produce the same answer and derivation; volatile output metadata and redaction context are separate.

Keep an internal typed Rust query API over recorded evaluations and evidence. A live query may capture once using the authorized observation adapter, then query that pin; never silently mix live data with a historical basis. All views, including Observatory, consume the same derived facts. A query requiring unavailable historical evidence returns unknown with missing digest. Query replies use versioned Parley records and a human projection; preserve legacy explanation readers. Add typed commands only where they provide genuinely new queries. Datalog-style rules and recursive provenance are appropriate conceptual tools, but no engine dependency until the existing traversals cannot support measured needs and a candidate engine demonstrates deterministic semantics, provenance, bounds and safe access.

One evaluator serves planning, explanation and every view, so their answers cannot drift apart.

### Confidentiality and authority

Queries are read-only, return only what their audience may see, and grant no authority. The query interface is read-only with respect to GitHub and execution. A derivation can include sensitive issue text, private repository identities, local paths, credentials or worker context; only return information authorized for its audience. Use stable qualified references without untrusted titles where C3 requires it. A redacted public proof is a projection; keep the full authorized evidence separately and mark omissions. The result has no authority to dispatch, publish, replan or execute a command, even if its schema validates. Retain pinned query bases under the archive policy (#262) when historical answers are promised.

A query result is evidence for a reader, never permission for an effect.

## MUST / SHOULD / COULD / DON'T

These normative rules summarize the design in four strengths. They use MUST, SHOULD and COULD as a formal contract.

### MUST

The mandatory rules keep every answer precise, sourced and powerless to act.

- Name the exact predicate, subject, selected semantics and immutable observation/evidence basis.
- Use the same evaluator and witnessed obligations as planning/settlement; preserve readiness vs selection vs actual admission distinctions.
- Return unknown for unavailable required facts, retain conflicts, and distinguish a known policy hold from a disproved proposition.
- Make derivations deterministic, versioned, bounded and source-backed; disclose incompleteness and redaction.
- Refuse execution authority from query or hypothetical records; keep historical replay offline.

An implementation that breaks any of these produces confident guesses instead of answers.

### SHOULD

The recommended rules set the order of work and the shape of the output.

- Ship recorded `plan --explain` first, preserve existing CLI compatibility, and expose a typed query API before adding aliases or a language.
- Offer proof cones, blocker/exclusion reasons, temporal and comparison queries through shared evidence identities.
- Present both the concise answer and inspectable derivation in human/Parley projections, with full declared and reduced graph distinctions.

Departing from these needs a recorded reason.

### COULD

The optional extensions add expressiveness once measured needs justify it.

- Add a restricted Datalog-style query language after several measured needs justify joins, recursion and provenance beyond existing traversal.
- Provide minimal intervention sets, provenance compression, and safe graph-based query filters with explicit proof of minimality where advertised.

Each extension stays on the same evaluator and record.

### DON'T

The prohibitions name the shortcuts that would make answers misleading or unsafe.

- Do not treat absence as negation without a complete declared observation scope, report a legacy closure as verified proof, or turn an opaque issue into a factual claim.
- Do not reconstruct planning logic in the CLI, dashboard or LLM, or let explanation queries trigger protected effects.
- Do not publish untrusted titles, secrets, machine-local paths or raw private derivations to public comments.

Each prohibited shortcut would let a query assert more than its evidence shows.

## Verification and rollout

The proposal is verified with fixtures over recorded inputs and rolled out in three slices, the first of which needs no query language. Table 4 lists the fixtures and their expected results.

| Fixture | Expected result |
| --- | --- |
| Same captured inputs, live evaluation and offline explanation | Equal semantic predicate answer and derivation; no live reads in replay |
| Task ready but excluded by full semaphore | Readiness holds, batch membership does not; reason references resource constraint |
| Known open prerequisite in legacy profile | Readiness false under explicitly named legacy semantics and declaration witness |
| Untrusted/opaque dependency or failed read | Safe policy hold distinguished from unknown semantic truth; sanitized provenance |
| Missing historical object or subject outside scope | Unknown with missing identity/scope, not a fabricated negative |
| Conflicting applicable proof and counterexample | Contested projection; no positive authority |
| Transitive-reduced typed edge | Full original obligation witness still accessible |
| Bounded traversal with further reachable nodes | Explicit truncation and continuation/limit; no assertion of exhaustive proof |
| Counterfactual or query output supplied to admission | Refused, even if a conclusion says ready |
| Redacted public result | No prohibited fields; redaction/completeness indicated |

_Table 4. Verification fixtures. They pin the separation of readiness from selection, unknown from false, and query results from authority._

First slice: enable recorded `plan --explain` over the existing explanation evaluator and add fixtures. Second: typed query records and state/impact/temporal/comparative queries using retained bundles; then `why`, `why-not` and `prove` convenience surfaces if justified. Third: settlement, negative and challenge queries when #263/RFC 0012 ship; counterfactuals are RFC 0014. Do not delay the read-only slice on a query language or long-history service.

The first slice is small, read-only and independent of every later dependency.

## Decisions formerly open

The questions an earlier draft left open are now settled as follows. Use existing `plan --explain` for the first slice. No Datalog engine yet. Retain referenced evidence according to archive policy (#262) and make missing history visible. Public answers are redacted projections under existing trust and publication policy. The typed API is the semantic surface; command naming and presentation can evolve without a second evaluator.

No open decision remains in this RFC.

## SENSEI WISDOM™

The maintainer's closing reflection states the idea behind the design. A useful query answers a precise question and shows its work. "Not proven" is not "false", and "not selected" is not "not ready". A scheduler that cannot explain the difference is merely producing confident-looking guesses.

Precision about the question is what turns an answer into evidence.

## COOL IDEAS™

These ideas are candidates for later work, not part of this proposal's commitments.

- **Why/why-not pair:** contrast one selected task with the strongest excluded alternative, using exactly the predicates that made the decision.
- **Proof cone inspector:** expand a conclusion to its requirement, release, verifier and authorization witnesses, with bounded traversal and provenance links.
- **Query subscriptions:** wake on a changed derived predicate, then re-evaluate against a fresh authoritative basis; the event is not itself permission.
- **Minimal intervention queries:** identify sufficient sets of decisions or delivery gates to unblock a goal, distinguishing proven minimality from heuristic suggestions.

Each would build on the query record defined above.

## Appendix A. Glossary

The terms in Table 5 are used with these meanings throughout the RFC.

| Term | Meaning |
| --- | --- |
| Predicate | The exact proposition a query judges, such as `ready`, `in_batch`, `admitted`, `satisfied` or `github_closed` |
| Basis | The pinned plan, observations, evidence and policy versions an answer is evaluated against |
| Derivation | The rule-by-rule chain of facts and intermediate conclusions that supports an answer |
| Unknown | The proposition cannot be established from the basis; not the same as false |
| Contested | Applicable evidence on the basis conflicts and no authoritative judgment resolves it |
| Operational disposition | Whether an operation is eligible, held, refused or not selected, recorded separately from truth |
| Proof cone | All the requirements, evidence and authorizations a conclusion depends on |

_Table 5. Glossary. The split between truth and operational disposition carries most of the design._

These definitions align with the settlement vocabulary of #263 and RFC 0012.

## Appendix B. Prior art

The proposal extends features Taskalisk already ships rather than importing an external query system. Table 6 lists what it takes from each.

| Source | What this RFC takes |
| --- | --- |
| `taskalisk plan --explain` and the `taskalisk.explanation` record | The existing explanation facts (`status`, `blocker_edges`, `frontier_blockers`, `hold_conflicts`, `semaphore_conflicts`, `dispatch_hold`) that the first slice extends |
| `--from-bundle`, `--from-record` and offline replay | The recorded basis that historical queries are pinned to |
| `compare-plans` | The basis for comparative queries |
| Parley receipts and versioned schemas | The record format for query replies |

_Table 6. Prior art. Every first-slice capability already exists in some form; the RFC connects them under typed predicates._

No external publication is cited, so this RFC has no reference list.
