---
title: CI performance trends and improvement proposals
summary: Detect CI regressions and flakiness from recorded runs over time, and propose bounded, evidence-backed investigation tasks.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#233
  - flyingrobots/taskalisk#203
  - flyingrobots/taskalisk#245
  - flyingrobots/taskalisk#189
---

# RFC 0016 · CI performance trends and improvement proposals

## Summary

Once Taskalisk records CI observations (the decision in flyingrobots/taskalisk#233), it can watch how verification behaves over time and say when a slowdown, a flaky test or a queue is costing more than the code it protects. The maintainer's direction of 2026-12-05 is that a single slow job is noise, a steadily slowing job is a signal, and a slowing job on the critical path of several repositories is an engineering priority. This RFC proposes trend detection over recorded runs, a table of signals, and a loop that proposes small, time-boxed investigation tasks, but only proposes them until an operator policy authorizes more.

This RFC depends on #233 for what is observed and how it is recorded. It decides nothing about observation; it decides what Taskalisk concludes from a history of observations.

## Design proposal

Trends are computed only across equivalent runs. Two runs are comparable when they share the job definition, the workflow revision that defines it, the matrix coordinates and the runner class. A job that got slower because its test corpus doubled is not a regression, and the report must be able to tell the two apart by naming what changed between the baseline and the recent window.

| Signal | What it suggests |
| --- | --- |
| Execution duration rising across equivalent runs | An algorithmic or workload regression |
| Queue duration rising | Runner capacity or contention |
| p95 rising while the median holds | Intermittent contention |
| Repeated failures on equivalent inputs | Flakiness or an unstable environment |
| Cache hit rate falling | Cache invalidation or configuration drift |
| One matrix leg dominating total time | Uneven partitioning |
| CI repeatedly holding a release | Release verification design |
| High-cost jobs that rarely catch a failure | Low diagnostic yield |
| Superseded runs repeatedly cancelled | Wasteful triggering |

_Table 1. Signals and what each suggests. A signal opens a question; it never establishes a cause._

Each signal becomes a finding with the baseline window, the recent window, the measured values and the reason the runs were judged equivalent. Findings are observations and predictions of cost, never verdicts on code.

### The improvement loop

The loop has five steps: observe, diagnose, propose, execute, measure. Taskalisk performs the first three; execution is ordinary task work; measurement closes the loop by comparing the same signal after the change.

| Step | What happens | Authority |
| --- | --- | --- |
| Observe | Record runs as #233 decides | Read-only |
| Diagnose | Compute signals over equivalent runs | Read-only |
| Propose | Draft a spike from the canonical template, carrying the triggering observations, a reproducible baseline, a measurable outcome and a time box | A draft; filing follows *Propose, then apply* |
| Execute | A worker runs the spike like any task | The claim and lock authorities |
| Measure | Recompute the signal after the change and record the result on the spike | Read-only |

_Table 2. The improvement loop. Taskalisk drafts and measures; people or an explicit policy decide what is filed._

Three controls keep the loop from flooding the backlog. Deduplication matches a new finding to an open spike for the same job and signal and appends evidence instead of drafting a second issue. A configurable improvement budget caps how many proposals may be open at once. A cooldown suppresses a signal for a set period after its spike closes, so a fix is measured before it is judged. Until an operator policy explicitly authorizes low-risk investigation tasks, every proposal is a draft that a person approves.

This design lets Taskalisk point at the verification costs that slow its own throughput without granting it authority to change anyone's CI.

## Technical design

The first slice is per-job duration history and a flaky-candidate report over recorded runs. It is chosen because both need only data #233 will already record, both are useful on their own, and this session produced a real case: `runner::github_writer::tests::writer_posts_are_interrupted_at_credential_expiry` (flyingrobots/taskalisk#245) failed under machine load during several local runs and passed alone and in CI.

| Element | First slice |
| --- | --- |
| Input | A sequence of recorded CI observations from bundles; no live reads |
| Equivalence key | Job name, workflow file digest, matrix coordinates, runner label |
| Duration history | Per key, the median and p95 of queue and execution time in a baseline and a recent window, with the run IDs used |
| Flaky candidate | A test or job with both outcomes for one equivalence key and one head SHA |
| Output | Read-only result lines and a `--human` table; no drafts in this slice |
| Unavailable data | A key with too few runs is reported as `insufficient`, never as stable |

_Table 3. The first slice. It answers "what is getting slower, and what fails inconsistently?" from recorded evidence alone._

Equivalence uses the workflow file's content digest, not its path, so editing a workflow starts a new series rather than polluting the old one. A flaky candidate requires both outcomes on the same head, because different heads can legitimately differ. Results carry the run IDs they rest on, so any figure can be traced back to recorded runs. Local test runs are out of scope for the first slice; #245's local evidence came from worker reports, and recording local runs is a later question.

## Verification and rollout

Each case is a fixture of recorded runs with a known answer. Replaying the same fixture must give identical output.

| Case | Expected result |
| --- | --- |
| Equivalent runs, recent median 50% above baseline | A duration finding naming both windows and the runs |
| Same job, new workflow digest, longer runs | A new series; no regression reported |
| One head with a pass and a fail for the same job | A flaky candidate |
| Different heads, one pass and one fail | No flaky candidate |
| Three runs for a key when the minimum is five | `insufficient` |
| Queue time rising while execution time holds | A queue finding, not a duration finding |

_Table 4. Verification cases. Each guards against a confusion the maintainer's notes warn about._

Rollout follows #233. First, the read-only report. Second, drafted spikes with deduplication, budget and cooldown, filed only on approval. Third, if the maintainer adopts a policy, automatic filing of low-risk investigations within the budget. Each step is measured by whether proposed spikes closed with a measured improvement.

## Open decisions

The design leaves several thresholds and boundaries for the maintainer. Each can be settled after the first slice shows real data.

| Question | Why it matters |
| --- | --- |
| Window sizes and the minimum run count | Too small reports noise; too large hides recent regressions |
| The regression threshold | A fixed percentage ignores variance; a statistical test needs more runs |
| Whether local runs are recorded | #245 showed failures that CI never saw |
| Who owns a proposal in another repository | Taskalisk may observe CI it may not change |
| The improvement budget and cooldown values | They decide how much capacity investigation may consume |

_Table 5. Open decisions. None blocks the first slice._

The first slice can ship with conservative defaults and record enough to tune them later.
