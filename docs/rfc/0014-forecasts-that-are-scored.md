---
title: Forecasts that are recorded and scored
summary: Record each forecast with its inputs and assumptions, keep it out of execution authority, and score it against what happened.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#240
  - flyingrobots/taskalisk#263
  - flyingrobots/taskalisk#260
---

# RFC 0014 · Forecasts that are recorded and scored

**Editor's Edition — ENHANCE; approve as revised.** Establish isolated, conditional deduction first. Record forecasts immutably and score genuinely prospective claims only against compatible outcomes. Reject conflating effort estimates with elapsed delivery time, and prevent hypothetical facts from crossing any execution-authority boundary.

## Contents

This RFC is long, so this list routes to each part; the executive summary gives the conclusion first.

- [Topic map](#topic-map)
- [Executive summary](#executive-summary)
- [Summary](#summary)
- [Design proposal](#design-proposal)
  - [Hypothetical world isolation](#hypothetical-world-isolation)
  - [Forecast record and outcome record](#forecast-record-and-outcome-record)
  - [Effort versus elapsed duration](#effort-versus-elapsed-duration)
  - [Scoring and intervention analysis](#scoring-and-intervention-analysis)
- [MUST / SHOULD / COULD / DON'T](#must--should--could--dont)
- [Verification and rollout](#verification-and-rollout)
- [Decisions formerly open](#decisions-formerly-open)
- [SENSEI WISDOM™](#sensei-wisdom)
- [COOL IDEAS™](#cool-ideas)
- [Appendix A. Glossary](#appendix-a-glossary)
- [Appendix B. Prior art](#appendix-b-prior-art)
- [Appendix C. References](#appendix-c-references)

Each section opens with its point and closes with its conclusion, so a reader can stop after any paragraph.

## Topic map

The proposal has four branches: the classes of prediction, the isolation of hypothetical inputs, the records that make a forecast scorable, and the scoring rules. Figure 1 shows them.

```mermaid
mindmap
  root((Scored forecasts))
    Prediction classes
      Deductive and counterfactual
      Scheduling
      Statistical, risk, economic
    Hypothetical isolation
      Typed assumption overlay
      Same evaluator
      Rejected at every authority input
    Records
      Forecast record fixed at issuance
      Separate outcome record
      Effort kept apart from elapsed time
    Scoring
      Exact deduction check
      Error, pinball and Brier scores
      Simple baselines and censoring
```

_Figure 1. The four branches of the forecasting proposal (conceptual). Every forecast is recorded before its outcome and scored only against a matching outcome._

The rest of the RFC develops each branch in this order.

## Executive summary

Start with exact, conditional deduction over recorded bundles in an isolated hypothetical namespace, then add calibration and statistical models only as measured history allows. A forecast records its basis, assumptions, model, prediction and scoring rule before the outcome is known; a later, separate outcome record carries the score. Hypothetical facts are typed so that every real observation, settlement and dispatch input rejects them, and no forecast ever satisfies a prerequisite or authorizes an effect. Effort (`.size_hours`) and elapsed delivery time are different quantities and are never conflated. Scores use predeclared rules, simple baselines and explicit censoring, so misses and cancelled work are never silently dropped.

The recommendation is to approve this edition as revised and build the read-only deductive slice first.

## Summary

Taskalisk should explore possible futures, explain interventions and learn from its own prediction errors. Every forecast records what was known, what was assumed, what was predicted and the model/version that produced it. A later observation and score are separate append-only records. Forecasts never establish a prerequisite, satisfy an acceptance contract or authorize any effect.

The first slice computes conditional frontier deltas over a recorded bundle using the real planning evaluator in a hypothetical namespace. The second calibrates duration/effort estimates using compatible observed quantities. #240, #263 and #260 supply related planning, settlement and budget semantics.

A forecast is useful only because it is recorded first and judged later.

## Design proposal

The design distinguishes six classes of prediction, isolates hypothetical inputs, fixes the forecast and outcome records, separates effort from elapsed time, and defines how each prediction is scored. Table 1 lists the classes.

| Class | Question | Nature of result |
| --- | --- | --- |
| Deductive | If these obligations settle, what becomes ready? | Conditional exact deduction under a fixed model and assumptions |
| Counterfactual | What would be ready if this release were available? | Hypothetical deduction with explicit basis and interventions |
| Scheduling | When could a milestone finish under resource constraints? | Bound or simulated estimate under stated scheduling assumptions |
| Statistical | How long will a task probably take? | Distribution/quantiles with uncertainty |
| Risk | Which task may exceed its budget? | Calibratable event probability |
| Economic | What will completion cost? | Model-based distribution or scenario, in explicit units |

_Table 1. Classes of prediction. The first two are exact deductions under assumptions; the rest are empirical estimates that need scoring._

Deterministic deductions are not empirical forecasts merely because the future might resemble their scenario. The conditional conclusion follows from the stated inputs; its assumptions may never occur. Test deductive correctness against the canonical evaluator, and score empirical prediction only when an outcome matches the forecast's declared subject, horizon and evaluation rule. Figure 2 places the classes by how exact they are and how far their result depends on empirical data.

```mermaid
quadrantChart
    title Prediction classes by exactness and empirical dependence
    x-axis Exact under assumptions --> Model-based estimate
    y-axis Recorded basis only --> Needs measured history
    quadrant-1 Calibrate before use
    quadrant-2 Check against recorded basis
    quadrant-3 Verify against the evaluator
    quadrant-4 Bound, then simulate
    Deductive: [0.12, 0.15]
    Counterfactual: [0.22, 0.25]
    Scheduling: [0.6, 0.38]
    Statistical: [0.78, 0.8]
    Risk: [0.82, 0.88]
    Economic: [0.88, 0.7]
```

_Figure 2. Prediction classes by exactness and dependence on measured history (conceptual; positions are qualitative, not measured). Deductive and counterfactual results are verified against the evaluator; statistical, risk and economic forecasts need calibration against observed outcomes._

The subsections define how each class stays isolated, recorded and scorable.

### Hypothetical world isolation

Hypothetical inputs are a separate typed overlay, evaluated by the real evaluator and refused by every real input. A forecast consumes a verified recorded observation/evaluation bundle and an explicitly typed assumption overlay. The overlay names actual graph identities and predicates (e.g. `settlement_satisfied(O-17, basis)` or `release_available(release_ref, delivery_contract)`) with no authority tokens. It is a separate hypothetical input type, not an edited real capture. For legacy profiles the overlay may assume issue closure with a conspicuous legacy label; in a settlement-aware profile closure is not satisfaction. Cross-repo delivery predicates are explicit, not inferred from assuming a producer completed.

Validate assumed facts for schema, scope, consistency with the stated counterfactual, graph constraints, and policy. A scenario deliberately replacing a recorded false fact must explicitly declare the intervention and its changed basis; a contradictory set of simultaneous assumptions is refused. Do not silently assume transitive closure, validity of evidence, a release's existence, or new resource grants beyond what the canonical evaluator derives. Use the same evaluator for readiness; no mutation, live observation, settlement emission, claim or approval. Produce a hypothetical result schema/namespace with provenance of every assumption and derived change; all real observation/dispatch/settlement readers must reject it. An optional `simulate` scheduler operates over similarly isolated inputs.

Report newly ready, no-longer-ready, unchanged, assumed satisfied, unknown, and remaining blockers. Preserve the difference between frontier and actual admissibility. No-assumption replay must match the recorded semantic evaluation under its recorded profile; if required inputs are missing, return explicit unknown/refusal, not an invented complete forecast. For changes in intent or policy, validate the candidate graph as a proposal and use a separate hypothetical plan identity.

Isolation by type means a hypothetical conclusion can be explained and compared but never acted on.

### Forecast record and outcome record

A forecast is fixed at issuance with everything needed to score it later, and its outcome is a separate record. Table 2 lists the forecast record's fields.

| Field | Meaning |
| --- | --- |
| `forecast_id`, `schema`, `kind` | Unique immutable forecast identity, class and record version |
| `issued_at`, `as_of` | Recorded time of issuance and observation cutoff; prevent hindsight leakage |
| `basis` | Evaluation digest, retained bundle and policy/profile versions |
| `subject`, `target`, `horizon` | Stable subject and contract/goal revision, predicted observable quantity/event, units and observation deadline |
| `conditions`, `assumptions` | Explicit overlay/interventions, rates, capacity, estimates, exclusions, sources and validity conditions |
| `model` | Method/version, parameters, training-data cutoff, seed where needed and reproducible execution configuration |
| `prediction`, `uncertainty` | Conditional set/bound, point, quantiles, probability or distribution; no probabilistic precision without evidence |
| `score_spec` | Declared outcome selector, matching conditions, censoring and scoring rule/version fixed at issuance |
| `retention_refs` | Required immutable inputs for later scoring/replay |

_Table 2. The forecast record. Fixing the scoring rule and observation cutoff at issuance is what prevents hindsight from improving the score._

The outcome record cites forecast ID, observed basis and timestamp, match/eligibility verdict, observed target, censoring/invalidating conditions and score under the originally declared rule. Do not edit the forecast. Correct a mistake with a superseding record and score separately; distinguish retraining from rewriting predictions. Keep all scored forecasts, including misses, subject to approved retention; retain referenced history beyond receipt rotation (#262). Missing historical inputs or observations are explicit unavailable cases. Figure 3 shows the life of one forecast.

```mermaid
stateDiagram-v2
    [*] --> Issued: record basis, assumptions, model and score_spec
    Issued --> Superseded: superseding record corrects a mistake
    Issued --> Awaiting: horizon not yet reached
    Awaiting --> Matched: outcome satisfies declared conditions
    Awaiting --> Mismatched: conditions failed or scope changed
    Awaiting --> Censored: cancelled, still open or unobserved
    Matched --> Scored: append outcome record with score
    Mismatched --> [*]: retained, not scored as a match
    Censored --> [*]: retained with reason
    Scored --> [*]
```

_Figure 3. The life of one forecast (conceptual). The forecast record never changes; outcomes, mismatches, censoring and corrections are all appended as new records._

Two append-only records, written at different times, are what let Taskalisk learn from its own misses.

### Effort versus elapsed duration

Effort and elapsed delivery time measure different things and are calibrated by different models. `.size_hours` is an estimate of work effort, not automatically wall-clock time from first commit to merge. A task may spend most of its elapsed life awaiting CI, review, release, human decisions or a resource. For effort calibration use comparable active worker/person effort observations with a declared accounting method and units (agent slot-hours/person-hours are not automatically interchangeable). Do not invent missing activity intervals; mark effort unobserved. A second model may forecast elapsed delivery time using admission-to-settlement/merge intervals, with named start/end semantics. Record queue, active execution, suspension, verification, review and publication intervals separately where observable; do not add overlapping intervals as if serial. Legacy records may provide first-commit-to-merge *cycle time* with that label, but not proof of effort. Do not label time spent in GitHub state as actual labor. Figure 4 shows the case from Table 5's fixture: two hours of effort inside a twelve-hour elapsed life.

```mermaid
gantt
    title Effort versus elapsed time for one task (illustrative)
    dateFormat HH:mm
    axisFormat %H:%M
    section Active effort
    Implementation (2h effort)     :active, e1, 09:00, 2h
    section Waiting
    CI queue and run (10h)          :w1, after e1, 10h
    section Elapsed
    Admission to merge (12h cycle)  :c1, 09:00, 12h
```

_Figure 4. Two hours of effort inside a twelve-hour elapsed life (illustrative). Calibrating `.size_hours` against the twelve-hour cycle would overstate effort sixfold._

Preserve estimate at admission or the predeclared prediction point; later splits/re-estimates do not rewrite original forecasts. Track cancelled, superseded, still-open, scope-changed and unobserved tasks as distinct censored or ineligible outcomes. Report coverage and exclusions; evaluating only fast merged tasks creates survivorship bias. Use same task-type, estimate band and worker/resource definition when comparing groups; don't mix incompatible policy eras silently.

Keeping effort and elapsed time apart is what makes either one calibratable.

### Scoring and intervention analysis

Each prediction type has a predeclared scoring rule, and intervention analysis compares modeled scenarios without promising dates. Table 3 lists the initial scoring policy.

| Prediction type | Initial scoring policy |
| --- | --- |
| Conditional frontier set | Exact set/derivation equivalence against evaluator for same assumed basis; later-world comparison only if all declared conditions and scope match |
| Point duration/cost | Signed error, absolute error, MAE across matched samples; show count, units and baseline |
| Quantile/interval | Pinball loss for declared quantiles; empirical coverage plus interval width (or proper interval score at declared level) |
| Binary risk event | Brier score, with calibration and sample count; compare with a simple base-rate predictor |
| Scheduling lower bound | Check bound assumptions; violation is a model/measurement challenge, not an automatic estimate error |

_Table 3. Initial scoring policy by prediction type. Every empirical score is reported with its sample count and a simple baseline, so a model has to beat something trivial to count._

An observed world with changed scope or failed conditions does not validate or invalidate an unrelated scenario; report condition mismatch and retain record. For uncertainty-aware empirical forecasts, predeclare scoring and use held-out chronological evaluation rather than fitting and scoring the same history. Recalibration yields a new model version with comparison against simple baselines. Refuse numerical confidence when sample quality is insufficient.

Intervention analysis compares hypothetical release availability, worker/CI capacity, pending decisions, task decomposition or verification optimization. Critical-path work estimates and resource bounds are lower bounds under declared assumptions, not a finish promise. Simulate schedules only with explicit dependencies, resource capacities, queue/phase behavior and failure/rework assumptions. For policies that change worker selection, counterfactual outcome is modeled, not recorded historical fact; do not claim exact replay. Forecasts can prioritize proposals, but never grant admission or relax verification. Budget-aware scheduling uses #260 through actual admission authorities, not forecast capacity.

Scores judge models honestly, and interventions inform proposals without ever acting as authority.

## MUST / SHOULD / COULD / DON'T

These normative rules summarize the design in four strengths. They use MUST, SHOULD and COULD as a formal contract.

### MUST

The mandatory rules keep forecasts recorded, isolated and honestly scored.

- Record forecast identity, immutable basis, explicit conditions, model version, subject/horizon, target units and scoring specification before the outcome is known.
- Isolate hypothetical data by type and namespace; reject it at all real observation, settlement and authority inputs.
- Use the canonical planning/settlement predicate semantics, including release gates and unknowns; no assumption from producer closure under a verified profile.
- Score only comparable outcomes; preserve mismatches/censoring and avoid hindsight, estimate rewriting and survivorship bias.
- Keep effort and elapsed delivery metrics distinct; retain inputs and original predictions for audit.

An implementation that breaks any of these produces forecasts that cannot be trusted or judged.

### SHOULD

The recommended rules set the order of work and how uncertainty is shown.

- Start with deterministic frontier deltas, then report calibration against comparable measured history with baseline, coverage and sample size.
- Report uncertainty, model assumptions and resource bounds in intervention scenarios; version models and use chronological backtesting before adoption.
- Explain forecasts and compare interventions via RFC 0013/0017 without promoting hypothetical conclusions to facts.

Departing from these needs a recorded reason.

### COULD

The optional extensions add richer models once enough observations exist.

- Add stochastic simulation, Monte Carlo delivery ranges, resource bottleneck analysis and calibrated goal risk, once enough observations exist.
- Compare hypothetical scheduling policies under the same recorded workload model and propose narrowly scoped experiments before policy changes.

Each extension stays inside the hypothetical namespace and the same scoring rules.

### DON'T

The prohibitions name the shortcuts that would turn a forecast into false authority or false accuracy.

- Do not dispatch from a predicted frontier, promise a date from a lower bound, or claim a model predicted a future it was trained on.
- Do not infer effort from first-commit-to-merge elapsed time or omit failed/unmerged work from calibration without stating censoring.
- Do not silently convert a changed future into a matching outcome, or rewrite prior forecasts to improve apparent accuracy.

Each prohibited shortcut would make a forecast look better or more authoritative than it is.

## Verification and rollout

The proposal is verified with fixtures that pin isolation, effort accounting and scoring, and rolled out in four slices. Table 4 lists the fixtures and their expected results.

| Fixture | Expected result |
| --- | --- |
| Assume A's required obligation settles, B depends only on it | B newly ready under declared conditions, with assumption witness |
| Assume upstream implementation settles but release is still absent | Consumer remains blocked on delivery |
| No assumptions | Same semantic frontier as recorded evaluation |
| Unknown subject, contradictory overlay or unsupported profile | Typed refusal or unknown; no invented facts |
| Hypothetical result passed to real plan, settlement or dispatch | Rejected at boundary |
| Task waited 10h for CI after 2h active effort | Distinct 2h effort and elapsed/cycle-time metrics; no conflation |
| Task cancelled or scope changed before outcome | Censored/ineligible with reason, not discarded or recorded as zero effort |
| Synthetic duration/risk predictions with known outcomes | Reproducible scores from predeclared rules, original records unchanged |
| New actual observations not available at forecast issuance | Cannot leak into prediction basis or training cutoff |
| Counterfactual conditions did not occur | Condition mismatch, not scored as a matched prediction |

_Table 4. Verification fixtures. They pin the isolation boundary, the effort/elapsed split and the scoring of only matching outcomes._

First slice: read-only isolated deductive command and type-boundary tests; record conditional assumption/result with versioned Parley schema. Second: capture or identify comparable observed effort and cycle-time data, report calibration with exclusions and legacy estimate semantics. Third: statistical/risk/economic models only after calibration and retention; evaluate against simple baselines. Fourth: intervention comparisons and scheduling simulation in RFC 0015. Existing `budget-plan` (RFC 0005), weighted critical-path profile, receipts and bundles remain anchors, not independent forecast authorities.

The first slice is exact and read-only, so it can ship before any model exists.

## Decisions formerly open

The questions an earlier draft left open are now settled as follows. Define effort and elapsed delivery separately as above; do not report effort calibration without measurements. Keep forecast and score records under archive retention (#262), with outcome matching and scoring fixed at issuance. Use the initial measures in the scoring table; other methods need a versioned rule and comparable baselines. Agent budgets enter modeled capacity explicitly, and actual dispatch still requires real #260/claim admission. Exact CLI/schema encoding remains a versioned implementation decision.

Only the exact CLI and schema encoding remains open, as an implementation decision.

## SENSEI WISDOM™

The maintainer's closing reflection states the idea behind the design. A forecast is a promise to be judged later, not a permission slip from the future. A deduction is exact only under its assumptions. A model that is never scored is an opinion generator with a decimal point.

Recording and scoring is what separates a forecast from an opinion.

## COOL IDEAS™

These ideas are candidates for later work, not part of this proposal's commitments.

- **Intervention oracle:** compare a human decision, upstream release, extra worker and CI optimization by modeled marginal delivery improvement, with uncertainty and remaining bottlenecks.
- **Forecast scorecard:** compare model versions with simple baselines over chronological windows, including misses, missing observations and censored outcomes.
- **Critical-path slack and scenario envelopes:** show which tasks tolerate delay under stated resource assumptions and how a release forecast changes the envelope.
- **Speculative architecture planning:** compare candidate ADR-derived DAGs before adoption; preserve rejected alternatives as hypotheses, never as executable intent.

Each would build on the forecast and outcome records defined above.

## Appendix A. Glossary

The terms in Table 5 are used with these meanings throughout the RFC.

| Term | Meaning |
| --- | --- |
| Forecast | A recorded claim about a future or hypothetical outcome, with its basis, assumptions, model and scoring rule |
| Assumption overlay | A typed set of hypothetical facts evaluated alongside a recorded basis, never merged into it |
| Deductive forecast | A conditional conclusion that follows exactly from stated inputs under the canonical evaluator |
| Outcome record | A later, separate record of what was observed and how the forecast scored |
| Censored outcome | A forecast whose subject was cancelled, changed, still open or unobserved at the horizon |
| Effort | Active work on a task, in declared units such as person-hours or agent slot-hours |
| Elapsed delivery time | Wall-clock time between named start and end events, including waits |
| Cycle time | First commit to merge in legacy records; a labeled elapsed measure, not effort |

_Table 5. Glossary. The split between effort, elapsed time and cycle time carries most of the calibration design._

These definitions follow the settlement vocabulary of #263 where they overlap.

## Appendix B. Prior art

The proposal builds on planning features Taskalisk already ships. Table 6 lists what it takes from each.

| Source | What this RFC takes |
| --- | --- |
| `.size_hours` and the weighted critical-path profile | The effort estimate that calibration measures, and a lower bound for scheduling forecasts |
| RFC 0005 and `budget-plan` | Cumulative merge-budget evaluation on one bundle, an anchor for scheduling scenarios |
| Recorded bundles and `--from-bundle` replay | The pinned basis every forecast is evaluated against |
| Parley receipts | Append-only records for forecasts and outcomes |

_Table 6. Prior art. Every anchor already exists; the RFC adds recording and scoring around them._

The scoring rules themselves come from standard forecast verification, listed in Appendix C.

## Appendix C. References

The scoring rules in Table 3 are standard forecast-verification measures; these sources define them.

[^1]: [1] G. W. Brier, "Verification of forecasts expressed in terms of probability," *Monthly Weather Review*, vol. 78, no. 1, pp. 1–3, 1950. Defines the Brier score used for binary risk events.

[^2]: [2] T. Gneiting and A. E. Raftery, "Strictly proper scoring rules, prediction, and estimation," *Journal of the American Statistical Association*, vol. 102, no. 477, pp. 359–378, 2007. Defines proper scoring rules, including the quantile (pinball) loss and interval score used for quantile and interval forecasts.

The Brier score[^1] and the quantile and interval scores[^2] are the measures Table 3 names.
