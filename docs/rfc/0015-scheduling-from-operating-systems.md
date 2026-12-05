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

## Summary

Taskalisk ranks a frontier and proposes a conflict-free batch, but it has no policy for running that batch over hours: which work waits, which work is woken, when to stop opening pull requests, and how to keep small tasks from starving large ones. The maintainer's direction of 2026-12-05 is to borrow tested ideas from operating-system schedulers for that execution layer, while the issue DAG stays a pure statement of precedence. This RFC catalogues those ideas, maps each to Taskalisk's existing pieces, and proposes one narrow first slice: wait channels for CI and review, evaluated over recorded observations.

The analogy has limits that this proposal keeps in view. A coding agent cannot be preempted at an arbitrary instruction and resumed later; it can only be asked to stop at a safe point, and its claim must survive the pause. Every policy here therefore works at task and phase boundaries, never inside a running agent.

## Design proposal

Each borrowed idea gets a Taskalisk meaning, an existing anchor, and an authority boundary. None of them adds an edge to the issue DAG: resource contention, waiting and priority live beside the graph, as doctrine 1 of the skill requires.

| Operating-system idea | Taskalisk meaning | Existing anchor |
| --- | --- | --- |
| Scheduler classes | Urgent, critical path, normal, background, maintenance and human-gated work, each with its own ranking policy | Ranking in `taskalisk.frontier_node` |
| Priority donation | An upstream task gains priority from the downstream work it blocks | `descendants` and `critical_path_depth` score terms |
| Priority inheritance | A low-priority holder of a contended resource is raised while urgent work waits for it | `.holds`, `.meters`, Git Locks |
| Wait channels | A suspended activity names the one event it waits for | Phase scheduling study flyingrobots/taskalisk#189 |
| Backpressure | New work is admitted only while CI and review keep pace | Merge budgets, RFC 0005 |
| Ageing and minimum shares | Low-priority work eventually runs | None yet |
| Task control block | One durable record per executing task | Claim receipts, ADR 0015 |
| Capability matching | A task class maps to a worker class; escalation needs evidence | Operator settings for agents |
| Circuit breakers and budgets | Repeated failure or cost stops one task, pool or repository | Retry budget, flyingrobots/taskalisk#14 |
| Wait-for graph | Who waits for whom right now, for claims and resources | Git Locks acquisitions |
| Simulation | A candidate policy replayed against recorded history | Bundles and evaluation records |

_Table 1. Operating-system ideas and their Taskalisk meaning. Every row acts beside the DAG; none creates a precedence edge._

The rest of this section states the rules the ideas must keep.

### Classes, donation and ageing

A scheduler class is an operator setting, never a `.` frontmatter key, because the format carries no authority (doctrine 9). Classes change ranking among ready tasks; they never make a blocked task ready. Priority donation flows backwards along unsatisfied prerequisites: a minor upstream task that blocks a release on the critical path ranks as if it carried that release's weight. Priority inheritance is a different mechanism on held resources and belongs to the executor, not the planner. Ageing raises a waiting task's rank with time, and a minimum share per class reserves a fraction of worker slots for background and maintenance work, so twenty small documentation tasks cannot occupy every slot while a foundational task waits, and the reverse.

### Wait channels and backpressure

Each suspended activity declares exactly one awaited event, such as a CI run attempt for a head SHA, a review decision for a head, a release becoming available (flyingrobots/taskalisk#230), a resource, or a human approval. Only activities whose channel fires are re-evaluated, and a periodic authoritative reconciliation recovers missed, duplicate or out-of-order events. Shared CI observation (flyingrobots/taskalisk#203) is the natural event source. Backpressure admits a new task only while the downstream queues (open pull requests awaiting CI, awaiting review, awaiting merge) are below configured bounds, and prefers finishing work in flight to opening more. The objective is merged, verified work, not agent utilization.

### Task control block and wait-for graph

The task control block is the durable record of one executing task: task identity, plan revision, acquisition identity, assigned worker, current phase, reservations, worktree and branch, linked pull request and head, last witnessed progress, awaited event, remaining budget, pending external effects and recovery information. It distinguishes claimed ownership, which only the claim authority grants (ADR 0015), from observed activity such as a process ID or a recent commit. The wait-for graph is built from task control blocks and lock acquisitions; it is separate from the intent DAG and is used to detect cycles among live claims. Atomic acquisition through Git Locks (flyingrobots/taskalisk#192) remains the first defence, so deadlock detection is a diagnostic, not a recovery mechanism.

### Capability matching, breakers and simulation

Capability matching assigns a task class to a worker class, for example mechanical documentation to a small model and security invariants to a large one, and lets a worker request escalation only with recorded evidence of difficulty. Circuit breakers stop the affected task, worker pool or repository after repeated failure, rising cost, API exhaustion or CI instability, and hold the claim rather than release it, because lease expiry does not prove an old worker has stopped its effects. Simulation replays a candidate policy against recorded history and reports completion time, cost, queue latency and starvation; it is a counterfactual and must never be confused with an exact replay of what happened.

These rules keep every policy advisory to the planner and enforceable only through the claim and lock authorities that already exist.

## Technical design

The first slice is wait channels for CI and review, evaluated over recorded observations. It was chosen over scheduler classes because this session's main cost was waiting, not ranking: on 2026-12-04 and 2026-12-05 workers repeatedly sat idle watching CI, one pull request had no CI run at all because it conflicted with `main`, and reviewers were started by hand after each run finished. Wait channels also need no new authority: they read observations Taskalisk can already record.

| Element | First slice |
| --- | --- |
| Channel kinds | `ci:<repo>@<head>` (all required checks concluded for that head) and `review:<repo>#<pr>@<head>` (a recorded review decision for that head) |
| Source | Recorded CI and review observations in a bundle; no live polling in this slice |
| Result | A read-only `taskalisk.wait` line per in-flight task: its channel, the latest observation, and whether the channel has fired |
| Distinct states | `fired`, `waiting`, `not_started` (no CI run exists for the head), `stale` (the observation is for an older head) |
| Authority | None. The report never starts, stops or merges anything |

_Table 2. The first slice. It turns "is anything ready to act on?" into a recorded, replayable answer without granting any authority._

Failure behaviour follows doctrine 4: an unavailable observation makes the channel `unknown`, never `fired`. A channel bound to one head never fires for another, so a green check on an older commit cannot wake a task. The slice adds one result schema and no frontmatter. Scheduler classes, donation and ageing follow as ranking terms once the slice shows which events dominate waiting time.

## Verification and rollout

The slice is verified against fixtures and against this repository's recorded history. Each case can be reproduced from a bundle.

| Case | Expected result |
| --- | --- |
| Required checks concluded for the current head | `fired` |
| Checks concluded only for an older head | `stale` |
| A conflicting pull request with no run for its head | `not_started`, not `waiting` |
| A review decision recorded for the current head | The review channel `fired` |
| An unavailable CI observation | `unknown` and a `gh.` error, never `fired` |
| Replay of the same bundle twice | Identical lines |

_Table 3. Verification cases for wait channels. Each distinguishes a state the executor must not confuse._

Rollout runs in three steps. First, the read-only report. Second, an executor that suspends a worker while its channel waits and keeps its claim, which needs phase-scoped reservations from flyingrobots/taskalisk#189 and renewal from flyingrobots/taskalisk#246. Third, ranking policies (classes, donation, ageing), each tried in simulation against recorded bundles before it is enabled. Host admission (flyingrobots/taskalisk#258) and an agent-budget meter (flyingrobots/taskalisk#260) come in through the same admission path. Evidence from this session supports both: free disk fell below its floor while six builds ran in parallel, and a provider usage limit stopped every worker at once. Merge ordering (flyingrobots/taskalisk#257) is a backpressure policy and is evaluated the same way.

The rollout keeps each step reversible until simulation shows a policy improves merged throughput.

## Open decisions

Several questions need agreement before anything past the first slice is built. They are listed so each can be settled on its own.

| Question | Why it matters |
| --- | --- |
| Where scheduler classes are declared | Frontmatter cannot carry authority; operator settings or a policy file are the candidates |
| How far donation propagates | Unbounded donation lets one release dominate every ranking |
| What backpressure bounds are, and who sets them | Too tight stalls work; too loose manufactures queues |
| Whether a suspended worker keeps its model context | A cheap resume needs it; a stale context risks acting on old state |
| Which simulation outputs gate adoption | Without a gate, simulation is a report nobody reads |
| How the task control block is stored | It must survive a crash and stay consistent with the claim receipt |

_Table 4. Open decisions. Each can be decided separately after the first slice runs._

These decisions belong with the maintainer; the first slice can ship before any of them is settled.
