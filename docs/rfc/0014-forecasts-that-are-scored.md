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

## Summary

Taskalisk should explore possible futures, explain interventions and learn from its own prediction errors. Every forecast records what was known, what was assumed, what was predicted and the model/version that produced it. A later observation and score are separate append-only records. Forecasts never establish a prerequisite, satisfy an acceptance contract or authorize any effect.

The first slice computes conditional frontier deltas over a recorded bundle using the real planning evaluator in a hypothetical namespace. The second calibrates duration/effort estimates using compatible observed quantities. #240, #263 and #260 supply related planning, settlement and budget semantics.

## Design proposal

| Class | Question | Nature of result |
| --- | --- | --- |
| Deductive | If these obligations settle, what becomes ready? | Conditional exact deduction under a fixed model and assumptions |
| Counterfactual | What would be ready if this release were available? | Hypothetical deduction with explicit basis and interventions |
| Scheduling | When could a milestone finish under resource constraints? | Bound or simulated estimate under stated scheduling assumptions |
| Statistical | How long will a task probably take? | Distribution/quantiles with uncertainty |
| Risk | Which task may exceed its budget? | Calibratable event probability |
| Economic | What will completion cost? | Model-based distribution or scenario, in explicit units |

Deterministic deductions are not empirical forecasts merely because the future might resemble their scenario. The conditional conclusion follows from the stated inputs; its assumptions may never occur. Test deductive correctness against the canonical evaluator, and score empirical prediction only when an outcome matches the forecast's declared subject, horizon and evaluation rule.

### Hypothetical world isolation

A forecast consumes a verified recorded observation/evaluation bundle and an explicitly typed assumption overlay. The overlay names actual graph identities and predicates (e.g. `settlement_satisfied(O-17, basis)` or `release_available(release_ref, delivery_contract)`) with no authority tokens. It is a separate hypothetical input type, not an edited real capture. For legacy profiles the overlay may assume issue closure with a conspicuous legacy label; in a settlement-aware profile closure is not satisfaction. Cross-repo delivery predicates are explicit, not inferred from assuming a producer completed.

Validate assumed facts for schema, scope, consistency with the stated counterfactual, graph constraints, and policy. A scenario deliberately replacing a recorded false fact must explicitly declare the intervention and its changed basis; a contradictory set of simultaneous assumptions is refused. Do not silently assume transitive closure, validity of evidence, a release's existence, or new resource grants beyond what the canonical evaluator derives. Use the same evaluator for readiness; no mutation, live observation, settlement emission, claim or approval. Produce a hypothetical result schema/namespace with provenance of every assumption and derived change; all real observation/dispatch/settlement readers must reject it. An optional `simulate` scheduler operates over similarly isolated inputs.

Report newly ready, no-longer-ready, unchanged, assumed satisfied, unknown, and remaining blockers. Preserve the difference between frontier and actual admissibility. No-assumption replay must match the recorded semantic evaluation under its recorded profile; if required inputs are missing, return explicit unknown/refusal, not an invented complete forecast. For changes in intent or policy, validate the candidate graph as a proposal and use a separate hypothetical plan identity.

### Forecast record and outcome record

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

The outcome record cites forecast ID, observed basis and timestamp, match/eligibility verdict, observed target, censoring/invalidating conditions and score under the originally declared rule. Do not edit the forecast. Correct a mistake with a superseding record and score separately; distinguish retraining from rewriting predictions. Keep all scored forecasts, including misses, subject to approved retention; retain referenced history beyond receipt rotation (#262). Missing historical inputs or observations are explicit unavailable cases.

### Effort versus elapsed duration

`.size_hours` is an estimate of work effort, not automatically wall-clock time from first commit to merge. A task may spend most of its elapsed life awaiting CI, review, release, human decisions or a resource. For effort calibration use comparable active worker/person effort observations with a declared accounting method and units (agent slot-hours/person-hours are not automatically interchangeable). Do not invent missing activity intervals; mark effort unobserved. A second model may forecast elapsed delivery time using admission-to-settlement/merge intervals, with named start/end semantics. Record queue, active execution, suspension, verification, review and publication intervals separately where observable; do not add overlapping intervals as if serial. Legacy records may provide first-commit-to-merge *cycle time* with that label, but not proof of effort. Do not label time spent in GitHub state as actual labor.

Preserve estimate at admission or the predeclared prediction point; later splits/re-estimates do not rewrite original forecasts. Track cancelled, superseded, still-open, scope-changed and unobserved tasks as distinct censored or ineligible outcomes. Report coverage and exclusions; evaluating only fast merged tasks creates survivorship bias. Use same task-type, estimate band and worker/resource definition when comparing groups; don't mix incompatible policy eras silently.

### Scoring and intervention analysis

| Prediction type | Initial scoring policy |
| --- | --- |
| Conditional frontier set | Exact set/derivation equivalence against evaluator for same assumed basis; later-world comparison only if all declared conditions and scope match |
| Point duration/cost | Signed error, absolute error, MAE across matched samples; show count, units and baseline |
| Quantile/interval | Pinball loss for declared quantiles; empirical coverage plus interval width (or proper interval score at declared level) |
| Binary risk event | Brier score, with calibration and sample count; compare with a simple base-rate predictor |
| Scheduling lower bound | Check bound assumptions; violation is a model/measurement challenge, not an automatic estimate error |

An observed world with changed scope or failed conditions does not validate or invalidate an unrelated scenario; report condition mismatch and retain record. For uncertainty-aware empirical forecasts, predeclare scoring and use held-out chronological evaluation rather than fitting and scoring the same history. Recalibration yields a new model version with comparison against simple baselines. Refuse numerical confidence when sample quality is insufficient.

Intervention analysis compares hypothetical release availability, worker/CI capacity, pending decisions, task decomposition or verification optimization. Critical-path work estimates and resource bounds are lower bounds under declared assumptions, not a finish promise. Simulate schedules only with explicit dependencies, resource capacities, queue/phase behavior and failure/rework assumptions. For policies that change worker selection, counterfactual outcome is modeled, not recorded historical fact; do not claim exact replay. Forecasts can prioritize proposals, but never grant admission or relax verification. Budget-aware scheduling uses #260 through actual admission authorities, not forecast capacity.

## MUST / SHOULD / COULD / DON'T

### MUST

- Record forecast identity, immutable basis, explicit conditions, model version, subject/horizon, target units and scoring specification before the outcome is known.
- Isolate hypothetical data by type and namespace; reject it at all real observation, settlement and authority inputs.
- Use the canonical planning/settlement predicate semantics, including release gates and unknowns; no assumption from producer closure under a verified profile.
- Score only comparable outcomes; preserve mismatches/censoring and avoid hindsight, estimate rewriting and survivorship bias.
- Keep effort and elapsed delivery metrics distinct; retain inputs and original predictions for audit.

### SHOULD

- Start with deterministic frontier deltas, then report calibration against comparable measured history with baseline, coverage and sample size.
- Report uncertainty, model assumptions and resource bounds in intervention scenarios; version models and use chronological backtesting before adoption.
- Explain forecasts and compare interventions via RFC 0013/0017 without promoting hypothetical conclusions to facts.

### COULD

- Add stochastic simulation, Monte Carlo delivery ranges, resource bottleneck analysis and calibrated goal risk, once enough observations exist.
- Compare hypothetical scheduling policies under the same recorded workload model and propose narrowly scoped experiments before policy changes.

### DON'T

- Do not dispatch from a predicted frontier, promise a date from a lower bound, or claim a model predicted a future it was trained on.
- Do not infer effort from first-commit-to-merge elapsed time or omit failed/unmerged work from calibration without stating censoring.
- Do not silently convert a changed future into a matching outcome, or rewrite prior forecasts to improve apparent accuracy.

## Verification and rollout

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

First slice: read-only isolated deductive command and type-boundary tests; record conditional assumption/result with versioned Parley schema. Second: capture or identify comparable observed effort and cycle-time data, report calibration with exclusions and legacy estimate semantics. Third: statistical/risk/economic models only after calibration and retention; evaluate against simple baselines. Fourth: intervention comparisons and scheduling simulation in RFC 0015. Existing `budget-plan` (RFC 0005), weighted critical-path profile, receipts and bundles remain anchors, not independent forecast authorities.

## Decisions formerly open

Define effort and elapsed delivery separately as above; do not report effort calibration without measurements. Keep forecast and score records under archive retention (#262), with outcome matching and scoring fixed at issuance. Use the initial measures in the scoring table; other methods need a versioned rule and comparable baselines. Agent budgets enter modeled capacity explicitly, and actual dispatch still requires real #260/claim admission. Exact CLI/schema encoding remains a versioned implementation decision.

## SENSEI WISDOM™

A forecast is a promise to be judged later, not a permission slip from the future. A deduction is exact only under its assumptions. A model that is never scored is an opinion generator with a decimal point.

## COOL IDEAS™

- **Intervention oracle:** compare a human decision, upstream release, extra worker and CI optimization by modeled marginal delivery improvement, with uncertainty and remaining bottlenecks.
- **Forecast scorecard:** compare model versions with simple baselines over chronological windows, including misses, missing observations and censored outcomes.
- **Critical-path slack and scenario envelopes:** show which tasks tolerate delay under stated resource assumptions and how a release forecast changes the envelope.
- **Speculative architecture planning:** compare candidate ADR-derived DAGs before adoption; preserve rejected alternatives as hypotheses, never as executable intent.
