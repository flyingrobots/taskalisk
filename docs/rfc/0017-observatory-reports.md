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

**Editor's Edition — ENHANCE; approve as revised.** Establish the Observatory as a faithful projection of versioned compiled records and retained history. Add explicit report scope, stable cohort accounting, non-overlapping pulse rules, and separate historical delivery from current proof applicability. Do not count disappearing issues as completed work or splice incompatible completion semantics into one chart.

## Summary

The DAG viewer (#234–#238) shows a compiled graph. The Observatory extends it with progress, workstream pulses, historical analytics, execution, releases, evidence and decisions. #228 covers parked inventory; #230 release debt; #263 settlement; RFC 0011 design coverage; RFC 0013 queries; RFC 0014 predictions/calibration; RFC 0015 execution and RFC 0016 CI trends. The self-contained HTML viewer remains the portable default; a live or terminal UI is another projection, not another planner.

The governing rule is compile once, project everywhere. A report evaluator may aggregate authoritative historical records using versioned report rules; no renderer may independently derive readiness, rank, critical path, settlement or availability. The same report values appear in Parley output, Markdown, static HTML and any terminal interface.

## Design proposal

| Report | Question and required distinction |
| --- | --- |
| Burn-down | Remaining estimated effort at each captured scope; distinguish changed scope and re-estimation |
| Burn-up | Historical accepted deliveries vs changing scope; separately show current verified applicability |
| Workstream pulse | Observable progress, waiting, blocking, deferral and missing data |
| Critical path / delta | Compiler-provided logical or modeled delivery path, under matching semantics |
| Release debt | Verified/legacy completed work with a named unsatisfied delivery obligation (#230) |
| Verification debt | Required obligations missing applicable evidence; distinguish legacy closure, stale, refuted and contested (#263) |
| Dependency report | Witnessed blockers, ambiguity and exclusions from frontier/admission |
| Parked inventory | Deliberate holds and reason, distinct from runtime waits (#228) |
| WIP ageing | Time since observed meaningful progress, by phase and applicable basis |
| Throughput and cycle time | Accepted/delivered outcomes per period, elapsed intervals by defined start/end semantics |
| Resource utilization | Observed occupancy/grants, waits and available capacity, not inferred agent activity |
| Estimate calibration | Comparable effort vs estimate; elapsed cycle time separate (RFC 0014) |
| Plan churn | Scope, edge, contract and estimate changes with identities and cause |
| Design coverage | Mapping vs verified obligation coverage and waivers (RFC 0011) |
| CI performance | Recorded latency/queue, flaky candidates and intervention history (RFC 0016) |

Each report specifies a question, units, population, observation cutoff, completeness, semantics version and derivation. Never mix task counts and estimated hours without labeling units. Forecasts use an unmistakably hypothetical projection and are not plotted as actual accepted work.

### Snapshot and cohort semantics

A plan bundle records the observations used to compile it; a normal planning closure seeded from open issues does not necessarily include every previously closed or removed node. Do not infer acceptance, cancellation or scope removal from disappearance between two graph snapshots. A historical report needs a stable declared report scope and explicit inventory completeness/membership evidence (e.g. an approved workstream container's children, a scoped milestone inventory including closed issues, or an archived project cohort), plus observation records for historical members. If existing bundles omit these facts, the first slice accepts only fixtures/bundles with sufficient inventory or reports partial/unknown; add a versioned report-scope capture adapter before claiming complete live reporting. Do not silently re-query GitHub during historical replay.

Use stable repository and issue/requirement identities, not title or mutable repo path. Record authoritative repository alias mappings. Snapshot identity includes capture/as-of time, observation scope, inventory coverage, plan/evaluation digest, planning profile, report rule version, and evidence references. Order by recorded capture time with stable tie-breaks; detect duplicate snapshots, noncomparable scope changes and impossible timestamps. No interpolation of missing captures as actual observations. The first snapshot establishes observed baseline, not a claim about when earlier work was accepted. Archive history before receipt pruning (#262); missing required records remain visible.

### Burn-up and historical accounting

Report both task counts and estimated effort where supported, with the original estimate at the relevant transition recorded. The first legacy slice uses GitHub `completed` closure observations as **legacy completed proxies**, not verified settlement. It may compute a legacy burn-up line under the captured legacy profile. In settlement-aware profiles, acceptance requires the applicable approved settlement judgment (#263); release/delivery is separately measured when required. A closed issue lacking evidence is not counted as verified. Never relabel a legacy line as verified or combine it with a verified line without a clearly marked semantic break; publish separate series or a re-evaluation under a named compatible policy and retained evidence, labeled as retrospective.

Define a report cohort as the observed approved scope of distinct executable task/obligation identities (and release units when explicitly included as a separate kind); grouping containers are not executable work. Deduplicate overlapping memberships in aggregate totals. A task closed as `not_planned` is removal/abandonment, not accepted work. A task reopened or a proof challenged does not erase a historical acceptance event. Show current applicable verified scope separately, including stale/refuted/contested debt and newly required remediation. A task re-settling after a proof invalidation is a re-verification event, not a duplicate first delivery of the same obligation identity/revision. Distinguish a genuinely changed contract/revision with new scope from rework of an unchanged contract.

For the first slice use an explicit accounting ledger with `scope_added`, `scope_removed`, `estimate_changed`, `accepted`, `acceptance_applicability_changed`, and `identity_replaced` events. Derive only observed transitions and cite source snapshots/events; interval-censor events known only between captures. Scope at a snapshot uses its recorded approved membership and weights. Credit historical first acceptance once at the last recorded estimate before the transition (if unavailable, disclose the fallback). Keep accepted credits fixed historically. Later re-estimation of open work affects scope/remains, not prior accepted credits. A split replaces the parent's remaining scope with children's estimates in an explicit delta; it never grants accepted credit to the parent unless a prior acceptance was actually observed. If previously accepted work is removed from current scope, show removal/revocation separately; cumulative historical credit and current scope may diverge, so display a reconciliation bridge or separate panels rather than manufacture a monotone percentage. A useful burn-up has visible scope added/removed, estimate changes and accepted deliveries.

Use 1h fallback for missing `.size_hours` only in an explicitly labeled legacy estimated-effort projection, matching the weighted critical-path profile; always report missing count and whether fallback was applied. Provide task-count view even when hours are unavailable. Never invent observed labor from estimates. Current remaining effort is a projection of current unsettled scope; historical accepted effort is not actual hours spent. Calibration follows RFC 0014.

### Pulse states

A pulse is a versioned summary of observed conditions, not a subjective status or agent heartbeat. Default progress window is 24h and inactivity threshold 72h, measured against recorded as-of time; operator settings may override and must be captured. Distinguish meaningful progress (witnessed candidate changes relevant to a task, passed required phase, settlement, delivery) from process existence, generic comments and repeated polling. Accepted work increase in the legacy first slice is labeled legacy closure-derived; verified profiles use settlement. Report both primary state and supporting counters/secondary reasons so one productive task does not hide five blocked tasks.

Evaluate primary states in the following deterministic order; when required observations cannot establish a state, use `Unknown` unless a prior rule is positively established with its necessary scope coverage and explicitly disclose missing data. An empty known scope is separate from unknown scope.

| Primary pulse | Observable condition |
| --- | --- |
| Unknown | Required scope, identity, observation freshness or state evidence is insufficient to classify; never a fabricated healthy pulse |
| Empty | Complete known scope has no executable work |
| Complete | All current required outcomes satisfied under named profile, no open obligation; legacy label if closure-derived |
| Parked | Every remaining executable task deliberately deferred, with reasons; not ordinary dependency blocking |
| Advancing | At least one accepted delivery in the progress window; show blocked/waiting counts alongside it |
| Stalled | Remaining non-deferred work lacks meaningful progress beyond threshold and is not merely in a known healthy bounded wait; overdue wait/no-run may be stalled with explicit cause |
| Waiting | All remaining actionable work is waiting on named external events (CI/review/release/resource/approval) within applicable policy, with no active progress phase |
| Executing | At least one task has an observed active execution/progress phase, or a legacy in-flight PR proxy explicitly labeled; not just a worker PID |
| Ready | At least one task on the derived frontier, no active phase/accepted progress condition above |
| Blocked | Remaining work has known unsatisfied prerequisites or policy holds, no ready/active work; name blockers |

If a complete inventory establishes a mixed state, retain its per-state counts and reason for precedence. A known external wait that exceeds its allowed threshold becomes an overdue-wait/stalled diagnostic, not silently healthy. Unknown wait evidence is not a healthy bounded wait. In the first slice, linked PR state can be reported as legacy in-flight proxy; if CI/phase data is absent, report wait/execution details unknown rather than infer exact phases. No recent acceptance alone is insufficient to call work stalled: require a known elapsed inactivity interval and applicable observation coverage. For newly created work the window starts from its observed scope/admission point. A state may be unknown even though some counters can be computed; display those partial facts separately. A pulse carries workstream identity, membership source, basis bundle IDs, rule version, window/threshold, reason codes and evidence refs.

### Workstreams and views

A workstream is an approved reporting scope, preferably explicit container membership (including nested executable descendants under defined traversal rules). Native milestones are optional observational groupings keyed by repository identity plus milestone ID. They may disagree; report this rather than quietly union them or create edges. Provide a named scope selector, detect invalid/ambiguous membership and deduplicate shared tasks in global totals. Milestones organize the UI; they never create semantic edges. Release nodes are typed delivery gates, not milestones.

The views: DAG (declared/reduced graph, release gates, milestones, compiler-derived frontier and critical paths); execution (agents, phases, CI/review and holds); timeline (observed intervals and separately marked predictions); releases (debt and demand); resources (claims, capacity and queues); evidence (receipts, proof cones, counterexamples); analytics (burn-up/down, throughput, latency, calibration, plan churn); decisions (proposals, approvals, unresolved ambiguity). Use canonical report/query records and full provenance links. A selected network or filter operates on the compiled graph; no view derives new eligibility. Preserve exact original graph witnesses even if presentation dims or hides nodes.

The default portable artifact remains #236's self-contained static HTML with Pele-rendered SVG, local search, focus/pan/zoom, ancestor/descendant selection, keyboard accessibility, status/critical-path filters and verified GitHub links opening in a new tab. Group by namespaced milestone, distinguish parked/release/unknown states with non-color indicators, and use the requested done/frontier/WIP/blocked styling. Include capture time, scope/profile, artifact/manifest digest, stale/partial markers and provenance. No CDN, background network calls or untrusted executable HTML. Escape text, safely encode embedded JSON/SVG and validate URLs; never disclose unauthorized repo/title/log/path data. Public projections follow decision 0004 (generated comment, never issue body) and decision 0010's table-board form. ADR 0017 on `feat/taskalisk-ui` is a separate terminal projection; reuse records, not semantic calculations.

## Technical design

First slice: read-only burn-up and workstream pulse from at least two retained snapshots with declared comparable scope, complete or explicitly partial membership history and pinned as-of times. Use the existing compiled evaluations for frontier and legacy proxy values. A reporting evaluator derives accounting transitions and pulse facts from recorded inputs; emit one versioned Parley report schema, human table and viewer data projection with evidence refs. If scope is incomplete, output known lower-bound/partial counts only where justified and no falsely exact total. Missing data never becomes zero by default. For an unavailable historical profile/evaluator, refuse semantic replay or use the retained result with its explicit limitation.

Retain archive references from live and published report roots; #262 must land before promising durable long histories. Artifacts follow the existing #234–#238 output/manifest work. Report facts are deterministic for the same snapshots, policy and cutoff. Static and live consumers read immutable report snapshots, may indicate staleness or request a fresh compile, but must not patch their own readiness or completion counters from webhooks. A live service is optional and separately authorized; the HTML snapshot needs no service.

## MUST / SHOULD / COULD / DON'T

### MUST

- Use compiler-derived graph/settlement/execution facts and versioned report aggregation; every projection references the same basis, report semantics, units and completeness.
- Preserve historical snapshots, membership and estimates; distinguish scope churn, accepted deliveries, current proof applicability and legacy closure proxies.
- Never infer completion or cancellation from disappearance, double-count split tasks or overlapping workstream memberships, or treat missing estimates/observations as measured zero.
- Define pulse predicates, windows, precedence, reasons and evidence; disclose partial coverage and distinguish blocked, ready, waiting, parked, stalled, complete and unknown.
- Keep views read-only, offline-replayable and safely redacted; no renderer or dashboard recomputes scheduling or grants authority.

### SHOULD

- Ship burn-up and pulses first over retained sufficiently complete scopes; add report types one independently verified slice at a time.
- Show count and estimate views, scope-change reconciliation, historical vs currently valid evidence, and comparable profile periods separately.
- Use the existing static HTML/Pele artifact and Parley schemas; support drill-down to RFC 0013 witnesses, RFC 0014 predictions, RFC 0015 waits and RFC 0016 findings.
- Default to 24h progress and 72h inactivity windows, capture cadence/policy and actual gaps; offer configurable operator scopes and safe public projections.

### COULD

- Add a live dashboard, terminal control room, historical graph diffs, Gantt/phase timeline, release leverage and evidence debt reports after snapshot contracts are stable.
- Add scope-aligned goal forecast bands, queue saturation heatmaps and comparative workstream/agent policies, with uncertainty and evidence coverage.

### DON'T

- Do not reconstruct yesterday from today's backlog, splice closure-derived and verified series, or use a green pulse as proof of healthy execution.
- Do not report actual labor from estimated hours, assume closed means verified, or count the same acceptance twice after re-verification.
- Do not create scheduling edges from milestones, rely on a server/CDN for a static report, or publish generated graph content into issue bodies contrary to adopted publication policy.

## Verification and rollout

| Fixture | Expected result |
| --- | --- |
| Task observed completed between complete legacy captures | Legacy accepted proxy rises by prior estimate; event interval and profile explicit |
| Task disappears from open-only plan capture | Completion unknown without explicit membership/state evidence |
| New tasks, re-estimate, split or abandon task | Scope delta reconciled; no invented acceptance; earlier values unchanged |
| Two overlapping workstreams share an executable task | Per-scope membership visible; global total deduplicated |
| Verified task later stale/refuted or re-settled | Historical acceptance unchanged; current applicability/debt changes; no duplicate first delivery |
| Profile switches from legacy to settlement-aware | Labeled break/separate series; no silent reinterpretation |
| Complete, empty, parked, ready, blocked or active scope | Deterministic primary pulse and reason under declared predicates |
| Known CI wait vs overdue wait vs missing CI observations | Waiting / stalled diagnostic / unknown detail as appropriate |
| Added scope but no accepted work | Scope rises, accepted flat; no advancing pulse solely from additions |
| Same bundles and explicit cutoff twice | Identical semantic report and viewer data |
| Untrusted issue HTML, private fields or unsafe links | Escaped/redacted output; no executable injected content or data disclosure |
| Static viewer opened offline | All reports/search/filter/zoom function from bundled snapshot; no network dependency except explicit issue navigation |

Rollout: (1) versioned scoped snapshot/accounting rules and burn-up/pulse fixtures, with legacy proxy explicitly named; (2) capture complete scoped inventories when required and archive referenced history (#262); (3) emit report artifacts through #234–#238 and integrate safe static viewer; (4) add settlement-aware reporting when #263 ships, then individual report slices based on data readiness. Later live/terminal views are projections of the same artifact contract. No need to implement every report before shipping the first useful one.

## Decisions formerly open

Use event-driven capture on successful plan/adoption/settlement changes where available, with an operator-configured periodic reconciliation (initial suggestion hourly while active); capture history gaps explicitly. Use the archive/reference retention policy, not a fixed 50-run assumption. Default pulse windows above are configurable and recorded. Explicit container scopes are preferred; milestone scopes remain separately named observational views. Public reports use generated comments within existing policy, never issue-body rewrites. A live or terminal UI does not change the report semantics. Full historical completeness depends on scoped inventory capture and retention; the first slice refuses to invent missing history.

## SENSEI WISDOM™

A burn-down chart is easy to fake by deleting work. A burn-up chart is easy to fake by closing issues. A trustworthy Observatory shows what changed, why it changed, what was actually established, and what remains unknown. A dashboard is an instrument panel, not the aircraft's flight controller.

## COOL IDEAS™

- **DAG Time Machine:** replay two snapshots side by side, illuminate changed prerequisites, scope and applicability, and inspect the adoption cause.
- **Butterfly Effect:** follow a blocked CI job, missing proof or release through its witnessed downstream delivery cone.
- **Mission Control:** show workstream pulses, pending decisions, verified delivery, resource pressure and release opportunities on one static snapshot.
- **Scope bridge:** reconcile starting scope to ending scope with additions, removals, splits, estimate changes and accepted deliveries so progress cannot be disguised by churn.
- **Evidence weather map:** visualize stale, contested, unknown and verified obligations independently of GitHub status, with direct links to proof and challenge records.
