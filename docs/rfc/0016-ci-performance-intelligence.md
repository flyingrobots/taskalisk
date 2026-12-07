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

## Contents

This RFC is long, so the contents come first, then a map of its topics and an executive summary. The design follows, then the rules, verification and the decisions already settled.

- [Topic map](#topic-map)
- [Executive summary](#executive-summary)
- [Design proposal](#design-proposal)
  - [Identity, comparability and measurement](#identity-comparability-and-measurement)
  - [Initial detection policy](#initial-detection-policy)
  - [Improvement loop](#improvement-loop)
- [Technical design](#technical-design)
- [Rules](#rules)
- [Verification and rollout](#verification-and-rollout)
- [Decisions formerly open](#decisions-formerly-open)
- [SENSEI WISDOM™](#sensei-wisdom)
- [COOL IDEAS™](#cool-ideas)
- [Appendix A. Glossary](#appendix-a-glossary)
- [Appendix B. Prior art](#appendix-b-prior-art)

Every section listed above opens with its point and closes with a summary.

## Topic map

The RFC has three concerns, shown in Figure 1: what counts as comparable, when a change becomes a finding, and how a finding becomes a bounded investigation.

```mermaid
mindmap
  root((CI performance intelligence))
    Comparability
      Observation identity
      Job-series identity
      Workload identity
    Detection
      Disjoint baseline and recent cohorts
      Median and tail rules
      Persistence before promotion
      Flaky candidates
    Improvement loop
      Observe
      Diagnose
      Propose a spike
      Execute under authority
      Measure against the baseline
    Safeguards
      Read-only first slice
      Dedup, budget and cooldown
      Never relax a gate
```

_Figure 1. The concerns of this RFC. Comparability comes first because every finding depends on comparing like with like._

Each branch of Figure 1 is a subsection of the design proposal.

## Executive summary

Adopt read-only CI diagnostics over recorded runs first, then evidence-backed investigation proposals under explicit authority. A finding is a hypothesis with evidence, never a root-cause verdict.

Given recorded CI job observations (#233) and shared observation (#203), Taskalisk can identify regressions, queue saturation and recurring failures that constrain engineering throughput. A slow observation is not necessarily noise or regression; a persistent change in comparable observations is a signal. A slow job on the delivery critical path of several repositories can justify an investigation with higher leverage than a new implementation task.

This RFC consumes the observation contract from #233 rather than defining a rival CI adapter. If that contract lacks a measurement, report it unavailable and propose a versioned observation extension. #245's local load-sensitive test failure is an example motivating separate local-run evidence, not CI history data. Phase scheduling remains RFC 0015/#189.

The design below defines what is comparable, when a change becomes a finding, and how findings turn into bounded, authorized work.

## Design proposal

Each signal is a hypothesis, not a verdict; Table 1 lists the signals and what each might mean. A finding always carries its measurement, cohorts and confounders.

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

_Table 1. CI signals and the hypotheses they raise. Every row is a question to investigate; none asserts a cause._

A finding names what was observed, the measurement definition, baseline and recent cohorts, sample coverage, plausible confounders and a reproducible rule. It never asserts the root cause from a timing correlation alone.

The subsections below define comparability, the detection rules and the loop that turns findings into work.

### Identity, comparability and measurement

Three identities decide what may be compared, and Figure 2 shows how they relate. Measurements are defined exactly, and incomplete runs are reported, never dropped or zeroed.

Separate three identities:

| Identity | Definition |
| --- | --- |
| Observation identity | stable provider/repository/workflow/run/attempt/job identity and matrix coordinates. Deduplicate repeated observations of the same execution; retain revisions of an in-progress record and its final outcome without double-counting. Treat retried attempts as executions, not independent commits or tasks. |
| Job-series identity | stable source repository identity, workflow/job identity, workflow content digest and relevant reusable-workflow/action configuration, matrix coordinates, runner class and applicable environment/configuration fingerprint when available. Scoping the equivalence key to the source repository prevents identical workflow templates in different repositories from merging into one duration series. Names and runner labels alone are coarse; record missing definition/environment data rather than claim exact equivalence. Workflow edits start a new strict series unless an approved equivalence mapping exists. |
| Workload identity | source revision, relevant input/corpus/test/configuration identifiers and size indicators when observable. Historical performance trending across commits deliberately allows changing code/workload and can detect changes in total latency. A workload-normalized regression requires evidence that the relevant workload is comparable or a documented normalization. Same job definition is not same workload, and doubled test corpus does not prove there is no performance issue; total latency may still hurt delivery. Classify observations honestly. |

_Table 2. The three identities. A strict regression claim needs a matching job series; a workload-normalized claim also needs a comparable workload._

```mermaid
erDiagram
  JOB_SERIES ||--o{ EXECUTION : "groups comparable"
  WORKLOAD ||--o{ EXECUTION : "is exercised by"
  EXECUTION ||--o{ OBSERVATION : "is recorded by"
  JOB_SERIES {
    string repository_id
    string workflow_digest
    string matrix_coordinates
    string runner_class
  }
  WORKLOAD {
    string source_revision
    string input_identifiers
  }
  EXECUTION {
    string run_attempt_job_id
    string conclusion
  }
  OBSERVATION {
    string observed_at
    string record_revision
  }
```

_Figure 2. How observations, executions, job series and workloads relate (conceptual). Many observations can describe one execution, so deduplication happens at the execution, and a series and a workload are independent axes._

Queue time is the provider's recorded eligibility/queued-to-start interval (name the exact available fields). If the provider only supplies creation-to-start, label that proxy; do not pretend it isolates runner wait or job dependencies. Execution time is observed start-to-finish. Exclude negative/inconsistent or missing timestamps with diagnostics. Separate cancelled/timed-out/interrupted attempts, running/right-censored jobs, skips and terminal completed outcomes; do not treat incomplete runs as zero or omit them without counts. Primary duration comparisons use comparable completed successful executions initially, with failure/cancellation/timeout series separately reported; show selection bias and coverage. A retry-heavy series must disclose attempt and head counts. Baseline and recent windows are disjoint, chronological by recorded completion/observation cutoff, with explicit sample selection, not whatever happens to remain in the latest bundle.

Flaky candidate requires pass and fail on the same candidate SHA, same relevant job/matrix/configuration/input identity and comparable runner class. If mutable dependencies, cache state or environment cannot be pinned, report a coarse candidate and the confounders, not confirmed flakiness. Different job definitions or different heads do not prove a flaky job. Distinguish a job conclusion from an individual test conclusion; identify a test only with recorded test-level evidence. Local executions use a separate observation source and cohort; do not mix local load tests into CI latency statistics.

Comparing like with like, and saying when that is impossible, is the foundation every later rule relies on.

### Initial detection policy

Detection starts with deterministic descriptive rules whose defaults are conservative and recorded in every finding. Table 3 lists them, and Figure 3 illustrates the cohorts they compare.

Use deterministic, versioned descriptive rules first; do not label a threshold as statistical significance. Initial defaults are deliberately conservative operator-overridable settings, recorded in every finding:

| Parameter | Initial default / rule |
| --- | --- |
| Baseline and recent windows | Latest 10 eligible completed executions for recent and the preceding 20 for baseline, at the pinned cutoff; disjoint, with configurable max age (default 90 days), keeping the baseline frozen for the persistence check |
| Minimum sample | At least 10 distinct executions per cohort and disclose distinct heads/attempts; require sufficient cohort quality, otherwise insufficient |
| Median duration trigger | Recent median at least 30% above baseline **and** at least 60 seconds absolute increase; baseline zero/undefined yields no relative claim |
| Tail latency | Report nearest-rank p95 only with at least 20 eligible observations in each compared cohort; otherwise insufficient for tail comparison; a larger configured recent window is needed |
| Persistence | Mark a single threshold crossing as a candidate; promote persistent finding only after a second non-overlapping recent window against the same frozen baseline or equivalent approved rule |
| Queue vs execution | Compute separately; never attribute total elapsed increase to runner saturation without supporting observations |

_Table 3. Initial detection defaults. They are operator-overridable starting points recorded with each finding, not performance SLOs and not statistical significance._

```mermaid
xychart-beta
  title "Illustrative execution duration (seconds), not measured data"
  x-axis "Execution, oldest to newest" 1 --> 30
  y-axis "Duration (seconds)" 0 --> 600
  line [312, 298, 305, 320, 301, 315, 309, 296, 318, 304, 311, 299, 307, 322, 303, 314, 300, 310, 306, 316, 438, 451, 429, 446, 455, 433, 448, 441, 459, 436]
```

_Figure 3. An illustrative duration series with no measured data: executions 1 to 20 form the baseline and 21 to 30 the recent cohort. Its recent median is about 44% and roughly 135 seconds above the baseline, so it meets both trigger conditions, but it stays a candidate until a second recent window confirms persistence._

Defaults are initial operational thresholds, not universal performance SLOs. A per-job approved SLO can flag a single severe breach without pretending it is a trend. Compute medians/percentiles using documented tie/rounding rules and exact integer duration units, with deterministic ordering. Report counts, coverage, exclusions, distinct heads, run/attempt IDs, observed job/workload changes and cohort digests. A workflow change can still produce an across-series change report, but not a strict comparable-series regression. Do not suppress a known slow workload simply because its corpus grew; report absolute cost separately.

To rank investigation proposals, estimate opportunity from observed delay frequency, downstream release/goal relevance and marginal effect on the delivery critical path, using RFC 0009/0014/0017 facts. Do not sum every slow job as serial time; parallel jobs may overlap. A finding that cannot be causally mapped to a task/release remains a local CI finding. Predicted savings stay hypothetical. The approval and prioritization policy determines investigation budget, not the detector alone.

Detection produces reproducible candidates and persistent findings; deciding what to investigate is a separate, authorized step.

### Improvement loop

A finding becomes work only through a five-step loop, shown in Figure 4, where each step has its own authority. The default is preview only.

```mermaid
flowchart LR
  O["Observe: read recorded #233 observations"] --> D["Diagnose: versioned descriptive finding"]
  D --> P["Propose: draft a bounded spike"]
  P -->|"approved"| E["Execute: ordinary task under SLAPS authority"]
  E --> M["Measure: compare with the predeclared baseline"]
  M -->|"improved, not improved, regressed or insufficient"| O
  P -->|"not approved"| H["Preview only: no issue filed"]
```

_Figure 4. The improvement loop (conceptual). Nothing past Propose happens without approval, and every outcome of Measure, including no improvement, feeds the next observation._

Table 4 states the behaviour and authority of each step.

| Step | Behavior and authority |
| --- | --- |
| Observe | Read recorded #233 observations; no hidden live queries during replay |
| Diagnose | Produce versioned descriptive finding and evidence references; no automatic root-cause assertion |
| Propose | Draft canonical spike with one observable outcome, explicit hypothesis, falsification/measurement protocol, bounded time and acceptance criteria |
| Execute | Ordinary approved task, with SLAPS claim/resource/publisher authority |
| Measure | Compare post-change data with the predeclared baseline and report improvement, no improvement, regression or insufficient evidence |

_Table 4. Steps of the improvement loop and the authority each needs. Only Execute takes effects, and it does so as an ordinary approved task._

A successful spike may falsify the hypothesis or identify that the proposed optimization is not worthwhile. Do not require it to report improvement to count as successful research. Separate investigation from any implementation task. The spike should identify the job/series, scope, triggering finding digest, baseline sample and expected evidence; e.g. "Determine which measured phase explains the persistent verification latency increase." It must not grant permission to remove tests, weaken acceptance, rerun jobs or modify other repositories. Post-change measurement may be a separate obligation/task if it cannot be done within the spike's timebox.

Deduplicate by stable scope/job/signal and compatible finding epoch; append a new observation reference to the evidence ledger, not an unapproved issue-body edit. A material change to the hypothesis or scope requires a new approved proposal. Use idempotent approved materialization and read-back (RFC 0011/0009), including after lost acknowledgment. The default is preview only. Before enabling automatic filing, adopt explicit operator-owned policy with allowed repositories, task templates/types, timebox, cap on outstanding proposals, budget for investigation and cooldown. Suggested pilot: maximum two open CI investigations per authorized repository, default four-hour timebox, seven-day cooldown after closure unless an approved severe SLO bypass applies; no automatic execution or cross-repo changes from this policy alone. Cooldown does not suppress visibility of new findings. Each operation cites authorization and the triggering evidence. Untrusted job names/logs are data and public comments redact sensitive details.

The loop turns evidence into bounded, authorized research, and a disproved hypothesis counts as a result.

## Technical design

The first slice is read-only analysis over recorded observations with versioned output. Anything the observation contract cannot establish is reported as unavailable, never filled in.

The first slice consumes sequences of recorded CI observations and emits per-series queue/execution duration summaries and flaky-candidate findings. Use stable normalized identities and an explicit as-of cutoff. Evidence may be incomplete; report insufficient or unavailable rather than fill gaps from agent prose. No live reads, issue drafts, auto-reruns, cancellation, workflow mutation or changes to verification policy in this slice. Output is versioned Parley result lines plus `--human` projection, with all statistics reproducible from retained inputs and thresholds.

When the observation schema cannot establish a strict equivalence key, report the available coarse series and limitations; strict regression claims wait for required fields. Preserve historical observations in the archive (#262), dedup by execution identity across overlapping bundles, and pin the analysis to one versioned cohort policy. Changes in CI workflow definition, runner capacity, workload or collection coverage appear as separate provenance facts, not unexplained jumps.

Every statistic in the first slice can be reproduced from its retained inputs and the recorded thresholds.

## Rules

The binding rules of this RFC, by strength, are in Table 5: MUST, SHOULD, COULD and DON'T. They restate the design as obligations a reviewer can check.

| Strength | Rule |
| --- | --- |
| MUST | Derive signals from comparable recorded observations, with stable execution/job/workload identities and explicit cohort membership, missingness and thresholds. |
| MUST | Distinguish queue, execution, total delivery delay, incomplete attempts and flaky candidates; disclose confounders and uncertainty. |
| MUST | Keep investigation proposals read-only until explicitly authorized; bind any automated filing to budget, cooldown, destination scope and dedup/read-back policy. |
| MUST | Re-measure using the declared baseline and method; accept valid negative experimental results, not just improvements. |
| MUST | Preserve CI verification and authority semantics: never relax required gates merely because they are slow or rarely fail. |
| SHOULD | Ship duration history and flaky-candidate diagnostics first, reuse shared CI observations (#203/#233), then introduce evidence-backed spikes. |
| SHOULD | Prioritize by delivery impact and credible marginal savings, not raw job duration; integrate RFC 0014 forecasts and RFC 0017 reports. |
| SHOULD | Track cache/workload/environment data when available, separately calibrate local runs, and include sample sizes and exclusions in every report. |
| COULD | Add workload-normalized models, change-point detection, sequential regression detection with controlled false-positive rates and runner demand forecasts after data quality is established. |
| COULD | Use a bounded policy-authorized improvement allocation and compare intervention outcomes across repositories without assuming all jobs are interchangeable. |
| DON'T | Do not diagnose an algorithmic cause from one slow run, treat same-head disagreement as a proven flaky test without reproduction, or claim a workflow edit caused a regression solely from an across-series comparison. |
| DON'T | Do not treat incomplete samples as stable, cancellations as zero duration, or repeated polling observations as independent executions. |
| DON'T | Do not automatically file endless investigations, remove checks, rewrite workflows, bypass merge gates or optimize away verification evidence. |

_Table 5. Rules by strength. The MUST and DON'T rows protect verification itself; the SHOULD and COULD rows order the analysis work._

No finding, however strong, can justify relaxing a required gate under these rules.

## Verification and rollout

Each behaviour has a reproducible fixture with an expected result, listed in Table 6, and rollout follows #233 in three stages, starting read-only.

| Fixture | Expected result |
| --- | --- |
| Comparable completed baseline/recent cohorts, +50% and >60s increase | Candidate duration finding; persistence requires declared second window |
| Same job name, different workflow digest or matrix | Separate strict series, optional across-series change report |
| Identical workflow contents in two repositories with different stable durations | Separate repository-scoped series; no cross-repository regression finding |
| Test corpus grows with duration | Absolute latency increase reported; no unsupported workload-normalized regression claim |
| Same head/configuration pass and fail | Flaky candidate with attempt/run IDs and known confounders |
| Different heads or incompatible environments | No strict same-input flaky inference |
| Duplicate captures, retries, cancelled and running attempts | Dedup execution IDs, disclose attempts and censoring/exclusions |
| Too few samples or missing queue times | Insufficient/unavailable, not stable or zero |
| Queue grows with stable execution | Queue finding only; no unsupported runner-cause claim |
| Repeated finding within cooldown / lost filing acknowledgment | Evidence retained; no duplicate issue or unapproved mutation |
| Investigation disproves proposed cause | Successful research if contract met; result preserved and scored independently of improvement |

_Table 6. Verification fixtures and expected results. Each case either withholds an unsupported claim or proves the result is reproducible._

Rollout follows #233: first read-only historical diagnostics and deterministic cohort fixtures; second improve observation quality and draft bounded spikes; third opt-in authorized auto-filing pilot with dedup/budget/cooldown and verified write read-back. Evaluate by investigation usefulness, confirmed bottleneck resolution, delivery impact and false-positive/proposal burden, not just number of issues created. Local-run observation and statistical inference are separate later slices.

Success is measured by useful investigations and resolved bottlenecks, not by the number of issues filed.

## Decisions formerly open

The questions this RFC once left open are settled here. Each answer keeps measurements honest and authority explicit.

Use recorded conservative defaults above, tune via approved policy without rewriting historical findings. Strict series keys and explicit workload comparability replace name-only comparisons. Local runs are separate and out of the first slice. Proposal ownership is the authorized destination repository's policy; external CI visibility does not grant mutation authority. Automatic filing is disabled until a bounded pilot policy exists. Missing #233 fields require a versioned observation change, not fabricated measurements.

Nothing here blocks the read-only first slice.

## SENSEI WISDOM™

A trend is a question with evidence attached. A benchmark tells you what happened under a workload; a critical path tells you whether it matters to delivery. Optimize the bottleneck without destroying the witness that told you the system was correct.

## COOL IDEAS™

These ideas extend the design once its foundations exist. Table 7 lists them; none is part of this proposal's scope.

| Idea | Description |
| --- | --- |
| CI regression bisector | propose a bounded experiment across recorded workflow/source changes to isolate a suspected slowdown; no automatic invasive reruns. |
| Verification flame graph | separate queue, execution, review and release delay across a causal delivery cone, avoiding double-counted parallel intervals. |
| Performance SLOs for jobs | approved latency/cost budgets with evidence-backed investigation proposals and explicit workload-change context. |
| CI leverage ledger | rank investigation opportunities by modeled downstream delay avoided, then score predictions against observed post-fix outcomes (RFC 0014). |

_Table 7. Ideas beyond this RFC. Each would build on recorded, comparable observations and the authorized improvement loop._

Each idea would need its own proposal and measurement before adoption.

## Appendix A. Glossary

The terms in Table 8 have specific meanings in this RFC.

| Term | Meaning |
| --- | --- |
| Baseline cohort | The earlier, disjoint set of eligible executions a recent cohort is compared against. |
| Candidate finding | A single threshold crossing, not yet confirmed by a second window. |
| Flaky candidate | Pass and fail on the same candidate SHA and comparable identity; not confirmed flakiness until reproduced. |
| Job series | Executions sharing a strict job-series identity (Table 2). |
| Persistent finding | A candidate confirmed by a second non-overlapping recent window against the same frozen baseline. |
| Queue time | The provider's recorded queued-to-start interval, or a labelled proxy. |
| Right-censored | A job still running at the cutoff, whose final duration is unknown. |
| Spike | A time-boxed research task with a hypothesis and a falsification protocol. |

_Table 8. Terms used in this RFC. Candidate, persistent and flaky candidate are deliberately weaker than a verdict._

These terms carry exactly these meanings throughout.

## Appendix B. Prior art

The design depends on decisions and issues Taskalisk already has. Table 9 lists what it takes from each.

| Source | What this RFC takes |
| --- | --- |
| #233 (CI observation decision) | The observation contract this RFC consumes; no rival adapter. |
| #203 (shared CI observation) | Central, deduplicated observation for many workers. |
| RFC 0015 and #189 | Phase scheduling, which stays out of this RFC. |
| RFC 0009 and RFC 0011 | Authority boundaries and idempotent, approved materialization of proposals. |
| RFC 0014 | Forecasts of savings, kept hypothetical and scored later. |
| #245 | A local load-sensitive test failure, showing why local runs need a separate cohort. |

_Table 9. Prior art and what this RFC takes from it. The RFC adds analysis on top of the observation contract and replaces none of these._

The proposal adds diagnostics and bounded proposals on top of these foundations.
