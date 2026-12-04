---
title: Taskalisk UI — an evidence-driven Bijou workbench
status: proposed
date: 2026-12-03
source: "RFC 0008 · Taskalisk UI"
---

# ADR 0017 · Taskalisk UI

**EDITOR’S EDITION™ — final recommendation for adoption**

**Decision: APPROVE the revised design in this record.** Build `taskalisk-ui` as a Bijou terminal workbench over Taskalisk’s versioned CLI contracts. Ship trustworthy inspection first. Keep planning, admission, claims, approval verification, and publication in their existing authoritative components. Expose a write or execution control only when the corresponding backend capability supplies its required semantics.

This document incorporates the critiques into the design; it is not a request for another refinement round. “Proposed” records that repository adoption has not been performed by this review. The implementation gates below are engineering work, not unresolved architectural choices. `MUST` is required for the applicable capability, `SHOULD` requires a documented reason to depart, `COULD` is optional, and `DONT` means prohibited. The companion [COOL-IDEAS.md](COOL-IDEAS.md) contains optional experiments and creates no release dependency.

## Contents

The record moves from the architecture decision to its operating contracts and acceptance evidence.

- [Decision and alternatives](#decision-and-alternatives)
- [Evidence and changes applied](#evidence-and-changes-applied)
- [MUST — architecture and capability boundaries](#must--architecture-and-capability-boundaries)
- [MUST — complete and faithful observations](#must--complete-and-faithful-observations)
- [MUST — task meaning and operator views](#must--task-meaning-and-operator-views)
- [MUST — proposal, approval, and effect outcomes](#must--proposal-approval-and-effect-outcomes)
- [MUST — claims and execution supervision](#must--claims-and-execution-supervision)
- [MUST — hostile input and terminal behavior](#must--hostile-input-and-terminal-behavior)
- [MUST — offline evidence and comparisons](#must--offline-evidence-and-comparisons)
- [The five original open decisions, resolved](#the-five-original-open-decisions-resolved)
- [SHOULD](#should)
- [COULD](#could)
- [DONT](#dont)
- [Delivery gates and acceptance witnesses](#delivery-gates-and-acceptance-witnesses)
- [Consequences and reconsideration](#consequences-and-reconsideration)
- [SENSEI WISDOM™](#sensei-wisdom)
- [Decision ledger and review disposition](#decision-ledger-and-review-disposition)
- [References](#references)

Readers implementing one capability can follow its MUST clauses to the matching delivery gate.

## Decision and alternatives

Use TypeScript and the repository-pinned Bijou packages in `ui/`, with a small typed `TaskaliskPort` implemented initially by a subprocess adapter. Preserve one Rust implementation of task semantics. UI code owns layout, navigation, safe presentation, selection, and explicit review of proposed effects.

The credible alternatives differ chiefly in where semantic authority lives and how much must ship before the workbench becomes useful.

| Option | Benefits | Costs and limits | Ruling |
| --- | --- | --- | --- |
| Bijou over the Taskalisk CLI | Reuses the established compiler, profiles, trust checks, authentication path, and receipts; supports terminal and SSH operation. | Requires rigorous stream handling and subprocess lifecycle management; refresh latency must be measured. | Adopt for the initial product. |
| Pure Rust core compiled to WASM | Can reuse the compiler for local experiments and a browser viewer. | Needs build and conformance work; provides neither live observations nor execution authority by itself. | Preserve compatibility in the port; allow an offline prototype on the OD-5 trigger. |
| Reimplement planning and GitHub orchestration in TypeScript | Direct access to UI runtime and browser APIs. | Creates another interpretation of readiness, identity, trust, ranking, and failure behavior. | Reject. |
| Extend `--human` output alone | Useful for scripts, accessibility fallbacks, and quick inspection. | Does not supply persistent selection, related evidence, comparisons, or supervised interaction. | Retain as a complementary interface. |

_Table 1. Architectural alternatives. The CLI adapter is the shortest path that preserves Taskalisk’s existing semantics._

The strongest objection is that protocol machinery could swallow a modest TUI. The response is a narrow first release and reuse of existing contracts: do not build a new scheduler, general plugin framework, event store, or claim service to draw a frontier list.

## Evidence and changes applied

The primary design input is the supplied “RFC 0008 · Taskalisk UI,” created December 3, 2026, with SHA-256 `ed875cd93a616352a824534f07145842ed3eb31a5cdb31c5ad8a95c06d5d23bc`. Repository references were inspected at `flyingrobots/taskalisk@914c9b98a8187cddb97ab7ac7fe11e6889e6f5ef`. This is a document and contract review, not an implementation audit or a successful runtime test report. ADR 0017 is the next number after the records present at that inspected revision.

The revisions below correct contradictions and preserve decisions already made in the repository.

| Supplied design | Applied correction | Why it matters |
| --- | --- | --- |
| One lifecycle combines trust, readiness, lease, PR, and completion. | Retain independent observations; use the adopted board partition only for presentation. | A blocked task can still have a running worker and an open PR. |
| Five board columns are presented as the existing view model. | Preserve Done, Not planned, In review, Active, Parked, Blocked, Ready, and Waiting. | The adopted view contract already defines these eight columns and their precedence. |
| A modal supposedly guarantees an exact approved write. | Require backend proposal binding and retain the accepted optimistic issue-edit contract. | A dialog cannot supply a missing apply precondition or remote atomicity. |
| Nonzero exit appears to mean a failed operation. | Interpret each command’s domain and effect result separately from its exit status. | Doctor can complete with exit 1, and an edit can apply before exit 2. |
| The post-edit plan looks like refreshed GitHub state. | Mark it as the validated proposal; obtain a separate live observation for reconciliation. | The existing edit contract explicitly says that plan is not a new GitHub read. |
| `.parley` bundles, receipts, and replay are interchangeable. | Distinguish observation bundles, evaluation records, and Parley result/receipt streams. | They contain different information and require different readers. |
| “Untrusted” becomes an ordinary task state. | Preserve excluded subjects as diagnostics and permitted opaque blockers as opaque. | The core deliberately withholds untrusted content and graph contributions. |
| Missing `GH_TOKEN` demonstrates offline operation. | Require zero live observation attempts with instrumented transports and cached credentials present. | Authentication can exist outside that variable. |
| UI-only CI and a dated Gantt determine rollout. | Begin integration CI with the first implementation PR and advance by observable gates. | Producer changes can break the UI without touching `ui/`. |
| WASM and a browser GitHub adapter follow automatically. | Separate pure computation from browser identity, observation, and mutation authority. | Compiling to WASM does not settle those authority questions. |

_Table 2. Critiques applied to the design. These corrections are incorporated into the normative sections below._

The eight-column view specification is adopted design, but its document labels the generated publisher as not implemented; this ADR does not turn that into a runtime claim. Existing claiming and repository-move decisions remain in force. The RFC’s claiming reference is corrected to `docs/rfc/0007-task-claiming.md`; the binding claiming record is ADR 0015. The supplied RFC number is retained as provenance rather than assumed to be a unique repository document identifier.[^1][^2][^3][^4]

## MUST — architecture and capability boundaries

**M01 — Keep semantic decisions upstream.** Taskalisk computes discovery, admission, identity resolution, dependency semantics, transitive reduction, ranking, batch selection, resource encoding, and budget advice. The claim authority and executor enforce ownership and protected effects. The workbench consumes those results. Local search, sorting for display, expansion, and filtering must not recompute or change readiness.

The port carries read/replay requests and supported proposal/apply requests into the CLI. Validated observations return to the views. Protected execution effects continue through the existing executor, claim authority, and publisher; a view never routes around them.

**M02 — Use explicit, narrow capabilities.** The port exposes typed operations with cancellation, request context, structured results, and known supported contracts. It does not expose `exec(command: string)`. Separate read/replay, comparison, proposal/apply, claim inspection, and execution control capabilities. Reuse existing Parley command/schema discovery and a pinned compatibility manifest; do not invent a second general protocol negotiation framework.

Capabilities are established from the selected trusted backend and supported operation contract, never from an imported bundle’s assertions. An unavailable operation shows a concrete reason, such as “this backend cannot approve edge edits” or “claims are historical in this source.” Do not expose a functional-looking control backed by a stub.

The installed binary, the reader’s protocol support, and the UI’s field expectations must agree before a capability becomes usable. A feature branch may already contain additional implementation, but this review does not assume it. Missing fields require a versioned producer extension or an unavailable presentation; they do not authorize direct GitHub enrichment in view code.

## MUST — complete and faithful observations

**M03 — Publish complete invocation results.** Parse each invocation into a bounded candidate. Promote a plan atomically only after the supported Parley completion contract, required command records, schema checks, structural consistency, terminal record, drained streams, and documented process/domain outcome agree. Loading progress may stream, but provisional task rows cannot become a dispatch or approval basis.

Use the run identity and the producer’s global sequence across stdout and stderr. Preserve each record’s channel and reconstruct semantic order from the protocol, never OS delivery order. Sequence validation must honor Parley’s permitted gaps and stream visibility; do not invent a requirement that the UI observe every receipt-only step. Handle startup failures that have no normal bootstrap. Node’s process `exit` does not establish that both output streams have drained; finish at the appropriate stream-closure boundary.[^1][^9]

Command outcomes require different interpretations.

| Observed result | Required treatment |
| --- | --- |
| Complete `plan`, successful completion, `ok: true` | Publish a usable planning snapshot; it remains an observation, not a claim grant. |
| Complete `plan` with `ok: false` | Show current failure evidence without exposing a dispatchable batch; retain any older usable plan with an explicit historical label. |
| Complete `doctor`, exit 1 | Publish the diagnostic findings, including strict warnings; do not treat them as a broken transport or retain an older clean report. |
| `edge_edit.changed: true`, followed by exit 2 | Show the applied edit and the failed resulting plan separately; do not report “nothing changed.” |
| `edge_edit.changed: false` | Report a no-op according to the command contract. |
| `gh.mutation_failed`, or output/receipt failure or interruption without conclusive effect evidence | Show an unknown effect outcome and offer reconciliation; retain any already established applied outcome separately from the incomplete output. |
| Startup failure, unsupported required schema, truncated stream, invalid record, or missing required sidecar | Show the specific incomplete/unavailable result; do not promote a usable plan. |

_Table 3. Result admission. Complete evidence, usable planning, and a confirmed external effect are separate facts._

The current output contract explicitly permits an applied edit to exit 2 and identifies exit 4 as a case in which the write may have happened despite lost output. These are required adapter fixtures, not exceptional UI guesses.[^1]

**M04 — Preserve wire meaning before validating it.** Decode numbers losslessly; retain exact integers as an exact representation when they exceed JavaScript’s safe numeric range. Convert to `number` only after checking the field’s declared range. Preserve the distinction between missing, `null`, empty, zero, and unavailable. Reject duplicate members under the supported contract rather than accepting a decoder’s accidental last-value behavior. JSON syntax permits numbers whose precision ordinary binary64 decoding does not preserve.[^10]

Validate the Parley envelope, the exact Taskalisk `_schema.id` and version, and required cross-record relationships. “Same major version” alone is not compatibility: Taskalisk versions message types independently. Pin schemas locally, including allowed references; reading evidence must not fetch arbitrary remote schemas. A validator’s unsupported subset or unchecked format is not successful validation. Reuse an existing Parley reader where it satisfies these requirements and add the missing enforcement at the shared contract boundary rather than forking a second informal parser.

Handle arbitrary byte chunking and malformed UTF-8 under the selected protocol. Bound line size, total bytes, record count, nesting, diagnostics, sidecars, runtime, and rendering work. Ship documented defaults that accommodate the release fixture corpus; a limit refusal is visible and never silently truncates a canonical result. Respect the existing 64 MiB bundle/evaluation input ceiling rather than buffering an oversized file before rejecting it.[^1]

Support or explicitly refuse Parley sidecars before using their records. Resolve only under an authorized evidence root through the protocol’s verified resolver; check identity, length, content hash, and aggregate bounds. An imported path must not cause arbitrary local reads or network fetches. Hashing and approval operate on original contract bytes, never on sanitized display text.

**M05 — Fence refreshes and preserve provenance.** Every request carries an immutable source context and a monotonically advancing UI generation. A result from a superseded generation cannot replace the active one even when cancellation fails. Repository, source, planning profile, trust configuration, strictness, and backend changes invalidate affected candidates and pending proposals.

A workbench state contains separately identified observations: plan, Doctor, claims, execution, and merge evidence. Each retains producer/contract identity, source mode, repository scope, basis identifiers, completeness, observation time or an explicit unknown, and any relevant immutable revisions. Retain collection intervals when available. Two live commands collected near one another are not an atomic GitHub snapshot.

For offline results derived from one bundle, record that common input identity. For independently observed live data, keep separate provenance visible and do not synthesize a current authorization from incompatible observations. Preserve old data for inspection after failure, but surface its age and the failed refresh beside the affected action. A freshness timer is a display aid; the backend still checks current action preconditions.

## MUST — task meaning and operator views

**M06 — Model independent facts.** Replace the RFC’s single `NODE.state` lifecycle with the compiled task fields plus independent observation groups. Unknown is a real value, not a false boolean or an empty collection.

The inspector exposes the distinctions that affect an operator’s decision.

| Fact | Authority and meaning |
| --- | --- |
| Canonical identity | Qualified core-issued reference; verified provider/stable identity when the active contract exposes it. |
| Admission and trust | Core decision and reason; excluded subjects do not become admitted nodes. |
| Issue closure | Core-normalized state and close reason; keep completed and not planned distinct. |
| Readiness | Core frontier membership and prerequisites, with the active planning profile. |
| Dispatch selection | Core batch membership, original batch order, and exclusion/resource reasons. |
| Declared disposition | Profile-defined active, parked, blocked, or deferred meaning without UI reinterpretation. |
| Claims and resources | Independently observed authority, scope, acquisition, expiry, outcome, and reason. |
| Execution | Executor-reported phase and liveness evidence; absence of a heartbeat is not confirmed death. |
| PR and merge evidence | Qualified PR identity, exact revision, predicate observations, and evidence availability. |
| Provenance | Source mode, observation basis, age, profile, and completeness for each applicable group. |

_Table 4. Task facts. One card may carry several facts that require attention at the same time._

Use repository-qualified identities throughout; `#42` alone is insufficient across repositories. Apply repository aliases only when verified by the active core profile, retain authored references as provenance, and preserve individual transferred-issue refusals. Do not infer continuity from a redirect or merge records by display label. Stable claim identities follow ADR 0015, which is distinct from the portable issue reference format. Record observation coverage as well as values: live recoverable branches are observed only in the home checkout, so an empty list on a remote task means “not observed here,” not “no recoverable branch.”[^1][^3][^4]

**M07 — Preserve the adopted board partition.** The terminal board uses the existing view classification and precedence. Its columns are Done, Not planned, In review, Active, Parked, Blocked, Ready, and Waiting. Closed-state rules precede open-state rules; open tasks use the compiler’s status, frontier, and dispatchability. An unknown close reason, unmatched member state, or incomplete required input makes the current canonical board and its totals unavailable as a whole. Show diagnostics and, if useful, a clearly historical prior board; do not present an incomplete partition as the current board or guess a missing column.[^2]

Board membership is the selected view’s member set, with its defined root and containment semantics. Keep external prerequisites visible without adding them to milestone totals. Preserve the prescribed member ordering inside a milestone column. Do not fabricate a global “Unassigned” total from an incomplete discovery universe. A different cross-repository board scope needs its own defined projection contract; cross-repository edges are already useful without changing the adopted membership scope.

Claims, stalled execution, trust changes, and merge predicates appear as badges or inspector evidence, not replacement columns. A closed completed issue stays Done even with an open linked PR. A dependency-ready task can remain Blocked or Parked under its profile. Filtering and collapsing change presentation only. Where the current stream lacks complete closed-member or containment inputs, extend the shared producer/view contract before enabling the full board; never reconstruct it by parsing issue prose in the UI.

**M08 — Make Frontier and DAG faithful navigation surfaces.** Frontier preserves planning rank; batch preview preserves dispatch rank. These can differ under the weighted profile. Show both labels and orderings rather than reranking one from the other. `lock_args` describes inputs to admission, not resources already acquired.[^1]

For batch schema 1.1.0, an absent `lock_args` means no resource claims, while `null` means an unrepresentable claim and cannot be treated as an empty list. Older schemas need their own interpretation; absence in a historical 1.0.0 batch does not establish no claims. Imported lock arguments never become executable authority: the backend recomputes them from current approved work before admission.[^1]

The default DAG view is a focused prerequisite/dependent tree over one graph identity space. Repeated nodes are aliases to the same issue. Show omitted descendants, unresolved external references, and counts. Distinguish dependency edges from container membership. A transitive reduction hides redundant edges for presentation; it cannot recover which redundant edges the author actually declared. Enable a declared/reduced toggle only when the backend provides both with provenance. Edge editing targets the declared relation, never a path inferred from the drawing.

Selection is anchored to identity, not row position. If refresh or filtering removes the selected target, show that fact; do not transfer a pending action to the next row. Keep the originating identity through tab changes, inspector navigation, and confirmation.

## MUST — proposal, approval, and effect outcomes

**M09 — Bind approval in the backend.** An operator approves one immutable proposal produced by the authoritative command. It identifies the operation and version, canonical targets, exact proposed changes, expected source state, relevant profile/policy/authority context, and any execution/resource consequences. Hashes and normalization follow the backend contract, including existing C9 body normalization; the UI must not invent a competing digest.

The UI shows the target, complete inspectable diff, consequences, and approval binding, then submits the same proposal/token through a supported apply operation. It does not replace the approved proposal with a freshly reconstructed intent. A target, body, policy, profile, or authority change covered by the proposal requires a new proposal. A short displayed digest is a label; the actual binding remains complete.

The RFC’s illustrative `edit --dry-run` and subsequent bare apply call do not establish this contract. Do not implement undocumented flags by assumption. Keep a UI mutation unavailable until the backend exposes the necessary proposal/apply semantics. Reuse the existing create preview/digest contract and extend other commands explicitly where needed.[^1]

The operation sequence is prepare, review, approve, validate, attempt, and reconcile. Cancel discards approval. Refused preconditions return a reason and require a new proposal when relevant inputs change. An established effect gets its own outcome record and a subsequent observation refresh; an unknown effect stays unresolved until the backend can reconcile it.

**M10 — Preserve E8’s optimistic issue-write guarantee.** Keep the existing preflight graph checks, writer admission, final child reread, and refusal on observed address/body/editor-admission change. Preserve the accepted residual race between reread and PATCH. A post-write read verifies an observed postcondition; it does not prevent a concurrent editor’s change from being overwritten. GitHub generally does not support conditional unsafe methods unless a particular endpoint documents them, so this ADR does not claim issue-body compare-and-swap.[^5][^8]

Do not substitute a local lock or cooperative task claim for protection against arbitrary GitHub editors. Do not automatically restore an old issue body after a failure. Preserve the existing E8/E9 behavior instead of silently replacing it with a stronger, unavailable contract or disabling all useful optimistic edits.

**M11 — Track effect outcomes independently.** The backend owns mutation identity, attempt evidence, reconciliation, and supported retry semantics. The UI retains the approved target and operation independently of the current planning snapshot and does not lose an attempted operation when refresh fails.

Represent refusal/no effect when established, no-op, applied, applied with a verified readback, partial compound progress, and unknown outcome as distinct cases mapped to the wire contract. Report per-member outcomes for batches; admitting one task does not mean the whole preview launched. A digest alone does not establish exactly-once execution.

The plan following the current edge-edit command describes the checked proposal. Label it accordingly and request a fresh live plan for reconciliation. If the write applied but the subsequent plan failed, the interface says both. A lost response, cancellation, timeout, or output sink failure can leave an effect unresolved. Never automatically retry or report cancellation as rollback. Offer read-only reconciliation; retry only when the authoritative operation contract establishes that it is safe.[^1]

Confirmations use Cancel as the default, freeze the target and diff, wait until the proposal is complete, and prevent queued navigation, repeated keys, or pasted input from becoming approval. Ordinary navigation and filtering need no confirmation. One approved execution operation can authorize named bounded maintenance, such as lease renewal, without prompting for every repetition; a changed effect or scope requires a new review.

## MUST — claims and execution supervision

**M12 — Inherit ADR 0015; do not implement claims in the UI.** Same-host and multi-host modes have different authorities. Display the scope, store/coordinator identity, holder, acquisition/attempt, relevant expiry, observed time, outcome, and hold reason supplied by that backend. Unknown or unavailable claims are not “unclaimed.”[^3]

The existing multi-host design uses one active coordinator per scope, protected signed Git journal transitions, supervised executors, and a trusted publisher. The UI must not push claim refs, own renewal clocks, hold worker publication credentials, or implement takeover from its countdown. Scope failure pauses admission under the existing contract.

A batch preview reserves nothing. The executor performs fresh eligibility checks, execution approval checks, task claiming, and resource admission at the enforcement points. It follows ADR 0015’s atomic or staged acquisition rules and rejects unsupported resource sets across authorities. The UI can inspect or invoke a supported execution capability; it cannot claim that planning has acquired anything.

Lease expiry opens recovery evaluation. It does not establish worker shutdown or permit a successor by itself. Preserve the requirement for positive shutdown/isolation evidence and reconciliation of outstanding effects before handoff. “Expired; worker state unknown” is an honest display. Branch names and draft PRs alone do not prove resumable provenance; preserve the applicable C9/C10 checks.

Closing or losing the UI connection does not implicitly cancel workers, release claims, or prove publication stopped. Explicit stop/recovery actions use the backend’s declared semantics and show their resulting evidence. Interrupted pre-draft work remains visible for reconciliation, without being promoted to a safe resume target merely because a branch exists.

**M13 — Bind merge evidence to the evaluated revision.** Treat merge assessment as a separate, versioned backend capability. It reports the PR’s qualified identity, exact candidate revision, relevant base/merge context, policy identity, evidence observations, and each required predicate as pass, fail, or unknown. Do not turn a linked non-draft PR or a single green check into a merge-ready conclusion.

Apply the repository’s complete gate, including the current applicable Baker Street verdict, unresolved review threads, outstanding review requests, and required checks. Missing, stale, mismatched, or unevaluated evidence stays unknown. Do not select the “latest” review by list position. A new head invalidates old head-bound conclusions, and a changed base invalidates predicates that depend on it. No-CI is an explicit policy case, not automatically green. A positive displayed assessment remains subject to current backend enforcement before a merge.[^6]

## MUST — hostile input and terminal behavior

**M14 — Separate safe presentation from evidence.** Route every permitted external string through a terminal-safe text boundary: titles, findings, stderr, branch names, paths, bundle metadata, and diff content. Prevent CSI, OSC, DCS and other terminal-control interpretation, control-character cursor/layout injection, and misleading bidirectional controls. Show dangerous or invisible characters explicitly in approval views. Preserve legitimate Unicode and grapheme-aware width handling.

Do not mutate evidence bytes, hash inputs, target identities, or proposed changes to make them display safely. Safe text and authoritative values are separate representations. Raw child stderr is captured and sanitized, never inherited into the active terminal. Use library-created links only from validated provider/host/identity data and explicit user activation; do not interpret arbitrary schemes or terminal hyperlink escapes.

Preserve C3’s content exclusion. An untrusted seed can appear by reference and reason in diagnostics; a referenced untrusted subject can be the core’s opaque blocker. Neither path authorizes retrieving its title/body, parsing its frontmatter, creating its own edges/resources, or counting it as an ordinary admitted task. A safe renderer is not a trust grant. The Doctor `--strict` control changes only the core’s declared diagnostic behavior; hiding a finding cannot change admission.[^5]

**M15 — Execute typed arguments with a deliberate executable.** Spawn the selected executable directly, with a structured argument array, explicit working directory, controlled stdio, bounded execution, and no shell interpolation. Keep task-supplied strings out of executable selection, shell syntax, automatic hooks, and environment expansion. Pass lock arguments only through the approved executor capability. Keep credentials in existing authentication paths; diagnostics do not dump tokens or environment values.[^9]

The UI must handle missing authentication without letting a child take over stdin or silently starting a login flow. Report setup requirements while retaining usable offline inspection. Cancellation terminates an owned read process tree according to supported platform behavior; write cancellation follows M11 instead of claiming no effect.

**M16 — Preserve control on small terminals.** Support an 80 × 24 viewport with list/detail navigation, visible focus, complete action target identity, scrolling, and text status labels. This is a chosen acceptance viewport, not a measured performance claim. Below the minimum, offer a useful resize or linear-view message. Use a split pane only when space permits; an inspector may temporarily replace the list.

All actions must be keyboard-accessible. Scope character shortcuts to the focused view; typing in a search field cannot trigger a global mutation. Escape cancels the active interaction and restores focus. Modal resize and background refresh cannot change the approved target. State must remain understandable without color, and the application must restore terminal modes and cursor state on ordinary exit and handled errors.

Keep source mode, repository scope, active filters, and a material incomplete/stale state persistently visible. The two-line footer is useful, but it cannot be the sole indication that an action depends on old evidence. Reuse Bijou’s supported accessibility facilities and provide a linear presentation without inventing undocumented framework APIs.

## MUST — offline evidence and comparisons

**M17 — Make offline a capability boundary.** Support observation-bundle and evaluation-record replay in the first usable release through the compatible CLI. Offline mode performs no GitHub or remote-git observation, authentication discovery, mutation, or dispatch. Test attempted live calls, including when cached credentials exist. Local receipts and retention remain the CLI’s documented behavior; “offline” does not mean no local file writes.[^1]

Use the actual formats. `.parley` is a directory, captured observations are `bundle.json`, evaluation records are `evaluation.json`, and receipts/result streams follow their own Parley contracts. An extension alone is not a schema. A missing Taskalisk binary prevents compilation of an observation bundle in Phase 1; do not promise otherwise. A binary-free completed-result viewer is a separate optional capability.

Current observation bundles deliberately omit titles, URLs, labels, and recoverable branches. Preserve that absence. Do not fill it from a live cache, infer no branch from an empty replay field, or silently perform network enrichment. The current output contract also explains why a replay’s presentation-dependent `artifact_hash` can differ from its live capture; compare documented semantic outputs under compatible evaluators/profiles rather than treating every hash difference as semantic drift.[^1]

A valid imported bundle can support reproducible inspection without being an authentic current authorization. Historical claims, approvals, and merge assessments stay historical. Changing to live mode advances the source generation, discards pending proposals, and acquires fresh observations. A durable bookmark must preserve the required artifact closure outside rolling receipt retention through an explicit local save/pin operation.

**M18 — Compare a controlled basis.** Use `compare-plans` for profile comparison over the same observation bundle. Show the bundle digest, evaluator identity, before/after profiles, compilation outcomes, and relevant semantic changes. A comparison between two different observation captures is a state change comparison; it cannot isolate a profile effect.

Budget displays show catalog identity, measurement source/date, units, baseline usage/capacity, signed task deltas, each prefix’s headroom, unscheduled work, and whether arbitrary merge order is unsafe. Preserve exact arithmetic and the core’s semantics for absent estimates. Under the existing budget design, an omitted estimate contributes zero to the calculation; the UI should make missing coverage visible rather than imply measurement. A heuristic stopping early does not prove no complete feasible order exists. A flagged order or batch is a successful analysis, not automatically a failed command.[^1][^7]

Runtime holds/meters, cumulative merge budgets, estimated critical paths, and elapsed-time forecasts are different concepts. Budget advice does not add hard dependency edges, reserve capacity, or prevent actual merges. Any hypothetical edge/resource edits run through the same Rust semantics against an explicit simulation basis and remain outside live authority until a fresh live proposal is approved.

## The five original open decisions, resolved

The RFC says four questions remain but lists five. All five receive a ruling here; none requires another editorial decision round.

| ID | Final ruling | Rejected alternative and reason |
| --- | --- | --- |
| OD-1 · Binary discovery | Use an explicit `--taskalisk-bin` override first, otherwise resolve the installed executable through PATH; pin the resolved choice for the session and show its identity in diagnostics. A developer launcher may explicitly supply its known build artifact. | Reject automatic fallback to a binary inside the selected repository; data-source selection must not secretly choose executable code. An invalid explicit override fails rather than falling through. |
| OD-2 · Wide graphs | Use a focused, collapsible dependency tree with shared-node aliases, breadcrumbs, and honest omission markers. | A mandatory panning canvas delays useful navigation and performs poorly on narrow terminals; retain 2D as optional presentation. |
| OD-3 · Startup and file loading | Support product flags and an in-app source selector. Proposed UI selectors are `--repo`, `--bundle`, and `--record`, with mutually exclusive live/bundle/record semantics; local display filters are separate. `make tui` is a developer wrapper. | Picker-only makes sessions difficult to reproduce; interpreting an offline `--repo` as a fresh live scope would make the mode ambiguous. These are UI flags, not invented Taskalisk flags. |
| OD-4 · CI | Add CI from the first UI implementation PR, covering UI code, producer serializers, schemas, shared fixtures, manifests/lockfiles, and relevant workflow/build changes. | Manual checks and `ui/**`-only filtering miss producer/consumer incompatibility. Use a stable aggregate required check and dependency-aware job selection. |
| OD-5 · WASM/browser | Keep the transport-independent seam now. An offline pure-core prototype is allowed after a measured compute/process bottleneck or a concrete accepted browser/offline product requirement. Require semantic parity before substitution. Browser authentication and writes require a separate authority design. | Reject an automatic Phase-2 browser adapter commitment; pure computation and live authority are separate scopes. |

_Table 5. Closed original decisions. The port preserves optionality without making a second platform a prerequisite._

The maintainer owns any later expansion of platform scope. Its trigger is concrete performance/product evidence; the present policy is to ship the CLI-backed terminal workbench. An optional experiment is not an unresolved release blocker.

## SHOULD

The following improvements increase usefulness without changing semantic authority.

- **S01 — Explain unavailable actions** with the core’s reason and evidence, including an explicit distinction between not observed, unsupported, ineligible, and contended.
- **S02 — Preserve interaction context** across compatible refreshes, including selected identity, expanded paths, filters, focus, and a stable scroll anchor.
- **S03 — Offer a searchable command menu** and ordinary arrows, Tab, Shift-Tab, Enter, and Escape alongside view mnemonics.
- **S04 — Measure the real workload** for time to first useful view, refresh duration, navigation latency, peak memory, cancellation, and API use before selecting an optimization.
- **S05 — Render the viewport** and keep local navigation/filtering independent of planner invocations, with bounded traversal for deep chains, wide frontiers, and diamond-shaped dependency graphs.
- **S06 — Make polling deliberate** with manual refresh initially, one coalesced read per source context, bounded backoff, and the upstream retry/rate-limit schedule rather than a request storm.
- **S07 — Preserve evidence safely** with explicit export/save, current redaction rules, restrictive local permissions, and a complete artifact closure instead of a path into a rolling retention window.
- **S08 — Keep integration CI fast** by running a small protocol smoke path early and broader relevant suites only when their dependencies change.

These requirements favor a responsive, inspectable product without adding a second planning engine.

## COULD

Optional additions may follow once their upstream contracts exist and their benefit is observable.

- **C01 — Add a 2D graph view** as another projection over the same compiled graph and selection identity.
- **C02 — Add a completed-result viewer without the binary** for compatible Parley evidence, while leaving observation-bundle compilation to the core.
- **C03 — Add watch mode** with coalesced reads, visible observation ages, and no replay of ambiguous writes.
- **C04 — Add pure-core WASM replay and simulation** after OD-5’s trigger and parity gate.
- **C05 — Add evidence lenses, semantic changes, and recovery assistance** from the companion ideas file without letting generated explanations authorize effects.

None of these additions is required to make Frontier, Doctor, and offline replay useful.

## DONT

The following shortcuts are prohibited because they change meaning or claim evidence the system does not have.

- **D01 — Do not reimplement admission, readiness, ranking, claim ownership, merge gating, or budget evaluation in UI code.**
- **D02 — Do not replace the adopted board columns with the RFC’s five-state lifecycle or require a merged PR as the definition of completed work.**
- **D03 — Do not make partial, stale, offline, or hypothetical observations a current execution grant.**
- **D04 — Do not equate an absent field, an empty list, `null`, a failed read, and a negative observation.**
- **D05 — Do not infer successful validation from a version’s major number, a permissive schema subset, or numbers already rounded by decoding.**
- **D06 — Do not join arguments into a shell string, auto-run a checkout binary, or allow imported records to choose commands or file access.**
- **D07 — Do not fetch excluded issue content to make a prettier card or treat sanitized text as trusted input.**
- **D08 — Do not describe a modal, a reread, a local mutex, or a readback as atomic GitHub issue protection.**
- **D09 — Do not automatically retry an ambiguous write, manufacture rollback, or release another attempt’s claim.**
- **D10 — Do not infer shutdown from lease expiry or authorization from a branch, draft PR, successful Git push, or cached green badge.**
- **D11 — Do not silently change profile, trust scope, identity interpretation, or offline mode to make a failing view work.**
- **D12 — Do not hold the first useful release behind browser credentials, a graph canvas, active dispatch, or speculative performance claims.**

These prohibitions preserve the boundary between what the operator can see and what the system has authority to do.

## Delivery gates and acceptance witnesses

Deliver small, reviewable PRs. Each increment is independently usable. The original dated Gantt is replaced by the gates below; estimates belong in implementation tasks with assumptions, rather than in this architecture record.

Every row names a responsible role, an observable acceptance result, and the current status of this review.

| Gate / action | Owner | Scope and required witness | Status |
| --- | --- | --- | --- |
| A00 · Contract baseline | UI and CLI maintainers | Pin supported executable/protocol/schema/profile combinations; inventory available fields and unsupported capabilities; run one real producer result through the decoder/projector. | Required; not executed here. |
| A01 · Read-only workbench | UI maintainer | Ship shell, Frontier, inspector, Doctor, and bundle/evaluation replay; pass the applicable read/replay cases of W01–W07 and W11, including W03’s Doctor exit-1 case; run strict TypeScript, build, and relevant integration checks. | First product increment; mutation cases are not prerequisites. |
| A02 · Rich inspection | UI and view-contract maintainers | Add the eight-column board where complete inputs exist, focused DAG navigation, profile comparison, and budgets; pass W08–W10. | Follows the input contracts it consumes. |
| A03 · Approved mutations | CLI and UI maintainers | Enable each mutation separately after its versioned preview/apply contract, W03’s applicable edit-outcome cases, and W12–W14 pass; preserve E8/E9. | No unsupported write control ships. |
| A04 · Execution supervision | Executor/claim and UI maintainers | Consume enabled ADR 0015 capabilities and pass W15–W16 plus the existing execution rollout gates. | Independent of read-only release. |
| A05 · Optional runtime/platform | Maintainer and runtime owner | Meet OD-5’s trigger and native/WASM domain parity before substitution; obtain a separate browser-authority decision for live writes. | Optional; outside the initial release. |

_Table 6. Delivery responsibilities. Architectural adoption and implementation completion are deliberately separate records._

The acceptance suite targets the failure modes introduced by the workbench, with deterministic fixtures plus at least one real CLI path. Golden screens support these witnesses but do not replace assertions about meaning.

| Witness | Required observable result |
| --- | --- |
| W01 · Framing and limits | Arbitrary byte splits, malformed encoding, oversized lines/files, excessive depth, and endless streams either decode faithfully or stop within declared bounds. |
| W02 · Completion | Truncation after each record, missing terminal records, duplicate singleton results, late stderr, and failed process completion never publish a usable partial plan. |
| W03 · Command outcomes | Doctor exit 1 shows its findings; an applied edit followed by exit 2 remains applied; output failure leaves the effect unknown when appropriate. |
| W04 · Numeric and schema fidelity | Wide integers, duplicate members, unknown required schemas, unsupported validation features, and missing/null variants cannot be silently coerced into acceptance. |
| W05 · Refresh races | Older invocations completing last, source/profile switches, removed selection, and incompatible observations cannot overwrite the active context or redirect an action. |
| W06 · Terminal boundary | Hostile controls in all permitted text paths remain inert; 80 × 24, monochrome, Unicode width, text-input shortcuts, resize, and exit restore usable control. |
| W07 · Actual offline behavior | Bundle/record startup works with the compatible binary and cached credentials present while instrumentation records zero live GitHub/git observation attempts, zero remote mutations, and zero dispatch; documented local receipt writes remain permitted. |
| W08 · Domain parity | Board precedence/counts, not-planned closure, opaque blockers, frontier versus batch order, profile-dependent status, and qualified cross-repo identities match core/view contracts. |
| W09 · Graph honesty | A diamond, a long chain, a hidden redundant declared edge, membership edges, and unresolved references remain inspectable without changing readiness or inventing edit targets. |
| W10 · Controlled comparison | Same-bundle profile changes are distinguishable from changed observations; budget prefixes and omitted coverage match the core’s exact results. |
| W11 · Evidence closure | A real sidecar either resolves with verified bounds and identity under a supported resolver or receives an explicit unsupported refusal; missing, pruned, mismatched, escaping, or remote references cannot become complete evidence or arbitrary file access. |
| W12 · Approval binding | Changed target, proposed bytes, current body, covered policy, identity, or authority invalidate the proposal as the backend contract specifies; queued keys cannot approve it. |
| W13 · Optimistic-write truth | A concurrent uncooperative editor demonstrates E8’s residual race; the UI does not claim CAS, rollback, or a fresh post-write plan without another read. |
| W14 · Lost effects | Failure after each external effect and before acknowledgment preserves applied/partial/unknown outcomes across reconciliation and does not trigger blind retry. |
| W15 · Claim supervision | Contending workers, separate local stores, expired-but-running workers, delayed publication, and interrupted setup follow ADR 0015 without a UI-generated grant. |
| W16 · Merge evidence | A new head, changed relevant base, unresolved thread, outstanding review request, missing predicate, or stale verdict prevents a current all-clear assessment. |

_Table 7. Acceptance witnesses. Each one checks a concrete boundary or a counterexample raised by the review._

Calibrate the critical acceptance/refusal tests with a deliberately broken boundary so a passing test is meaningful. Reuse upstream conformance fixtures and trusted producer-generated captures; do not hand-edit a vendored expected result to bless a new interpretation. Keep `strict`, `noUncheckedIndexedAccess`, and `exactOptionalPropertyTypes`. Relevant Rust serializers, schemas, fixtures, manifests, and workflow changes must exercise the consumer path even when no UI file changed.

## Consequences and reconsideration

This decision adds disciplined adapter work and exposes unavailable evidence more often than the original RFC. Some desired panels need producer extensions before they can be accurate. That is a deliberate cost: adding the missing fact to a versioned contract keeps every consumer aligned.

The benefits are an immediately useful read-only product, preserved repository policy, safe reuse of offline fixtures, and a transport seam that can support future WASM without committing to a browser credential system today. The UI can become richer while the compiler and executor remain replaceable through explicit compatible contracts.

Reconsider the runtime choice when measurements isolate a material compute/process bottleneck or a concrete browser product requirement exists. Reconsider observation publication only when upstream introduces an explicit complete incremental protocol. Reconsider editing guarantees only when a provider-backed conditional write or an adopted serialized authority offers a provably different contract. Each such change deserves a new record; it does not silently rewrite this one.

## SENSEI WISDOM™

**The screen is a witness.** A task’s color should lead to the evidence that justifies it, including the limits of that evidence.

**A frontier is a possibility; a claim is a grant.** Drawing the same box around them does not make them the same fact.

**Unknown is useful information.** Replacing it with green makes the interface calmer by making the operator less informed.

**A modal is a conversation with the human.** The backend contract determines what the machine may actually do with the answer.

**If the list moves, the operator’s target must not.** Stable identity is an interaction requirement as much as a data-model requirement.

**A replay explains a recorded world.** The next write still needs permission in the current one.

**Make the evidence explorable before making the dashboard powerful.** A precise “why can’t this run?” is more valuable than a launch button that has learned optimism from a motivational poster.

## Decision ledger and review disposition

James requested a final editorial ADR and companion ideas document. The lead assistant supplied this recommendation under that instruction; it does not invent personal maintainer approval, repository adoption, implementation results, or external publication. Three same-model agent reviewers independently examined the same supplied RFC for protocol/security, domain/claims, and UX/delivery, then received the same pinned repository evidence. Their advice was reconciled by reasons and counterexamples rather than vote count.

The ledger records the closed design choices and the work that implements them.

| ADR | Issue | Conclusion | Remarks | Action(s) Required |
| --- | --- | --- | --- | --- |
| 0017 | Workbench architecture | APPROVE the revised CLI-backed Bijou design | Rust and existing execution authorities retain semantics. | A00–A04 as applicable. |
| 0017 / OD-1 | Executable selection | Explicit override, otherwise installed PATH | No implicit checkout fallback. | A00, A01. |
| 0017 / OD-2 | Graph navigation | Focused dependency tree first | Preserve graph aliases and declared-edge provenance. | A02. |
| 0017 / OD-3 | Source entry | Startup flags and in-app selection | Modes are exclusive; switching invalidates proposals. | A01. |
| 0017 / OD-4 | CI | Start with the first implementation PR | Include producer/contract dependencies. | A00 onward. |
| 0017 / OD-5 | WASM/browser | Port now; optional offline prototype on an explicit trigger | Browser live authority is outside this decision. | A05 only when triggered. |

_Table 8. Decisions ledger. All original open questions are resolved as editorial recommendations._

All substantive review findings are accounted for below. Initial advice made before inspecting adopted policies was narrowed where necessary to preserve those policies.

| Findings | Disposition and resulting rule |
| --- | --- |
| SEC-01, SEC-02, SEC-09, SEC-13; UX-10 | Adopt in M09–M11; reject an interpretation that demands unavailable GitHub CAS for every useful edit or repeats confirmation for already authorized bounded renewal. |
| SEC-03, SEC-04, SEC-05, SEC-06, SEC-15; DOM-03, DOM-04 | Adopt in M03–M05 and W01–W05/W11; complete diagnostics and effect outcomes retain command-specific meaning. |
| SEC-07, SEC-08, SEC-11, SEC-14; UX-05 | Adopt in M14–M15 and OD-1; safe rendering cannot reverse the core’s exclusion of untrusted content. |
| SEC-10; DOM-12; UX-01, UX-11 | Adopt in M17–M18 and OD-3; keep the CLI requirement for bundle compilation and treat binary-free result viewing as optional. |
| SEC-12; DOM-02, DOM-05, DOM-06 | Adopt in M08/M12; preserve the accepted coordinator/publisher and recovery contract. |
| DOM-01, DOM-08, DOM-09; UX-13 | Adopt in M06–M07; reject a new exclusive lifecycle and preserve the adopted board partition and identity rules. |
| DOM-07 | Adopt in M13/W16; merge evidence binds the evaluated candidate and the complete policy. |
| DOM-10, DOM-11; UX-04 | Adopt in M08/M18; reduced edges are not authored edges, and budget advice is not live reservation. |
| DOM-13; UX-06, UX-07, UX-08, UX-12 | Adopt in delivery gates, S04/S08, and OD-4/OD-5; reject automatic browser expansion and unsupported calendar commitments. |
| UX-02, UX-03, UX-09 | Adopt in M05/M08/M16 and S02/S03; preserve selection, accessibility, and visible source context. |
| DOM-14, DOM-15, DOM-16 | Adopt in M04/M08, M06/M17, and M14/D07 respectively; preserve lock-argument variants, explicit branch-observation coverage, and the existing exclusion of untrusted text. |

_Table 9. Review disposition. Optional extensions are explicitly scoped rather than left as unresolved release decisions._

Targeted final checks by the same three reviewers narrowed the read-only acceptance gate to its applicable cases, clarified that conclusive write evidence survives a later output failure, preserved the board’s whole-view failure guard, and made branch-observation coverage explicit. Those corrections are applied above; they add no new architecture scope.

The requested design work is complete. The acceptance witnesses remain implementation obligations and have not been represented as passing tests.

## References

Repository links below are pinned to the inspected revision so later changes do not alter the basis of this recommendation. The supplied RFC is identified by title, date, and digest in the evidence section.

[^1]: [1] FlyingRobots, “Output contract,” *Taskalisk*, revision `914c9b98a8187cddb97ab7ac7fe11e6889e6f5ef`, 2026. [Online]. Available: [GitHub source](https://github.com/flyingrobots/taskalisk/blob/914c9b98a8187cddb97ab7ac7fe11e6889e6f5ef/docs/topics/output/README.md). Supports independently versioned schemas, stream order, command outcomes, lock arguments, offline formats, redaction, retention, comparisons, and optimistic edits.

[^2]: [2] FlyingRobots, “Views: the generated comment on a container” and “0013. Define the root, failure scope and board partition,” *Taskalisk*, same revision, 2026. [Online]. Available: [GitHub source](https://github.com/flyingrobots/taskalisk/blob/914c9b98a8187cddb97ab7ac7fe11e6889e6f5ef/docs/views.md) and [GitHub source](https://github.com/flyingrobots/taskalisk/blob/914c9b98a8187cddb97ab7ac7fe11e6889e6f5ef/docs/decisions/0013-define-the-root-failure-scope-and-board-partition.md). Supports the eight-column partition, member domain, precedence, and the distinction between specified policy and implementation.

[^3]: [3] FlyingRobots, “ADR · Taskalisk task claiming,” *Taskalisk*, same revision, December 3, 2026. [Online]. Available: [GitHub source](https://github.com/flyingrobots/taskalisk/blob/914c9b98a8187cddb97ab7ac7fe11e6889e6f5ef/docs/decisions/0015-task-claiming.md). Supports authority scopes, coordinated multi-host claims, staged resources, protected publication, and recovery conditions.

[^4]: [4] FlyingRobots, “ADR 0016. Preserve Taskalisk graphs across verified repository moves,” *Taskalisk*, same revision, December 3, 2026. [Online]. Available: [GitHub source](https://github.com/flyingrobots/taskalisk/blob/914c9b98a8187cddb97ab7ac7fe11e6889e6f5ef/docs/adr/0016-transparent-repository-moves.md). Supports verified alias interpretation, canonical identities, captured evidence, and the separation from live authority.

[^5]: [5] FlyingRobots, “Threat model and security policy,” *Taskalisk*, same revision, 2026. [Online]. Available: [GitHub source](https://github.com/flyingrobots/taskalisk/blob/914c9b98a8187cddb97ab7ac7fe11e6889e6f5ef/docs/threat-model.md). Supports C3 content exclusion, C9/C10 approval and branch provenance, C12/C13 gate identity, C14 authority, and section 9’s accepted E8 residual race.

[^6]: [6] FlyingRobots, “AGENTS.md,” *Taskalisk*, inspected with the pinned document set, 2026. [Online]. Available: [GitHub source](https://github.com/flyingrobots/taskalisk/blob/914c9b98a8187cddb97ab7ac7fe11e6889e6f5ef/AGENTS.md). Supports the complete repository merge gate and conformance-fixture ownership rules.

[^7]: [7] FlyingRobots, “RFC 0005. Cumulative merge budgets,” *Taskalisk*, same revision, 2026. [Online]. Available: [GitHub source](https://github.com/flyingrobots/taskalisk/blob/914c9b98a8187cddb97ab7ac7fe11e6889e6f5ef/docs/rfc/0005-cumulative-merge-budgets.md). Supports advisory merge ordering, signed deltas, missing-estimate semantics, prefix safety, and heuristic limitations.

[^8]: [8] GitHub, “Best practices for using the REST API,” *GitHub Docs*, accessed December 3, 2026. [Online]. Available: [GitHub source](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api). Supports conditional-request limitations and restrained polling/rate-limit handling.

[^9]: [9] Node.js contributors, “Child process,” *Node.js API documentation*, accessed December 3, 2026. [Online]. Available: [Source](https://nodejs.org/api/child_process.html). Supports direct argument-array spawning, controlled pipes, and the distinction between process exit and stdio closure.

[^10]: [10] T. Bray, Ed., “The JavaScript Object Notation (JSON) Data Interchange Format,” *RFC 8259*, December 2017, sections 4 and 6. [Online]. Available: [Source](https://www.rfc-editor.org/rfc/rfc8259.html). Supports duplicate-member interoperability concerns and the limits of exact binary64 integer agreement.

These references establish the reviewed contracts; the new MUST/SHOULD/COULD/DONT rulings and acceptance requirements are this ADR’s design recommendation.
