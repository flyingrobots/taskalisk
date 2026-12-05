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

**Editor's Edition — ENHANCE; approve as revised.** Adopt historical CI diagnostics and proactive investigation proposals. Separate comparable-job series from comparable workloads, distinguish latency from causation, and require reproducible statistics, anti-flood controls and explicit authority. The first slice observes and diagnoses; it does not change CI or file issues.

## Summary

Given recorded CI job observations (#233) and shared observation (#203), Taskalisk can identify regressions, queue saturation and recurring failures that constrain engineering throughput. A slow observation is not necessarily noise or regression; a persistent change in comparable observations is a signal. A slow job on the delivery critical path of several repositories can justify an investigation with higher leverage than a new implementation task.

This RFC consumes the observation contract from #233 rather than defining a rival CI adapter. If that contract lacks a measurement, report it unavailable and propose a versioned observation extension. #245's local load-sensitive test failure is an example motivating separate local-run evidence, not CI history data. Phase scheduling remains RFC 0015/#189.

## Design proposal

| Signal | Hypothesis, not verdict |
| --- | --- |
| Execution duration increases | Workload growth, code regression, runner or cache changes |
| Queue duration increases | Capacity, contention or triggering policy |
| Tail latency increases with stable median | Intermittent resource pressure or heterogeneous executions |
| Pass and fail under comparable inputs | Flaky candidate, environment or dependency instability |
| Cache hit rate falls | Cache identity or configuration drift, if measured |
| One matrix leg dominates wall time | Partition imbalance or environment-specific work |
| CI repeatedly holds a release | Verification is on a critical delivery path |
| Expensive job rarely produces a unique diagnostic | Investigation of verification efficiency, not grounds for removing a gate |
| Superseded runs repeatedly cancel | Potential triggering or scheduling waste; some cancellation may be beneficial |

A finding names what was observed, the measurement definition, baseline and recent cohorts, sample coverage, plausible confounders and a reproducible rule. It never asserts the root cause from a timing correlation alone.

### Identity, comparability and measurement

Separate three identities:

1. **Observation identity:** stable provider/repository/workflow/run/attempt/job identity and matrix coordinates. Deduplicate repeated observations of the same execution; retain revisions of an in-progress record and its final outcome without double-counting. Treat retried attempts as executions, not independent commits or tasks.
2. **Job-series identity:** stable repo and workflow/job identity, workflow content digest and relevant reusable-workflow/action configuration, matrix coordinates, runner class and applicable environment/configuration fingerprint when available. Names and runner labels alone are coarse; record missing definition/environment data rather than claim exact equivalence. Workflow edits start a new strict series unless an approved equivalence mapping exists.
3. **Workload identity:** source revision, relevant input/corpus/test/configuration identifiers and size indicators when observable. Historical performance trending across commits deliberately allows changing code/workload and can detect changes in total latency. A workload-normalized regression requires evidence that the relevant workload is comparable or a documented normalization. Same job definition is not same workload, and doubled test corpus does not prove there is no performance issue; total latency may still hurt delivery. Classify observations honestly.

Queue time is the provider's recorded eligibility/queued-to-start interval (name the exact available fields). If the provider only supplies creation-to-start, label that proxy; do not pretend it isolates runner wait or job dependencies. Execution time is observed start-to-finish. Exclude negative/inconsistent or missing timestamps with diagnostics. Separate cancelled/timed-out/interrupted attempts, running/right-censored jobs, skips and terminal completed outcomes; do not treat incomplete runs as zero or omit them without counts. Primary duration comparisons use comparable completed successful executions initially, with failure/cancellation/timeout series separately reported; show selection bias and coverage. A retry-heavy series must disclose attempt and head counts. Baseline and recent windows are disjoint, chronological by recorded completion/observation cutoff, with explicit sample selection, not whatever happens to remain in the latest bundle.

Flaky candidate requires pass and fail on the same candidate SHA, same relevant job/matrix/configuration/input identity and comparable runner class. If mutable dependencies, cache state or environment cannot be pinned, report a coarse candidate and the confounders, not confirmed flakiness. Different job definitions or different heads do not prove a flaky job. Distinguish a job conclusion from an individual test conclusion; identify a test only with recorded test-level evidence. Local executions use a separate observation source and cohort; do not mix local load tests into CI latency statistics.

### Initial detection policy

Use deterministic, versioned descriptive rules first; do not label a threshold as statistical significance. Initial defaults are deliberately conservative operator-overridable settings, recorded in every finding:

| Parameter | Initial default / rule |
| --- | --- |
| Baseline and recent windows | Latest 20 eligible completed executions for baseline, next 10 for recent, at the pinned cutoff; disjoint, with configurable max age (default 90 days) |
| Minimum sample | At least 10 distinct executions per cohort and disclose distinct heads/attempts; require sufficient cohort quality, otherwise insufficient |
| Median duration trigger | Recent median at least 30% above baseline **and** at least 60 seconds absolute increase; baseline zero/undefined yields no relative claim |
| Tail latency | Report nearest-rank p95 only with at least 20 eligible observations in each compared cohort; otherwise insufficient for tail comparison; a larger configured recent window is needed |
| Persistence | Mark a single threshold crossing as a candidate; promote persistent finding only after a second non-overlapping recent window against the same frozen baseline or equivalent approved rule |
| Queue vs execution | Compute separately; never attribute total elapsed increase to runner saturation without supporting observations |

Defaults are initial operational thresholds, not universal performance SLOs. A per-job approved SLO can flag a single severe breach without pretending it is a trend. Compute medians/percentiles using documented tie/rounding rules and exact integer duration units, with deterministic ordering. Report counts, coverage, exclusions, distinct heads, run/attempt IDs, observed job/workload changes and cohort digests. A workflow change can still produce an across-series change report, but not a strict comparable-series regression. Do not suppress a known slow workload simply because its corpus grew; report absolute cost separately.

To rank investigation proposals, estimate opportunity from observed delay frequency, downstream release/goal relevance and marginal effect on the delivery critical path, using RFC 0009/0014/0017 facts. Do not sum every slow job as serial time; parallel jobs may overlap. A finding that cannot be causally mapped to a task/release remains a local CI finding. Predicted savings stay hypothetical. The approval and prioritization policy determines investigation budget, not the detector alone.

### Improvement loop

| Step | Behavior and authority |
| --- | --- |
| Observe | Read recorded #233 observations; no hidden live queries during replay |
| Diagnose | Produce versioned descriptive finding and evidence references; no automatic root-cause assertion |
| Propose | Draft canonical spike with one observable outcome, explicit hypothesis, falsification/measurement protocol, bounded time and acceptance criteria |
| Execute | Ordinary approved task, with SLAPS claim/resource/publisher authority |
| Measure | Compare post-change data with the predeclared baseline and report improvement, no improvement, regression or insufficient evidence |

A successful spike may falsify the hypothesis or identify that the proposed optimization is not worthwhile. Do not require it to report improvement to count as successful research. Separate investigation from any implementation task. The spike should identify the job/series, scope, triggering finding digest, baseline sample and expected evidence; e.g. "Determine which measured phase explains the persistent verification latency increase." It must not grant permission to remove tests, weaken acceptance, rerun jobs or modify other repositories. Post-change measurement may be a separate obligation/task if it cannot be done within the spike's timebox.

Deduplicate by stable scope/job/signal and compatible finding epoch; append a new observation reference to the evidence ledger, not an unapproved issue-body edit. A material change to the hypothesis or scope requires a new approved proposal. Use idempotent approved materialization and read-back (RFC 0011/0009), including after lost acknowledgment. The default is preview only. Before enabling automatic filing, adopt explicit operator-owned policy with allowed repositories, task templates/types, timebox, cap on outstanding proposals, budget for investigation and cooldown. Suggested pilot: maximum two open CI investigations per authorized repository, default four-hour timebox, seven-day cooldown after closure unless an approved severe SLO bypass applies; no automatic execution or cross-repo changes from this policy alone. Cooldown does not suppress visibility of new findings. Each operation cites authorization and the triggering evidence. Untrusted job names/logs are data and public comments redact sensitive details.

## Technical design

The first slice consumes sequences of recorded CI observations and emits per-series queue/execution duration summaries and flaky-candidate findings. Use stable normalized identities and an explicit as-of cutoff. Evidence may be incomplete; report insufficient or unavailable rather than fill gaps from agent prose. No live reads, issue drafts, auto-reruns, cancellation, workflow mutation or changes to verification policy in this slice. Output is versioned Parley result lines plus `--human` projection, with all statistics reproducible from retained inputs and thresholds.

When the observation schema cannot establish a strict equivalence key, report the available coarse series and limitations; strict regression claims wait for required fields. Preserve historical observations in the archive (#262), dedup by execution identity across overlapping bundles, and pin the analysis to one versioned cohort policy. Changes in CI workflow definition, runner capacity, workload or collection coverage appear as separate provenance facts, not unexplained jumps.

## MUST / SHOULD / COULD / DON'T

### MUST

- Derive signals from comparable recorded observations, with stable execution/job/workload identities and explicit cohort membership, missingness and thresholds.
- Distinguish queue, execution, total delivery delay, incomplete attempts and flaky candidates; disclose confounders and uncertainty.
- Keep investigation proposals read-only until explicitly authorized; bind any automated filing to budget, cooldown, destination scope and dedup/read-back policy.
- Re-measure using the declared baseline and method; accept valid negative experimental results, not just improvements.
- Preserve CI verification and authority semantics: never relax required gates merely because they are slow or rarely fail.

### SHOULD

- Ship duration history and flaky-candidate diagnostics first, reuse shared CI observations (#203/#233), then introduce evidence-backed spikes.
- Prioritize by delivery impact and credible marginal savings, not raw job duration; integrate RFC 0014 forecasts and RFC 0017 reports.
- Track cache/workload/environment data when available, separately calibrate local runs, and include sample sizes and exclusions in every report.

### COULD

- Add workload-normalized models, change-point detection, sequential regression detection with controlled false-positive rates and runner demand forecasts after data quality is established.
- Use a bounded policy-authorized improvement allocation and compare intervention outcomes across repositories without assuming all jobs are interchangeable.

### DON'T

- Do not diagnose an algorithmic cause from one slow run, treat same-head disagreement as a proven flaky test without reproduction, or claim a workflow edit caused a regression solely from an across-series comparison.
- Do not treat incomplete samples as stable, cancellations as zero duration, or repeated polling observations as independent executions.
- Do not automatically file endless investigations, remove checks, rewrite workflows, bypass merge gates or optimize away verification evidence.

## Verification and rollout

| Fixture | Expected result |
| --- | --- |
| Comparable completed baseline/recent cohorts, +50% and >60s increase | Candidate duration finding; persistence requires declared second window |
| Same job name, different workflow digest or matrix | Separate strict series, optional across-series change report |
| Test corpus grows with duration | Absolute latency increase reported; no unsupported workload-normalized regression claim |
| Same head/configuration pass and fail | Flaky candidate with attempt/run IDs and known confounders |
| Different heads or incompatible environments | No strict same-input flaky inference |
| Duplicate captures, retries, cancelled and running attempts | Dedup execution IDs, disclose attempts and censoring/exclusions |
| Too few samples or missing queue times | Insufficient/unavailable, not stable or zero |
| Queue grows with stable execution | Queue finding only; no unsupported runner-cause claim |
| Repeated finding within cooldown / lost filing acknowledgment | Evidence retained; no duplicate issue or unapproved mutation |
| Investigation disproves proposed cause | Successful research if contract met; result preserved and scored independently of improvement |

Rollout follows #233: first read-only historical diagnostics and deterministic cohort fixtures; second improve observation quality and draft bounded spikes; third opt-in authorized auto-filing pilot with dedup/budget/cooldown and verified write read-back. Evaluate by investigation usefulness, confirmed bottleneck resolution, delivery impact and false-positive/proposal burden, not just number of issues created. Local-run observation and statistical inference are separate later slices.

## Decisions formerly open

Use recorded conservative defaults above, tune via approved policy without rewriting historical findings. Strict series keys and explicit workload comparability replace name-only comparisons. Local runs are separate and out of the first slice. Proposal ownership is the authorized destination repository's policy; external CI visibility does not grant mutation authority. Automatic filing is disabled until a bounded pilot policy exists. Missing #233 fields require a versioned observation change, not fabricated measurements.

## SENSEI WISDOM™

A trend is a question with evidence attached. A benchmark tells you what happened under a workload; a critical path tells you whether it matters to delivery. Optimize the bottleneck without destroying the witness that told you the system was correct.

## COOL IDEAS™

- **CI regression bisector:** propose a bounded experiment across recorded workflow/source changes to isolate a suspected slowdown; no automatic invasive reruns.
- **Verification flame graph:** separate queue, execution, review and release delay across a causal delivery cone, avoiding double-counted parallel intervals.
- **Performance SLOs for jobs:** approved latency/cost budgets with evidence-backed investigation proposals and explicit workload-change context.
- **CI leverage ledger:** rank investigation opportunities by modeled downstream delay avoided, then score predictions against observed post-fix outcomes (RFC 0014).
