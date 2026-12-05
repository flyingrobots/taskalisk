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

## Summary

Maintainers want Taskalisk to say what could happen next: which tasks become ready if a release ships, when a milestone could finish, and which intervention would help most. This RFC proposes forecasts as recorded claims about the future. Each forecast keeps its inputs, assumptions and model version, and is later scored against what happened, so Taskalisk can learn where its planning assumptions are wrong.

Two rules bound the proposal. A forecast never satisfies a prerequisite: a predicted release is not an available release. A forecast never grants authority to dispatch, merge or publish.

The first slice is a deductive forecast over a recorded bundle: "what becomes ready if these tasks settle". The second is calibration of `.size_hours` estimates against merged work. The source is the maintainer's direction of 2026-12-05: predictions must themselves be falsifiable, and predicted facts must never satisfy execution prerequisites.

## Design proposal

Forecasts differ in how much they assume. Table 1 separates the classes named in the maintainer's direction. The first two are conditional deductions with no uncertainty beyond their stated conditions; the rest depend on models and carry uncertainty.

| Class | Question | Kind |
| --- | --- | --- |
| Deductive | If these obligations settle, which tasks become ready? | Conditional deduction over the graph |
| Counterfactual | What would be ready if this release were available? | Conditional deduction over the graph |
| Scheduling | When could this milestone finish under a given resource budget? | Model with assumptions |
| Statistical | How long is this task likely to take? | Model with uncertainty |
| Risk | Which task is most likely to exceed its estimate? | Model with uncertainty |
| Economic | What will completing this milestone likely cost? | Model with uncertainty |

_Table 1. Forecast classes. Only the first two are deterministic given their conditions, so they come first._

Every forecast is a record with the fields in Table 2. The record is written when the forecast is made. The outcome and score are added later in a separate record, so the original is never edited.

| Field | Meaning |
| --- | --- |
| Basis | The snapshot used: a run ID with its bundle or record digest |
| Conditions | For deductive and counterfactual forecasts, the facts assumed (for example "flyingrobots/taskalisk#192 settles") |
| Assumptions | For models: rates, capacities, estimates and their sources |
| Model | The forecasting method and its version |
| Prediction | The forecast value or set |
| Uncertainty | A range or distribution, or "none" for deductions |
| Outcome | Added later: what was observed, with its basis |
| Score | Added later: how far the prediction was from the outcome, by a declared measure |

_Table 2. The forecast record. Keeping the original and adding the outcome later makes every forecast checkable._

A later use is intervention analysis: comparing the forecast effect of adding workers, adding CI capacity, deciding a pending decision issue, cutting a release, splitting a large task, or speeding up a slow verification job. Sometimes the answer will be that more workers change nothing because the dependency chain dominates; sometimes a short human decision unblocks much of the graph. That analysis is only as good as the models behind it, which is why scoring comes before it.

Forecasts are claims with recorded inputs and later scores, and they never act as facts or as permission.

## Technical design

The design builds on data Taskalisk already records and computes. Table 3 lists those pieces and how each is used.

| Existing piece | Use in forecasting |
| --- | --- |
| The compiled graph and frontier | Deductive and counterfactual forecasts: recompute readiness with assumed facts |
| `.size_hours` on tasks | Effort input for scheduling forecasts and the subject of calibration |
| The `taskalisk/weighted-critical-path/1` planning profile | Estimated-hours critical path, already reported beside the hop path |
| `budget-plan` (RFC 0005) | Measured capacity against prospective merges |
| Receipts and observation bundles | The basis of every forecast, and the later observation of outcomes |

_Table 3. Existing pieces that forecasting builds on. No new GitHub observation is needed for the first slice._

A deductive forecast takes a bundle and a set of assumed facts, such as "these issues are closed", and replays the plan with those facts applied. The result lists the tasks that would join the frontier, each with the assumption that admits it. The real plan is never changed: the forecast is a separate result under its own schema, clearly marked as hypothetical, so no consumer can mistake it for a plan.

Calibration compares each merged task's `.size_hours` with an observed duration. The observed duration must be defined carefully, for example from the first commit on the task branch to the merge, and recorded with its definition. Calibration reports bias by task type and size band. It never rewrites an issue's estimate: the original estimate stays, for accountability.

## Verification and rollout

The first slice is a deductive forecast command over a recorded bundle. The second is a calibration report. Table 4 gives reproducible cases.

| Case | Expected result |
| --- | --- |
| A bundle and the assumption "issue A closes", where B is blocked only by A | The forecast lists B as newly ready, citing the assumption |
| The same bundle and no assumptions | The forecast equals the recorded plan's frontier |
| An assumption naming an issue outside the graph | Refused, naming the issue |
| A forecast result fed to dispatch or to `plan` as an observation | Refused: forecasts are not observations |
| Calibration over a fixture of merged tasks with known durations | Reports bias per type and leaves every `.size_hours` unchanged |

_Table 4. Verification cases for the first two slices. All run offline from fixtures._

Statistical, risk and economic forecasts follow only after calibration shows how far estimates drift, because their models rest on the same inputs.

## Open decisions

These need agreement before the model-based classes are built.

| Question | Why it matters |
| --- | --- |
| How is a task's observed duration defined? | Calibration is meaningless without a stable definition |
| Where are forecast records and outcome records kept? | They outlive receipt retention if they are to be scored months later |
| Which scoring measure is used per class? | Interval forecasts and point forecasts are scored differently |
| Does agent usage budget enter scheduling forecasts? | flyingrobots/taskalisk#260 explores budget as a batch meter |

_Table 5. Open decisions for forecasting. The deductive first slice depends on none of them._

The deductive first slice can start now, because it needs only the graph and a bundle; calibration needs the duration definition settled first.
