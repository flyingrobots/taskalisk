---
title: Falsification and adversarial settlement
summary: Give an independent falsifier the job of finding counterexamples to a task's claimed result before and after it settles.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#263
  - flyingrobots/taskalisk#240
  - flyingrobots/taskalisk#261
---

# RFC 0012 · Falsification and adversarial settlement

## Summary

A worker that builds a change should not be the only party that judges it. This RFC proposes a falsifier: a separate reviewer whose declared objective is to find a counterexample to a task's claimed result, within a stated scope, budget and evidence strength. The falsifier's findings become evidence for settlement, alongside the builder's evidence. A search that finds nothing is recorded as a bounded search, never as proof.

The proposal depends on the settlement decision in [flyingrobots/taskalisk#263](https://github.com/flyingrobots/taskalisk/issues/263), which decides what an acceptance contract is and how a settlement evaluator applies it. This RFC does not decide settlement. It adds the adversarial role, the states that falsification needs, and truth maintenance: what happens when later evidence contradicts an earlier settlement.

The source is the maintainer's direction of 2026-12-05. Taskalisk should actively seek evidence that its assertions are wrong. A minion submits a candidate for settlement and never certifies its own work. Historical judgments stay immutable when current knowledge changes.

## Design proposal

Three roles take part in settling a task, and no role may perform another's job on the same candidate. Table 1 lists them. The roles may be filled by people or agents; what matters is that each runs in its own context and records its own evidence.

| Role | Objective | Produces |
| --- | --- | --- |
| Builder | Make the change and support its claims | A candidate (an immutable subject, such as a commit) and supporting evidence |
| Falsifier | Find a counterexample to the claims, within a declared scope and budget | Counterexamples, unsupported claims, missing cases, or a bounded record of what was searched |
| Settlement evaluator | Apply the approved acceptance contract to all evidence | A settlement judgment bound to the candidate and the contract version |

_Table 1. The three roles in adversarial settlement. The falsifier is never the builder's context, and the evaluator applies policy rather than searching._

A falsification run declares, before it starts, what it will search and how hard. Its record states that declaration and what it found. Table 2 gives the required fields.

| Field | Meaning |
| --- | --- |
| Subject | The candidate under test, by immutable identity (for example a commit SHA) |
| Claims | The acceptance obligations or statements being challenged |
| Scope | What the search may examine: files, inputs, environments, revisions |
| Method | How it searches: reading, mutation of the code or its tests, generated inputs, replay |
| Budget | The time or effort allowed |
| Evidence strength | What a clean result establishes, in the evidence classes of the settlement decision |
| Findings | Each counterexample or unsupported claim, with how to reproduce it |

_Table 2. The record of one falsification run. A clean result is only as strong as its declared scope and method._

Settlement needs more states than open and closed once evidence can conflict or age. This RFC uses the states proposed in the maintainer's direction, shown in Table 3. The settlement decision may rename or refine them; this RFC needs only that refuted, stale and contested exist and are distinct from unproven.

| State | Meaning |
| --- | --- |
| Unproven | Sufficient evidence has not been established |
| Supported | Evidence exists, but settlement is pending |
| Verified | The acceptance contract is satisfied for this candidate |
| Refuted | A valid counterexample exists |
| Stale | The evidence no longer applies to the current basis |
| Contested | Applicable evidence conflicts and needs a judgment |

_Table 3. Settlement states that falsification relies on. A clean falsification run can move a task toward verified but cannot by itself verify it._

Truth maintenance governs what happens after a task settles. A later change can make a settled task's evidence stale, for example when a prerequisite's behaviour changes, or refuted, when a new counterexample is found. The historical settlement receipt is never edited; only its applicability to the current state changes. A task whose settlement becomes stale or refuted stops satisfying its dependents, so the frontier can contract. Planning must report a contraction with its cause, never silently.

Together, the three roles, the falsification record and truth maintenance replace "an agent said it is done" with recorded, challengeable judgments.

## Technical design

The design reuses the receipt and replay machinery Taskalisk already has, and adds records rather than mutable status. Each falsification run writes a receipt in the Parley format the compiler already uses, under the same run identity rules, so that its findings can be replayed and cited by run ID.

A falsification finding is evidence with a subject. The settlement evaluator reads findings for the candidate it judges, never for an older or newer one. A finding whose reproduction no longer fails on the candidate is recorded as not reproduced, not deleted.

Truth maintenance needs two inputs: which settled obligations a change can affect, and fresh evidence for them. The first implementation should be conservative: when a prerequisite of a settled task changes after settlement, mark the dependent settlement stale until it is re-verified. Narrower invalidation from dependency and footprint evidence (incremental re-verification) is later work. Mutation testing of acceptance contracts, deliberately introducing faults to check that the contract would detect them, is also later work.

The repository's own review practice is the working precedent. Pull requests here are reviewed under the Baker Street skill, by a fresh-context reviewer with a separate falsification pass (Moriarty) whose job is to break the author's claims. On 2026-12-04 and 2026-12-05 those reviews found statements in the skill text that the author's tests passed but the binary contradicted, and tests that still passed after the behaviour they claimed to cover was removed. Recording such reviews as falsification runs would make them inputs to settlement instead of comments.

## Verification and rollout

The first slice is a falsification record format and a settlement-evaluator rule that reads it, for one evidence class: a test that a mutation of the subject should make fail. Table 4 gives reproducible cases.

| Case | Expected result |
| --- | --- |
| A test is claimed to cover a behaviour; removing the behaviour leaves the test passing | The falsifier records a finding; the obligation is refuted for that candidate |
| The same test fails when the behaviour is removed | The finding is not raised; the record states the mutation tried |
| A falsification record names an older commit than the candidate | The evaluator ignores it for this candidate and says so |
| A prerequisite of a verified task changes after settlement | The dependent becomes stale and leaves the frontier's satisfied set, with the cause reported |
| A builder's context submits a falsification record for its own candidate | The evaluator refuses it as not independent |

_Table 4. Verification cases for the first slice. Each case is reproducible from fixtures without GitHub access._

Rollout follows the settlement decision. Until settlement ships, falsification records can be produced and replayed but change no frontier. Once settlement ships under an opt-in planning profile, records feed the evaluator. The default profile keeps today's behaviour until the maintainer adopts the new one.

## Open decisions

These questions need agreement before implementation. Each can be answered separately.

| Question | Why it matters |
| --- | --- |
| How is a falsifier's independence established and recorded? | A falsifier sharing the builder's context defeats the role; the record must show the separation |
| Which obligations require a falsification run, and which may settle without one? | Requiring it everywhere is costly; requiring it nowhere leaves the current state |
| Who resolves a contested settlement? | Conflicting evidence needs an authority, likely a person |
| How long does a stale settlement keep its dependents waiting? | A broad staleness rule can stall large parts of the graph |
| Where do falsification records live: receipts only, or also on the pull request? | Visibility to reviewers versus a single source of truth |

_Table 5. Open decisions for falsification. None blocks writing the record format._

The first decision to make is how independence is recorded, because the rest of the design depends on trusting that separation.
