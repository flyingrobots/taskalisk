---
title: Observatory reports and views
summary: Project progress reports, workstream pulses and analytics from the compiled plan and retained history, without any view recomputing readiness.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#234
  - flyingrobots/taskalisk#236
  - flyingrobots/taskalisk#237
  - flyingrobots/taskalisk#238
  - flyingrobots/taskalisk#228
---

# RFC 0017 · Observatory reports and views

## Summary

The DAG viewer (flyingrobots/taskalisk#234 to #238) shows the graph as it is now. Maintainers also need to see how work is moving: whether scope grew, which workstream stalled and why, where time goes, and how good the estimates were. The maintainer's direction of 2026-12-04 and 2026-12-05 names this the Observatory: a set of reports and views over the same compiled records. This RFC proposes the report catalogue, observable pulse states, the view set, and one narrow first slice: burn-up and workstream pulse computed over a sequence of retained bundles.

One rule governs every report: compile once, project everywhere. A view reads compiler output and recorded observations; it never recomputes readiness, rank, the critical path or completion on its own.

## Design proposal

Every report is a projection of recorded data with a stated question. Reports that compare time periods read historical snapshots; they never recompute yesterday from today's backlog, because a task split or re-estimated today would rewrite the past.

| Report | Question it answers |
| --- | --- |
| Burn-down | How much estimated work remains? |
| Burn-up | How much was accepted, against how much scope? |
| Workstream pulse | Is this initiative advancing, waiting, stalled or parked, and why? |
| Critical path and its delta | What sets the earliest finish, and did today's work shorten it? |
| Release debt | How much completed work waits for a release? (flyingrobots/taskalisk#230) |
| Verification debt | Which accepted claims lack required evidence? (flyingrobots/taskalisk#263) |
| Dependency report | What keeps otherwise eligible work from the frontier? |
| Parked inventory | What is deliberately held, and why? (flyingrobots/taskalisk#228) |
| WIP ageing | Which in-flight tasks stopped progressing? |
| Throughput and cycle time | How much is delivered per period, and how long does it take? |
| Resource utilization | Where is execution capacity spent? |
| Estimate calibration | How accurate were `.size_hours` estimates, by type? |
| Plan churn | How often do edges, scope and estimates change? |
| Design-document coverage | Which design obligations have no task? (RFC 0011) |

_Table 1. The report catalogue. Each report has one question and reads only recorded data._

Burn-up matters most for this backlog. In one day this session added more than twenty issues while merging three pull requests; a burn-down would show that as lost ground, while a burn-up shows accepted work rising and scope rising separately.

### Pulse states

A workstream pulse is derived from observable conditions only, never from an agent's own assessment. Each pulse carries its reason, the observation time and the evidence it rests on.

| Pulse | Observable condition |
| --- | --- |
| Advancing | Accepted work increased within the configured window |
| Executing | Work is in flight (a linked draft or ready pull request) and nothing was accepted in the window |
| Waiting | Every in-flight task waits on an external event: CI, review or a release |
| Stalled | No accepted work and no recorded progress beyond the inactivity threshold |
| Parked | Every open task is deliberately held |
| Unknown | The observations needed to decide are unavailable |

_Table 2. Pulse states. A process ID or a recent agent message never counts as progress._

### Views

Views group reports for a reader's job: DAG (milestones, dependencies, critical path), execution (workers, phases, CI and review), timeline (estimated and observed intervals), releases (gates, debt and demand), resources (pools, reservations and queues), evidence (receipts and provenance), analytics (throughput, latency, calibration) and decisions (pending approvals and proposed replans). The static, self-contained HTML snapshot from #236 stays the default because it works offline and can be attached anywhere. A live view is optional and reads the same records; it is never a second source of truth. Published views on GitHub keep decision 0004: they live in a generated comment, never in an issue body, and decision 0010's table board remains the board form. ADR 0017 on the unmerged `feat/taskalisk-ui` branch proposes a terminal interface and is a separate projection over the same records.

These rules let every report be reproduced from the same inputs by anyone who holds them.

## Technical design

The first slice is burn-up and workstream pulse over a sequence of retained bundles. A bundle (`plan --capture-bundle`) already records the observations a plan was compiled from, so a sequence of bundles is a history Taskalisk can replay without reading GitHub.

| Element | First slice |
| --- | --- |
| Input | Two or more captured bundles, ordered by capture time |
| Accepted work | Tasks closed as completed between captures, with their `.size_hours` as recorded at that capture |
| Scope | Open plus accepted tasks at each capture, with their estimates as recorded then |
| Workstream | A container's `.children`, or a native milestone where the compiler observes one |
| Pulse | Derived per workstream from Table 2, with the bundle IDs it rests on |
| Output | Result lines with a new schema, a `--human` table, and a `dag.json`-style data file for the viewer |

_Table 3. The first slice. Two numbers per capture and one pulse per workstream, each traceable to its bundles._

Accepted work in the first slice means GitHub closure as `completed`, because that is today's completion rule; when settlement (#263) lands, the report switches to settled outcomes and says which rule it used. A task closed as `not_planned` is removed from scope, not counted as accepted. An estimate missing at a capture counts as one hour, matching the weighted critical-path profile, and the report states how many estimates were missing.

## Verification and rollout

Each case is a set of fixture bundles with a known answer. Replaying the same bundles must give identical output.

| Case | Expected result |
| --- | --- |
| A task closed between two captures | Accepted rises by its estimate at the earlier capture |
| A task split after it was estimated | Earlier captures keep the original estimate |
| Three tasks added, none closed | Scope rises; accepted is flat; pulse is not advancing |
| A workstream whose only open task waits on CI | Waiting |
| A workstream with no change past the threshold | Stalled |
| A capture missing a required observation | Unknown, with the missing observation named |

_Table 4. Verification cases. Each protects history from being rewritten by today's backlog._

Rollout starts with the read-only report from retained bundles, then adds the remaining reports one at a time in the order of Table 1, each with its own schema and fixtures. Retaining bundles beyond the receipt retention count is a prerequisite for long histories; flyingrobots/taskalisk#262 proposes archiving instead of deleting.

## Open decisions

The catalogue raises questions the maintainer should settle before the later reports. The first slice needs only the window and threshold defaults.

| Question | Why it matters |
| --- | --- |
| How often bundles are captured | Pulse and burn-up resolution depend on it |
| Where history is retained | Receipt retention deletes old captures today |
| The inactivity threshold for Stalled | Too short flags normal review waits |
| Whether milestones or containers define workstreams | They can disagree; decision 0009 keeps milestones observational |
| Which reports are published on GitHub | Decision 0004 limits what a generated comment holds |

_Table 5. Open decisions. Each can be settled once the first slice shows real histories._

The first slice is useful on its own and leaves every later choice open.
