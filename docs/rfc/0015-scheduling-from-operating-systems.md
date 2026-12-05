---
title: Scheduling policies from operating systems
summary: Borrow scheduler classes, wait channels, backpressure, ageing, task control blocks and wait-for graphs for executing Taskalisk work, without changing the issue DAG.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#189
  - flyingrobots/taskalisk#203
  - flyingrobots/taskalisk#192
  - flyingrobots/taskalisk#193
  - flyingrobots/taskalisk#246
  - flyingrobots/taskalisk#257
  - flyingrobots/taskalisk#258
  - flyingrobots/taskalisk#260
---

# RFC 0015 · Scheduling policies from operating systems

**Editor's Edition — ENHANCE; approve as revised.** Adopt OS-inspired scheduling at task and phase boundaries. Replace single-event waits with typed wait predicates, make wakeups hints rather than authorization, preserve claims across safe suspension, and introduce explicit backpressure and fairness policies. The first slice remains read-only.

## Summary

Taskalisk ranks a dependency-ready frontier and proposes a batch. SLAPS (RFC 0009) must coordinate work over time: allocate workers, suspend safely, wake on relevant observations, prevent verification queues from overwhelming the pipeline and recover after failures. The issue DAG remains a statement of semantic precedence. Execution policy and resource waits live beside it.

An agent is not an OS thread: it cannot be safely preempted at an arbitrary instruction or resumed from an assumed-consistent context. A lease is not a process and expiry is not proof that the old worker cannot publish. Preserve these distinctions throughout. #189/#203 provide phase scheduling and shared CI observation; #192/#193/#246 provide resource claims, eligibility and renewal; #257/#258/#260 cover merge ordering, host admission and agent budgets.

## Design proposal

| OS concept | Taskalisk meaning | Anchor |
| --- | --- | --- |
| Scheduler classes | Ranking and admission policy for work categories | Frontier ranking |
| Priority donation | Downstream urgency propagates along unsatisfied semantic prerequisites | Descendant/critical-path terms |
| Priority inheritance | Expedite a safe release of a contended resource | Git Locks authority |
| Wait channels | Typed conditions over execution observations | #189, #203 |
| Backpressure | Throttle new work when downstream capacity is constrained | RFC 0005, #257 |
| Ageing and shares | Prevent eligible tasks from indefinite starvation | New policy |
| Task control block | Durable operational record for an acquisition | ADR 0015 claim receipts |
| Capability matching | Fit workers to required task capabilities and risk | Operator agent settings |
| Circuit breakers | Bound retries, budget and failure impact | #14, #258, #260 |
| Wait-for graph | Diagnose live claim/resource waits | Git Locks observations |
| Simulation | Counterfactual policy evaluation | RFC 0014 and recorded bundles |

None of these mechanisms creates a semantic precedence edge. An actual newly discovered prerequisite follows the approved replan procedure in RFC 0009. The priority function is deterministic over captured policy and observations; time is an explicit observation, not an implicit clock read in the evaluator.

### Wait predicates and wakeups

A suspended activity declares a versioned predicate over one or more typed observation channels. The first slice supports a single CI or review condition; the extensible model can express `all`, `any` or an approved bounded composite. Do not assume all events can be reduced to one event: a phase may need both a review and CI, and either a resource becoming available or a cancellation may require attention. Distinguish **wake** (there is a reason to re-evaluate) from **predicate satisfied** (applicable facts establish the condition), and from **admitted** (current authority permits the next protected effect).

| Channel kind | Identity and condition |
| --- | --- |
| CI | Stable repo, candidate/head or merge-queue revision, required-check policy digest; relevant run/attempt/job observations; all required checks concluded for that basis |
| Review | Stable repo/PR identity, exact candidate revision and review policy; applicable review decision observed |
| Release | Named release and delivery predicate from #230/#231; current applicability |
| Resource | Configured authority and requested resource set; notification of change, not reservation grant |
| Approval | Exact approved action/proposal digest, authority and decision identity |

The first read-only result `taskalisk.wait` records acquisition/task, plan, wait predicate, subscription key(s), observed basis, status, conclusion and explanation. `fired` means the awaited event/condition is established, not that it passed acceptance: a failed required check may wake remediation; it never authorizes merge. `waiting` means a current required operation is in progress; `not_started` requires a complete applicable inventory that shows no run; `stale` means only an obsolete revision's evidence was seen; `unknown` means required observations are unavailable or incomplete. Include explicit terminal success/failure/cancelled/skipped conclusions rather than conflating them. Respect policy for required skipped checks. If the required check set is unknown, do not report all checks concluded.

Centralize observation through #203. Durable subscriptions retain last processed observation identity/cursor, generation, predicate and acquisition; deduplicate notifications and persist recovery state. Events may be delayed, duplicated, absent or out of order. Use bounded periodic authoritative reconciliation and freshness policy; on restart, re-observe rather than assuming the last event describes current state. Wake idempotently, re-evaluate against current authority, and avoid spawning duplicate workers. A webhook or process ID is never an authoritative grant. Provider events can be notification hints; an effect still needs verified read-back and current admission.

### Safe suspension and resume

At an approved phase boundary, checkpoint the worktree/branch, candidate head, accepted task contract and pending operations. Quiesce the worker and confirm it can no longer initiate protected effects before freeing its worker slot. Preserve task ownership through the claim authority; retain resources still required by the suspended phase, and release only phase-scoped reservations whose use has ceased. If quiescence, renewal or effect disposition is uncertain, hold and reconcile; do not hand off ownership or overlapping resources unsafely. Renewal, trusted publisher fencing and pending-effect barriers remain binding (RFC 0007/ADR 0015 and #193/#246).

Resume rechecks plan generation, body/contract, candidate, acquisition, authority, required resources and current wait disposition before launching. A saved model context is an optional performance optimization, never authority: refresh it with authoritative changes or start a fresh context with the recorded handoff. No arbitrary instruction-level preemption, no automatic destructive cleanup, no release-on-timeout recovery. A permanent wait or changed requirement becomes an explicit escalation/replan, not a hidden dead worker.

### Scheduler classes, priority and fairness

Class membership and policy are authorized operator settings or a versioned approved policy file. Issue declarations may provide non-authoritative hints. Initial classes: urgent, critical-path, normal, background, maintenance, human-gated. Human-gated tasks need the corresponding approval or decision, not a larger worker. Classes change rank among eligible tasks only. Eligibility and actual admission are non-negotiable.

- Priority donation propagates bounded downstream urgency backwards through currently unsatisfied witnessed prerequisites (including delivery gates). Use a deterministic capped maximum, not additive double-counting of the same downstream demand; deduplicate by goal/obligation and record donor paths. Initial policy stops at the selected goal/scope boundary and caps donation at its authorized priority class. Recompute when satisfaction or goal priorities change.
- Resource priority inheritance is a separate execution policy, and only affects resources/workers the operator controls. Expedite the holder's safe completion or release, never steal the resource or bypass claim fencing. If the provider cannot change priority, report inversion rather than pretend to control it.
- Ageing uses captured eligible wait time, capped rank boosts and configured minimum class shares; it never overrides authority, budgets or hard resource constraints. A share is a scheduling opportunity when feasible, not a promise that an impossible request runs. Borrow unused capacity without indefinitely denying a waiting class. Reserve progress for tasks needed to drain downstream queues.

Document deterministic tie-breaks, quota accounting windows, escalation and urgency rules. Default policy remains the current ranking until a measured trial authorizes a new one. No automatic ranking elevation merely because a task calls itself urgent.

### Backpressure and resource admission

Track queued, active and pending-effect counts by repo/scope and by CI/review/merge phase, with observation completeness. Bound new starts using configured high/low watermarks (hysteresis), host floors (#258), actual claim/lock resources (#192), and usage budgets (#260). A planner batch is advisory. Actual admission obtains grants atomically where supported and rolls back safely across authorities; predicted capacity is not a grant. If the downstream inventory is unknown, fail closed for admissions that rely on it. Preserve cleanup, remediation, safe release and finish-in-flight capacity so a full queue can drain. Do not use backpressure to stop the work that would relieve it. Treat provider CI capacity as observed unless an authorized control actually exists; no pretend priority control of hosted queues.

Optimize accepted and delivered outcomes, not the number of agents running or PRs opened. Under legacy profiles measure completed closures/merges explicitly as proxies, never verified settlement. Use actual queue/resource histories to calibrate policy rather than hand-picking attractive utilization percentages.

### Task control block and wait-for graph

A task control block is a durable operational projection keyed by task and acquisition, containing adopted plan/generation, contract digest, worker identity/capabilities, phase, actual reservation references, worktree/branch/PR/head, progress evidence, wait predicate/cursor, budget usage, pending-effect IDs and recovery pointers. Record transitions with source/authority references and sequence. Recover by reconciling the control block with authoritative claim, publisher and resource records; it cannot grant or renew ownership itself. Its cache may lag, but authority checks may not. Durable transitions and referenced evidence must survive receipt rotation.

Build a separate wait-for graph only from authoritative waits and held resources, with acquisition identities and observation times. Model multi-resource AND/OR waits and weighted capacities accurately. A cycle in a simplified projection is a potential deadlock, not proof when alternatives, future capacity or external events exist. Diagnose confirmed or possible deadlock with a witness and missing information. Keep atomic resource acquisition as the primary defense. Never automatically revoke locks, terminate workers or release ambiguous effects based on graph heuristics.

### Worker capabilities, breakers and simulation

Map task classes to approved worker capability/risk classes, not just model cost or task size. A short cryptographic change may need a stronger worker than a large mechanical edit. Escalation carries observed difficulty and consumes a bounded policy budget. Independent reviewers remain separate where required (RFC 0012). Circuit breakers use recorded failure/usage thresholds per task, pool or repository and distinguish retryable observations, deterministic verification failures, unknown writes and policy refusals. Open/half-open/closed transitions are explicit; recovery probes are bounded and authorized. An unknown write is reconciled, never blindly retried. Preserve safe ownership and allow authorized cleanup while new admissions are paused.

Simulation is a separate hypothetical evaluation under RFC 0014, not exact replay of a different execution history. Before adopting a policy, compare it with the current policy on comparable historical inputs and an opt-in bounded pilot. Predeclare gates: no authority/claim violations, no increase in starvation beyond policy bounds, no budget violation, and measured improvement or justified non-inferiority in verified delivery throughput and tail latency. Expose tradeoffs; do not hide regressions in a composite score.

## MUST / SHOULD / COULD / DON'T

### MUST

- Keep precedence, ranking, wait state, admission, execution and settlement separate; use RFC 0009's adoption and authority boundaries.
- Bind wait predicates to exact subject, current candidate, policy and observations; separate event arrival, condition satisfaction and permission.
- Use durable, idempotent wakeups and periodic reconciliation; preserve claim/pending-effect barriers across safe suspension and recovery.
- Apply configured hard limits, allow downstream queues to drain, and distinguish observed capacity from actual grants.
- Record scheduling inputs, decisions, exclusions and policy versions; use real authority for resource admission and keep historical/hypothetical records separate.

### SHOULD

- Ship shared read-only CI/review wait explanations before autonomous suspension; reuse #189/#203/#246 and existing claim paths.
- Prefer finishing in-flight work, bounded priority donation, feasible ageing/fair shares, and risk-aware worker matching under explicit policy.
- Expose wait-for witnesses, queue/phase latency, circuit state and task control blocks through RFC 0013/0017.
- Pilot and measure policies against predeclared safety, fairness, cost and delivery gates; maintain rollback capability.

### COULD

- Add event-driven subscriptions for releases/resources/approvals and goal-scoped scheduling budgets once the authority and observation foundations exist.
- Explore weighted fair queuing, adaptive watermarks, slack-aware scheduling, model-context reuse and policy simulation after profiling real workloads.

### DON'T

- Do not turn a transient wait or resource conflict into an issue edge; do not mistake a wake notification, process ID, forecast or lease expiry for ownership or permission.
- Do not preempt agents at arbitrary points, steal claims or blindly retry unknown effects; do not assume third-party runner controls.
- Do not optimize agent utilization at the expense of verified deliveries, or enable new scheduling policies solely because a toy simulation looks good.

## Verification and rollout

| Fixture | Expected result |
| --- | --- |
| Required current-head checks concluded with failure | CI wait fires with failure; remediation may be considered, merge remains refused |
| Older-head green / no run in complete inventory / failed inventory | Stale / not_started / unknown, respectively |
| Missing required check set or review policy | Unknown; no premature successful wake |
| Duplicate or missed event, coordinator restart | One effective re-evaluation; periodic reconciliation restores truth, no duplicate launch |
| Composite wait with one unsatisfied conjunct | Wake may occur but predicate remains unsatisfied |
| Suspension with unconfirmed worker shutdown or pending write | Claim/barrier held, no overlapping handoff or unsafe resource release |
| New plan/head or changed approval during suspension | Resume denied until reconciled under current basis |
| CI queue reaches high watermark | New work throttled; authorized completion/cleanup capacity retained; resumes below low watermark |
| Large task blocked on an unavailable resource | Ageing never bypasses admission; diagnostics explain wait |
| Diamond dependency donation / alternative resource waits | No double-counted urgency; possible vs demonstrated deadlock distinguished |
| Same recorded input/profile and clock observations | Identical ranking, wait and policy dispositions |

First slice: recorded CI/review wait report, no live polling or effects. Second: shared observations, durable subscriptions and phase-scoped suspension/renewal (#189/#203/#246), then controlled resume. Third: task control record and backpressure over #257/#258/#260 with bounded pilots. Fourth: classes/donation/ageing, worker matching, breakers and diagnostic wait-for graphs, each independently measured. Simulation never substitutes for a live safety witness. Existing #192/#193, trusted publisher and merge gates remain authoritative.

## Decisions formerly open

Class policy is approved operator configuration; bounded goal-scoped donation uses maximum urgency, not cumulative duplicated descendant counts. Watermarks are operator-owned settings with no universal hard-coded numbers; unknown required capacity holds relevant new admissions. Saved context is optional, always revalidated. Policy adoption gates include safety, fairness, budget and verified delivery, as above. The control block is a durable projection of authority and execution records; its storage implementation must support crash reconciliation and must not become a second claim authority. The read-only first slice does not wait on those transport details.

## SENSEI WISDOM™

The fastest scheduler is not the one that keeps every core busy. It is the one that finishes the most valuable valid work without exhausting the system that verifies it. A wakeup is a reason to look again, not permission to act.

## COOL IDEAS™

- **An epoll for engineering:** subscription-driven wakeups on observed predicates, with a journaled reconciliation cursor and no polling minions.
- **Priority inversion Observatory:** show exactly which held resource or low-priority upstream release delays an urgent goal, and propose safe interventions.
- **Minion hibernation:** checkpoint context and work, release costly compute only after verified quiescence, and wake with a minimal evidence delta.
- **Pipeline congestion controller:** adapt admission slowly from measured CI/review queue latency, bounded by hard capacity and fairness rules; compare with static policy in a controlled pilot.
