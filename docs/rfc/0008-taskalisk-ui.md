---
title: Taskalisk UI
subtitle: A Bijou terminal workbench for inspecting the issue DAG, triaging findings, and supervising dispatch
summary: Specifies the screen-by-screen UX, comic-book workflow walkthroughs, Bijou component composition, Parley data model, storage/caches, and online/offline GitHub boundaries for taskalisk-ui.
type: proposal
status: draft
visibility: public
created: 2026-12-03T15:25:00-08:00
updated: 2026-12-03T20:35:00-08:00
related:
  - flyingrobots/taskalisk#11
  - flyingrobots/taskalisk#14
  - flyingrobots/taskalisk#33
  - flyingrobots/taskalisk#42
  - docs/rfc/0001-native-milestones.md
  - docs/rfc/0005-cumulative-merge-budgets.md
  - docs/rfc/0007-task-claiming.md
  - docs/decisions/0013-define-the-root-failure-scope-and-board-partition.md
  - docs/decisions/0015-task-claiming.md
  - docs/topics/output/README.md
  - docs/threat-model.md
---

# RFC 0008 · Taskalisk UI

## Table of contents

This document specifies the user experience, mocked screens, step-by-step operator workflows, Bijou component architecture, data structures, storage and cache design, and online/offline GitHub boundaries for `taskalisk-ui`. Use the links below to jump to any section.

- [Overview mind map](#overview-mind-map)
- [Executive summary](#executive-summary)
- [Summary](#summary)
- [Screen-by-screen UI specification](#screen-by-screen-ui-specification)
- [Comic-book workflow walkthroughs](#comic-book-workflow-walkthroughs)
- [Technical design](#technical-design)
- [Online, offline-first, and GitHub boundaries](#online-offline-first-and-github-boundaries)
- [Verification and rollout](#verification-and-rollout)
- [Open decisions](#open-decisions)
- [Appendices](#appendices)

Jump to [Screen-by-screen UI specification](#screen-by-screen-ui-specification) for mocked UI layouts, or to [Comic-book workflow walkthroughs](#comic-book-workflow-walkthroughs) for play-by-play CLI and Parley sequences.

## Overview mind map

`taskalisk-ui` organizes Taskalisk's CLI outputs into five peer screens, a contextual inspector drawer, and explicit confirmation modals fed by one Parley projection. Figure 1 maps the full scope of the workbench.

```mermaid
mindmap
  root((taskalisk-ui))
    Frontier tab
      Ranked ready tasks
      Single batch selection
      Per-member lock_args
      Inspector drawer
    Board tab
      8 adopted columns
      Closed-first precedence
      PR and claim badges
      A02 completeness guard
    DAG tab
      Transitive reduction tree
      Completed parents
      Upstream and downstream
      A02 declared-edge toggle
    Doctor tab
      Grouped issue findings
      C3 excluded seeds
      Strict mode toggle
      Remediation hints
    Bundles tab
      Receipt-relative bundles
      Evaluation records
      Profile comparison
      Cumulative merge budget
```

_Figure 1. Information architecture of taskalisk-ui. Each branch maps to one of the five peer tabs (`Frontier`, `Board`, `DAG`, `Doctor`, `Bundles`) plus the contextual inspector drawer._

Every surface in Figure 1 is a projection of existing `taskalisk` commands and Parley schemas rather than a separate planning engine.

## Executive summary

Taskalisk already computes a transitively reduced dependency graph, ranked frontier, lock-aware dispatch batches, `doctor` diagnostics, and budget plans as versioned Parley JSON Lines, yet operators currently inspect those outputs by reading raw JSON or long `--human` prose in a terminal scrollback buffer. Building `taskalisk-ui` as a Bijou terminal workbench over the `taskalisk` binary gives maintainers and dispatchers an interactive, keyboard-driven view of what is ready, what is blocked, what is broken, and what is in flight—without duplicating compiler logic or bypassing the `Propose, then apply` security boundary.

| Option | Pros | Cons | Remarks |
| --- | --- | --- | --- |
| Bijou TUI consuming `taskalisk` Parley NDJSON via `TaskaliskPort` | Zero duplicated DAG logic; enforces existing trust, `gh` auth, and receipt boundaries; works locally and over SSH; keeps a clean seam for WASM later | Subprocess spawn latency on refresh and what-if simulations | Recommended for Phase 1; aligns with `docs/topics/output/README.md` and `ui/` |
| Rust `issue-dag-core` compiled to WASM + TypeScript/Bijou (`bijou-node` / `bijou-web`) | In-memory library calls for instant what-if planning and bundle replay; optional browser viewer via `GitBrowserAdapter` | Requires `wasm-bindgen` build plumbing and separate browser authority design | Optional experiment triggered by `OD-5` evidence behind `TaskaliskPort` |
| Extend `taskalisk --human` prose only | No new package or runtime dependencies | Cannot support live filtering, split-pane inspection, interactive diffing, or keyboard navigation | Insufficient for multi-agent dispatch and triage |

_Table 1. Architectural options for presenting Taskalisk state. Consuming Parley NDJSON through TaskaliskPort keeps the Rust compiler as the single source of truth while leaving the door open for WASM._

We recommend building `taskalisk-ui` in `ui/` using `@flyingrobots/bijou-tui-app` as a thin, schema-validated presentation and confirmation layer over `TaskaliskPort`.

## Summary

Maintainers and agent coordinators need a fast, structured way to answer four recurring questions: what can we work on next, why is a task blocked or untrusted, which tasks can run concurrently without colliding on `git-locks`, and which open pull requests are ready to merge. Today, answering these questions requires running `taskalisk plan`, `taskalisk doctor`, `taskalisk budget-plan`, and `gh pr status` separately and mentally correlating issue numbers across terminal output.

`taskalisk-ui` solves this by turning Taskalisk's Parley JSON Lines stream into a multi-tab terminal workbench with a persistent status bar, a supplemental inspector drawer, and explicit confirmation modals for any state-changing action. Read-only inspection works both live against GitHub and offline against retained `.parley/receipts/<run>/bundle.json` and `evaluation.json` artifacts.

This RFC specifies the screens, workflows, TypeScript contracts, and acceptance gates needed to implement `taskalisk-ui` without guessing.

## Screen-by-screen UI specification

The workbench uses Bijou's `createTuiAppSkeleton()` framed shell: a top tab bar (`[ ]` to switch), a title header, a tab-owned body (`split`, `grid`, or `pane`), an optional right-side `inspectorDrawer` (`o` to toggle), a full-width separator row, and a two-line footer showing live status and active keybindings. Every screen below shows a representative 80x24 terminal layout alongside what it displays and what actions it supports.

### Screen 1: Splash and initial load

When `make tui` launches, `taskalisk-ui` opens immediately with `"Taskalisk"` centered in the main pane while `TaskaliskPort` streams the initial `taskalisk plan --repo .` or `--offline --from-bundle` run in the background. Figure 2 shows the Bijou-rendered SVG mockup, and Listing 1 provides its accessible text layout.

![Taskalisk UI Screen 1: Splash and initial load rendered from Bijou Surface cells](mockups/01-splash.svg)

_Figure 2. Bijou cell-rendered SVG mockup of Screen 1 (Splash and initial load), generated from `createTaskaliskApp` via `surfaceToSvg`._

```text
 Frontier | Board | DAG | Doctor | Bundles
 Taskalisk
+------------------------------------------------------------------------------+
|                                                                              |
|                                                                              |
|                                                                              |
|                                  Taskalisk                                   |
|                            Loading live plan...                              |
|                                                                              |
|                                                                              |
+------------------------------------------------------------------------------+
\------------------------------------------------------------------------------/
 Status: Taskalisk loading (plan --repo .)
 [ ] pages | l load bundle | r retry | q quit
```

_Listing 1. Mocked 80x24 Splash and initial load screen. The app renders immediately without blocking on GitHub network calls, and offers `l` to switch directly to an offline bundle._

If `taskalisk` fails (missing `gh` auth or offline network), the centered subtitle updates to the Parley error summary and offers `l` (load offline bundle) or `r` (retry) without exiting the TUI. Table 2 maps every component on Screen 1 to the Parley messages that power it.

| Component / region | Bijou primitive | Parley `_schema` & fields | How it powers the UI |
| --- | --- | --- | --- |
| Top tab bar | `createTuiAppSkeleton` | *(static shell tabs)* | Renders peer destinations (`Frontier`, `Board`, `DAG`, `Doctor`, `Bundles`) while `plan` loads |
| Centered title | `stringToSurface`, `surface.blit` | `parley.run.bootstrap@1.1.1` (`tool`, `v`) | Displays `"Taskalisk"` immediately at `init()` without waiting for subprocess output |
| Loading / error subtitle | `stringToSurface`, `alertSurface` | `parley.run.bootstrap` (`run`), `taskalisk.plan` (`ok`, `error_codes`), `parley.end` (`status`) | Shows `"Loading live plan..."` until `parley.end`; on failure displays sanitized `parley.error` message |
| Two-line footer | `inlineStatusBlock`, `shortcutCueBlock` | `UiModel.plan?.provenance`, `parley.run.bootstrap.paths.receipt` | Reports active source mode and `[ ] pages | l load bundle | r retry | q quit` |

_Table 2. Screen 1 (Splash) component-to-message mapping. The shell renders immediately and promotes the first plan only on `parley.end`._

If startup fails (`parley.startup.failed` on stderr with exit `3`, or `ok: false`), the Splash subtitle displays the sanitized error and waits for explicit user input (`l` to open `Bundles`, or `r` to retry) rather than silently substituting a saved bundle.

### Screen 2: Frontier tab

Once `plan` completes, the `Frontier` tab opens as the default workspace in a 1/3 + 2/3 horizontal split. The left pane lists dependency-ready frontier tasks sorted by planning rank and shows dispatch eligibility (`Q2`) alongside single-batch selection (`[Batch]` vs `[Skipped]`); the right pane displays the selected issue's frontmatter metadata, `.holds`/`.meters`, per-member `git locks with` preview arguments (not acquired grants), linked open pull requests, and home-checkout recoverable branches. Figure 3 shows the Bijou-rendered SVG mockup, and Listing 2 provides its accessible text layout.

![Taskalisk UI Screen 2: Frontier tab rendered from Bijou Surface cells](mockups/02-frontier.svg)

_Figure 3. Bijou cell-rendered SVG mockup of Screen 2 (Frontier tab) using `createTuiAppSkeleton`, `split`, `boxSurface`, `badge`, and `separatorSurface`._

```text
 Frontier | Board | DAG | Doctor | Bundles
 Taskalisk — flyingrobots/taskalisk (33 open nodes, 3 frontier, 2 batch)
+-------------------------+----------------------------------------------------+
| > #191 Claim auth       | #191 Define the task-claim authority               |
|     [Batch] ready       | [decision] [4h] [Q2 ready]                         |
|   #197 Hold expl        |----------------------------------------------------|
|     [Batch] ready       | Holds: (none)   Meters: cargo-build*1              |
|   #196 Same-host        | Member lock_args: --sem cargo-build                |
|     [Skipped] ready     |----------------------------------------------------|
|                         | Linked PRs: (none)                                 |
|                         | Branches:   (none in home checkout)                |
|                         | Press [b] batch preview or [e] propose             |
+-------------------------+----------------------------------------------------+
\------------------------------------------------------------------------------/
 Status: Frontier ready (3 frontier, 2 in batch; Doctor not run)
 j/k select | [ ] tabs | b batch | e propose | o inspector | q quit
```

_Listing 2. Mocked Frontier tab (1/3 + 2/3 split). Operators see planning rank, single-batch selection (`[Batch]`/`[Skipped]`), per-member `lock_args` preview, and an honest `Doctor not run` status._

On `Frontier`, operators can move selection (`j`/`k` or arrows), toggle the `o` inspector drawer for `score.terms` or run a live `plan --explain OWNER/REPO#N`, press `b` to inspect per-member `lock_args` previews (which acquire no locks), press `e` to propose a `.blocked_by` edge edit once A03 ships, or press `r` to re-run `taskalisk plan`. Table 3 details how every component on Screen 2 binds to Parley messages.

| Component / region | Bijou primitive | Parley `_schema` & fields | How it powers the UI |
| --- | --- | --- | --- |
| Header bar | `createTuiAppSkeleton` | `taskalisk.plan` (`source.repository`, `metrics.open_node_count`, `open_frontier_count`, `batch.length`) | Shows qualified repo name, open graph node count, top-level frontier count, and batch size |
| Left frontier list | `explorationListBlock` | `taskalisk.frontier_node` (`rank`, `id`, `title`, `size_hours`, `status`) | Sorts rows strictly by `rank` ascending; anchors cursor to `selectedIssueId` |
| Batch / Skipped pill | `badge` | `taskalisk.batch` (`members[].id`, `skipped[].id`, `skipped[].reason`) | Renders `[Batch]` if `id` is in `members`, or `[Skipped]` with core exclusion reason |
| Right detail header | `stringToSurface`, `badge` | `taskalisk.frontier_node` (`id`, `title`, `type`, `size_hours`, `derived_status`, `status`, `rank`) | Displays sanitized title, type/size pills, and Q1/Q2 readiness flags |
| Resources & `lock_args` | `separatorSurface`, `stringToSurface` | `taskalisk.frontier_node` (`holds`, `meters`) + `taskalisk.batch@1.1.0` (`members[].lock_args`) | Shows `none`, `unrepresentable` (`null`), emitted array, or `historical-unknown` (`1.0.0`) |
| PRs & branches | `separatorSurface`, `stringToSurface` | `taskalisk.frontier_node` (`linked_open_prs`, `recoverable_branches`) + `plan.source.repository` | Lists PR `#` and `isDraft`; marks remote repos `"not observed in home checkout"` |
| `o` Inspector drawer | `inspectorDrawer`, `inspectorPanelBlock` | `frontier_node.score.terms`, `parley.end.receipt`, or live `taskalisk.explanation` | Shows score breakdown immediately; runs `plan --explain` live on demand |
| Footer status | `inlineStatusBlock` | `UiModel.plan.provenance`, `UiModel.doctor` | Shows frontier/batch totals and `"Doctor not run"` until Doctor completes |

_Table 3. Screen 2 (Frontier) component-to-message mapping. Planning rank and batch selection stay distinct from resource acquisition._

In summary, `Frontier` separates planning rank, single-batch selection, and per-member `lock_args` previews while deferring actual lock acquisition to the executor.

### Screen 3: Board tab

The `Board` tab projects the selected milestone view's member set into Taskalisk's adopted eight-column partition (`docs/views.md`, ADR 0013): `Done`, `Not planned`, `In review`, `Active`, `Parked`, `Blocked`, `Ready`, and `Waiting`. Closed-state rules precede open-state rules, while claims, stalled execution, and merge predicates appear as badges or inspector evidence rather than replacement columns. An unknown close reason, unmatched member state, or incomplete required input marks the current canonical board unavailable as a whole rather than guessing missing columns; before the A02 board capability ships, `Board` renders an explicit unavailable banner naming the missing capability. Pressing `m` opens a milestone container picker when multiple milestones exist, updating `activeMilestoneId`. Figure 4 shows the Bijou-rendered SVG mockup, and Listing 3 provides its accessible text layout.

![Taskalisk UI Screen 3: Board tab rendered from Bijou Surface cells](mockups/03-board.svg)

_Figure 4. Bijou cell-rendered SVG mockup of Screen 3 (Board tab) using a 4x2 `grid` for the eight adopted columns (`Done`, `Not planned`, `In review`, `Active`, `Parked`, `Blocked`, `Ready`, `Waiting`)._

```text
 Frontier | Board | DAG | Doctor | Bundles
 Taskalisk — Board: #144 Rust cutover (8 adopted columns)
+-----------------+-----------------+-----------------+-----------------+
| Done (2)        | NotPln (1)      | InRev (1)       | Active (1)      |
| #175            | #140            | #10 [PR]        | #201 [L]        |
| #170            |                 |                 |                 |
+-----------------+-----------------+-----------------+-----------------+
| Parked (1)      | Blockd (3)      | Ready (3)       | Wait (1)        |
| #189            | #192            | > #191          | #198            |
|                 | #193, #194      | #196, #197      |                 |
+-----------------+-----------------+-----------------+-----------------+
\------------------------------------------------------------------------------/
 Status: Board: #144 Rust cutover (8 adopted columns, 13 members)
 h/l column | j/k card | m milestone | enter inspect | o drawer | q quit
```

_Listing 3. Mocked Board tab showing the eight adopted columns. Claims, PR state, and merge predicates render as card badges rather than replacing columns._

Operators move across columns (`h`/`l`), select cards (`j`/`k`), filter by milestone container (`m`), or press `enter` to open the card in the `o` inspector drawer. Rather than collapsing trust, readiness, lease, PR, and completion into one exclusive lifecycle state, `taskalisk-ui` models them as independent observation groups that project onto the board columns, as shown in Figure 5.

```mermaid
flowchart LR
    subgraph Facts["Independent Observation Groups"]
        Adm["Admission & Trust (C3)"]
        Cls["Closure (completed / not planned)"]
        Prf["Disposition (active / parked / blocked)"]
        Rdy["Readiness & Dispatch (Q1 / Q2)"]
        Clm["Claims & Execution (ADR 0015)"]
        Pr["PR & Merge Evidence (C12 / C13)"]
    end

    Adm -->|"excluded"| Diag["Doctor / Opaque Blocker"]
    Cls -->|"closed rules first"| DoneCol["Done / Not planned"]
    Pr -->|"linked open PR badge"| OpenCols["In review / Active / Parked / Blocked / Ready / Waiting"]
    Prf --> OpenCols
    Rdy --> OpenCols
    Clm -->|"claim/lease badge"| OpenCols
```

_Figure 5. Projection from independent observation groups onto the eight board columns and Doctor diagnostics. A blocked task can still carry an active lease or open PR badge without altering its column precedence._

Keeping observation groups independent ensures an operator sees every relevant fact—such as a blocked task with an open PR or an expired lease with unknown worker shutdown—without hiding one behind another. Table 4 maps each Board component to its driving Parley fields.

| Component / region | Bijou primitive | Parley `_schema` & fields | How it powers the UI |
| --- | --- | --- | --- |
| Milestone header | `createTuiAppSkeleton` | `taskalisk.plan` (`source.repository`) + `UiModel.activeMilestoneId` | Displays active milestone root and member count; marks board unavailable if inputs are incomplete |
| 8-column `grid` | `grid`, `boxSurface` | A02 producer/view capability (complete member domain, closure state/reason, profile status, Q1/Q2, completeness) | Assigns cards via closed-first precedence (`Done`, `Not planned`, `In review`, `Active`, `Parked`, `Blocked`, `Ready`, `Waiting`); stays unavailable until A02 ships |
| Card status badges | `badge` | `linked_open_prs[].isDraft`, claim observation (A04), merge evidence (A04) | Overlays `[PR]`, `[Leased]`, or `[Stalled]` badges without altering column placement |
| Footer totals | `inlineStatusBlock` | Sum of members across the 8 `BoardPartition` columns | Reports exact member total and active milestone filter |

_Table 4. Screen 3 (Board) component-to-message mapping. Closed-state precedence and independent observation badges prevent state collapse._

The `Board` tab therefore stays unavailable until the A02 producer/view capability supplies the complete selected member domain and closure states.

### Screen 4: DAG tab

The `DAG` tab presents a collapsible, transitively reduced dependency tree on the left (using Bijou's `treeView` / `hierarchyBlock` pattern) and an edge-neighborhood detail pane on the right showing direct open blockers, closed `completed_parents` leaves, downstream reachable dependents, and cross-repository edges. Because `taskalisk.edge` emits only edges of the transitively reduced open graph, removed transitive edges are shown only as a count (`metrics.transitive_redundant_edges_removed_count`), and a declared-edge toggle remains disabled until a future A02 producer extension emits declared edges alongside provenance. Figure 6 shows the Bijou-rendered SVG mockup, and Listing 4 provides its accessible text layout.

![Taskalisk UI Screen 4: DAG tab rendered from Bijou Surface cells](mockups/04-dag.svg)

_Figure 6. Bijou cell-rendered SVG mockup of Screen 4 (DAG tab) showing the transitive-reduced dependency tree, `(p)` `completed_parents` leaf, and neighborhood detail._

```text
 Frontier | Board | DAG | Doctor | Bundles
 Taskalisk — Dependency DAG (reduced: 33 nodes, 25 edges)
+-----------------------------------+------------------------------------------+
| v #191 Claim authority            | Selected: flyingrobots/taskalisk#191     |
|   +-- #192 Reserve leases         |------------------------------------------|
|   |   +-- #194 Gate writes        | Upstream Blockers:                       |
|   +-- #198 Store claims           |   (none -- root of frontier)             |
|       +-- #200 Verify host        |                                          |
| v #10 Lifecycle [InRev]           | Reachable Descendants (4):               |
|   +-- #15 Resume stalled          |   -> #192 Reserve leases [open]          |
|   +-- #9 Preflight                |   -> #198 Store claims [open]            |
|   (p) #126 [closed]               |   -> #194 Gate writes (indirect)         |
|                                   |   -> #200 Verify host (indirect)         |
+-----------------------------------+------------------------------------------+
\------------------------------------------------------------------------------/
 Status: DAG focused on #191 (4 reachable descendants)
 j/k move | space fold | f focus | p completed | e propose | q quit
```

_Listing 4. Mocked DAG tab. The left tree renders the transitive reduction plus `(p)` `completed_parents` leaves cleanly within 80 columns while the right pane lists upstream and downstream neighborhoods._

Operators can fold/unfold subtrees (`space`), focus the view onto a single issue's cone (`f`), toggle `(p)` `completed_parents` leaves (`p`), or press `e` to open the edge-target picker and propose adding or removing a `.blocked_by` edge. Table 5 maps each DAG component to its Parley fields.

| Component / region | Bijou primitive | Parley `_schema` & fields | How it powers the UI |
| --- | --- | --- | --- |
| Header bar | `createTuiAppSkeleton` | `taskalisk.plan.metrics` (`open_node_count`, `reduced_open_edge_count`) | Shows open graph node and reduced-edge counts |
| Left dependency tree | `hierarchyBlock` | `taskalisk.edge` (`from`, `to`, `evidence`) + `taskalisk.node` / `frontier_node` (`id`, `title`, `derived_status`, `completed_parents`) | Renders collapsible reduced tree, `(p)` closed-parent leaves, diamond aliases, and external refs |
| Upstream blockers | `separatorSurface`, `stringToSurface` | `taskalisk.node` / `frontier_node` (`open_parents`, `completed_parents`) | Lists direct `.blocked_by` prerequisites and their open/closed state |
| Downstream dependents | `separatorSurface`, `stringToSurface` | `taskalisk.node` / `frontier_node` (`directly_unlocks`) + `taskalisk.edge` | Lists direct unlocks and reachable indirect descendants |
| Removed edge metric | `stringToSurface`, `shortcutCueBlock` | `taskalisk.plan.metrics.transitive_redundant_edges_removed_count` | Displays removed transitive count; declared/reduced toggle stays unavailable until A02 |

_Table 5. Screen 4 (DAG) component-to-message mapping. Adjacency comes from `taskalisk.edge` and node parent/child arrays._

The `DAG` tab thus keeps reduced-graph navigation honest without fabricating unemitted declared edges.

### Screen 5: Doctor tab

The `Doctor` tab groups `taskalisk doctor` findings by severity and issue (`taskalisk.untrusted-author`, `taskalisk.estimate-missing`, `profile.D5`, or `profile.X3`). Exit `1` means an error finding—or a warning under `--strict`—is present, while warning-only runs with `--strict` off finish at exit `0`; in both cases, the UI publishes the complete findings instead of treating exit `1` as a transport failure, and preserves C3 content exclusion by never fetching or displaying untrusted issue titles or bodies. Figure 7 shows the Bijou-rendered SVG mockup, and Listing 5 provides its accessible text layout.

![Taskalisk UI Screen 5: Doctor tab rendered from Bijou Surface cells](mockups/05-doctor.svg)

_Figure 7. Bijou cell-rendered SVG mockup of Screen 5 (Doctor tab) using `badge`, `alertSurface`, and `separatorSurface`._

```text
 Frontier | Board | DAG | Doctor | Bundles
 Taskalisk — Doctor Diagnostics (1 error, 2 warnings, strict=off)
+-------------------------------+----------------------------------------------+
| [WRN] > #210 [excluded]       | [!] untrusted-author: not in allowlist       |
|   taskalisk.untrusted-author  | Subject: flyingrobots/taskalisk#210          |
| [WRN]   #189                  |----------------------------------------------|
|   taskalisk.estimate-missing  | Impact (C3):                                 |
| [ERR]   #42                   |   Excluded from compiled DAG & Frontier.     |
|   profile.D5                  |   Jump to DAG disabled (no graph node).      |
|                               |----------------------------------------------|
|                               | Remediation:                                 |
|                               |   Review issue body manually before trust.   |
+-------------------------------+----------------------------------------------+
\------------------------------------------------------------------------------/
 Status: Doctor: 1 error, 2 warnings (strict=off)
 j/k select | s strict | o drawer | enter DAG | r rerun | q quit
```

_Listing 5. Mocked Doctor tab. Untrusted issues and validation errors are isolated here with clear impact and remediation guidance._

Operators can toggle `--strict` (`s`), jump to an admitted issue in the `DAG` tab (`enter`, disabled for excluded seeds with no admitted graph node), or open the raw Parley finding record in the `o` inspector drawer. Table 6 maps each Doctor component to its Parley fields.

| Component / region | Bijou primitive | Parley `_schema` & fields | How it powers the UI |
| --- | --- | --- | --- |
| Header summary | `createTuiAppSkeleton` | `taskalisk.doctor` (`errors`, `warnings`, `strict`, `outcome`) | Displays total errors/warnings and `strict=on/off`; publishes cleanly even on exit `1` |
| Left findings list | `explorationListBlock`, `badge` | `taskalisk.doctor.issue` (`subject`, `errors`, `warnings`, `findings[].code`) | Groups issues with non-empty findings; renders `[ERR]`/`[WRN]` badges; labels excluded seeds `#N [excluded]` |
| Right alert & detail | `alertSurface`, `separatorSurface` | `taskalisk.doctor.issue.findings[]` (`code`, `severity`, `message`) | Renders sanitized finding message, C3 exclusion impact, and remediation guidance |
| Navigation action | `shortcutCueBlock` | `doctor.issue.subject` checked against `UiModel.plan?.nodesById` | Enables `enter` ("Jump to DAG") only when `subject` is an admitted graph node |

_Table 6. Screen 5 (Doctor) component-to-message mapping. Excluded untrusted seeds never trigger body fetches or fake graph nodes._

`Doctor` therefore keeps diagnostic severity, C3 exclusion, and admitted graph navigation strictly separated.

### Screen 6: Bundles tab

The `Bundles` tab provides first-class offline replay and merge-budget analysis over `.parley/` artifacts—distinguishing observation bundles (`bundle.json`), evaluation records (`evaluation.json`), and Parley result/receipt streams (`receipt-*.jsonl`)—running `taskalisk plan --offline --from-bundle`, `--from-record`, `compare-plans`, and `budget-plan` without touching GitHub. Because observation bundles deliberately omit titles, URLs, labels, and recoverable branches, the UI preserves that absence rather than filling it from a live cache or implying no branch exists. Figure 8 shows the Bijou-rendered SVG mockup, and Listing 6 provides its accessible text layout.

![Taskalisk UI Screen 6: Bundles tab rendered from Bijou Surface cells](mockups/06-bundles.svg)

_Figure 8. Bijou cell-rendered SVG mockup of Screen 6 (Bundles tab) using `badge` and `tableSurface` for `budget-plan` output, preserving omitted titles in observation-bundle replay._

```text
 Frontier | Board | DAG | Doctor | Bundles
 Taskalisk — Offline Bundles & Budget Plans (.parley/receipts/)
+---------------------------------+--------------------------------------------+
| > 01M8Z/bundle.json             | [OFFLINE REPLAY] titles omitted            |
|     33 nodes | bundle           |--------------------------------------------|
|   01M8Z/evaluation.json         | Step     | Delta | Used | Headroom         |
|     33 nodes | evaluation       | Baseline | 0     | 95   | 5                |
|   01M8Z.jsonl                   | 1. #191  | -20   | 75   | 25               |
|     plan | 2026-12-03           | 2. #197  | +15   | 90   | 10               |
|                                 | Rev #197 | +15   | 110  | OVER             |
+---------------------------------+--------------------------------------------+
\------------------------------------------------------------------------------/
 Status: Loaded bundle.json (offline; titles and branches omitted)
 j/k select | enter load | c compare-plans | b budget-plan | q quit
```

_Listing 6. Mocked Bundles tab. Loading a bundle populates `PlanObservation` in offline mode (omitting unrecorded titles) while `budget-plan` renders prefix headroom and `first_failure`/`violations` without negative headroom._

Pressing `enter` activates the selected bundle across plan-backed tabs (updating the header badge to `[OFFLINE]` via `provenance.source` and clearing any prior live `UiModel.doctor` until `doctor --bundle FILE` runs), while `c` runs `compare-plans` between two profiles and `b` recalculates `budget-plan`. Table 7 maps each Bundles component to its Parley and artifact inputs.

| Component / region | Bijou primitive | Parley `_schema` & inputs | How it powers the UI |
| --- | --- | --- | --- |
| Left artifact list | `explorationListBlock` | `.parley/receipts/<run>/bundle.json`, `evaluation.json`, `*.jsonl` metadata | Lists retained artifacts with kind, compiled node count, and capture timestamp |
| Source & omission banner | `badge`, `stringToSurface` | `UiModel.plan.provenance.source`, `plan.artifact_hash`, `frontier_node.title` | Binds `OFFLINE REPLAY` badge strictly to `provenance.source` and notes omitted titles/branches |
| Budget table | `tableSurface` | `taskalisk.budget_plan` (`catalog`, `estimates`, `recommended`, `requested_order.first_failure`, `batch.violations`, `ignored_untrusted`) | Renders baseline usage, signed deltas, non-negative step headroom, `[OVER]` violations, and missing estimates |
| Profile comparison | `denseComparisonBlock` | `taskalisk.plan_comparison` (`v1.2.0`) | Shows semantic changes between `--before` and `--after` profiles on the same bundle |

_Table 7. Screen 6 (Bundles) component-to-message mapping. All calculations come from `budget-plan` and `compare-plans` without UI re-evaluation._

`Bundles` makes offline inspection deterministic while preventing stale live diagnostics or unrecorded titles from leaking into replay views.

### Screen 7: Inspector drawer and confirmation modals

Pressing `o` on any tab slides open Bijou's `inspectorDrawer` on the right to show `score.terms`, Parley receipts, or live `taskalisk.explanation` records; pressing `e` opens an edge-target picker overlay (choose add/remove direction and target issue) that requests the backend proposal before opening the blocking confirmation modal (`binaryDecisionBlock` / `transientOverlayBlock`) with Cancel as the default action. Ordinary `q` exits cleanly unless a pending write operation or unsaved local state requires confirmation. Every write control requires a backend-produced immutable proposal and approval binding (reusing `taskalisk create --title --body-file` / `--approve` once a draft-composition flow is added, and extending `edit` with explicit proposal/apply semantics before enabling UI edge writes in A03), preserving E8's optimistic issue-write guarantee without claiming remote compare-and-swap. Figure 9 shows the Bijou-rendered SVG mockup of the `Propose, then apply` edge-edit modal, and Listing 7 provides its accessible text layout.

![Taskalisk UI Screen 7: Propose-then-apply edge-edit modal rendered from Bijou Surface cells](mockups/07-edge-modal.svg)

_Figure 9. Bijou cell-rendered SVG mockup of Screen 7 (Confirm Edge Edit modal) showing backend-bound proposal metadata and Cancel-by-default._

```text
 Frontier | Board | DAG | Doctor | Bundles
 Taskalisk — flyingrobots/taskalisk (33 open nodes, 3 frontier, 2 batch)
+-------------------------+----------------------------------------------------+
| > #191 Claim auth       | +------------------------------------------------+ |
|     [Batch] ready       | | Confirm Edge Edit (Propose, then apply)        | |
|   #197 Hold expl        | |------------------------------------------------| |
|     [Batch] ready       | | Proposal:         edge_edit proposal (A03)     | |
|   #196 Same-host        | | Target:           flyingrobots/taskalisk#191   | |
|     [Skipped] ready     | | Diff:             .blocked_by: [] -> [#189]    | |
|                         | | Approval binding: prop_8f2a... (sha256:9f4c..) | |
|                         | |                                                | |
|                         | |   [n/esc] Cancel (default)   [y] Apply         | |
+-------------------------+----------------------------------------------------+
\------------------------------------------------------------------------------/
 Status: Awaiting confirmation for proposal on #191
 n/esc cancel (default) | y confirm
```

_Listing 7. Mocked Propose-then-apply edge-edit modal. The exact target issue, YAML diff, and proposal approval binding are displayed before any write command executes._

No mutating CLI command (`edit`, `create --approve`) can run without passing through this modal. Table 8 maps each overlay and modal component to its Parley and proposal inputs.

| Component / region | Bijou primitive | Parley `_schema` & fields | How it powers the UI |
| --- | --- | --- | --- |
| Write confirmation modal | `binaryDecisionBlock`, `transientOverlayBlock`, `boxSurface` | Backend proposal contract (A03) / `taskalisk.create` (`approval`) | Freezes target, YAML diff, and `Proposal approval binding` with Cancel (`n`/`esc`) as default |
| Post-apply outcome banner | `alertSurface` | `taskalisk.edge_edit` (`changed`) + `parley.error` + process exit + post-edit `plan.error_codes` | Derives effect independently: valid `changed: true` survives exit `2`/`4`; missing conclusive evidence stays unknown |
| Command palette (`ctrl+p`) | `createTuiAppSkeleton` | `KeyMap` + `UiModel.plan?.provenance.source` + backend capability manifest | Filters actions to those supported by the active source mode and pinned CLI version |

_Table 8. Screen 7 (Modals & overlays) component-to-message mapping. Proposals bind target, diff, and policy context before any write runs._

All mutating interactions therefore stay explicitly bounded, Cancel-safe, and auditable.

## Comic-book workflow walkthroughs

The three walkthroughs below trace common operator tasks panel by panel, pairing each mocked state transition with the exact keystroke, CLI invocation, and Parley `_schema` messages exchanged. Figure 10 gives the high-level operator journey across these flows.

```mermaid
journey
    title Operator session in taskalisk-ui
    section Startup and load
      Launch make tui: 5: Operator
      Stream plan Parley JSON: 4: UI
      Inspect status footer: 5: Operator
    section Triage and explore
      Check Doctor tab for findings: 4: Operator
      Open inspector drawer on issue: 5: Operator
      Inspect DAG blockers and PRs: 5: Operator
    section Act with approval
      Propose edge edit or batch: 4: Operator
      Review diff in modal: 5: Operator
      Confirm and refresh plan: 5: Operator
```

_Figure 10. End-to-end operator journey in taskalisk-ui. Discovery and inspection happen without side effects, while mutations pause at an explicit confirmation modal._

### Workflow A: Morning triage and lock-aware batch dispatch

This workflow takes an operator from launch to selecting a collision-free dispatch batch and copying its `git locks with` arguments. Table 9 walks through all four panels.

| Panel | Operator action | Screen state | CLI command invoked | Parley `_schema` messages consumed |
| --- | --- | --- | --- | --- |
| 1. Launch | Run `make tui` in the repo root | Splash screen (Listing 1) shows centered `Taskalisk` and `Loading live plan...` | `taskalisk plan --repo . --capture-bundle` | `taskalisk.plan` (`1.0.0`/`1.3.0`), streaming `taskalisk.node`, `taskalisk.edge` |
| 2. Land on Frontier | Wait for stream end (`parley.end`) | `Frontier` tab (Listing 2) shows 3 ranked tasks and `[Batch]`/`[Skipped]` badges | *(none — projection complete)* | `taskalisk.frontier_node` (`1.0.0`/`1.1.0`), `taskalisk.batch` (`1.0.0`/`1.1.0` with per-member `lock_args`) |
| 3. Inspect score | Press `o` on `#191` | Right `inspectorDrawer` slides open showing `score.terms` and `.meters` (or runs `plan --explain` live) | *(optional live)* `taskalisk plan --repo . --explain flyingrobots/taskalisk#191` | Uses `score.terms` from `frontier_node`, or `taskalisk.explanation` on live `--explain` |
| 4. Preview batch | Press `b` on `[Batch]` | Modal displays per-member `lock_args` preview (`--sem cargo-build`); no resource is acquired | *(read-only preview; admission belongs to executor)* | `taskalisk.batch.v1.1.0` (`members[].lock_args`) |

_Table 9. Panel-by-panel walkthrough of Workflow A (Morning triage and batch dispatch). Zero GitHub writes occur during triage._

At the end of Workflow A, the operator has inspected planner readiness, single-batch selection, and per-member resource arguments; actual claim acquisition and admission remain the executor's responsibility.

### Workflow B: Diagnosing a finding and proposing an edge edit

This workflow shows how an operator investigates a `doctor` warning, inspects the dependency graph, and safely adds a missing `.blocked_by` edge. Figure 11 shows the sequence diagram for the write gate, and Table 10 gives the panel-by-panel walkthrough.

```mermaid
sequenceDiagram
    actor Op as Operator
    participant UI as taskalisk-ui (Bijou)
    participant Modal as Confirm Modal
    participant CLI as taskalisk CLI
    participant GH as GitHub / Git Locks

    Op->>UI: Press e to propose blocker edge
    UI->>CLI: Request immutable edge-edit proposal
    CLI-->>UI: Proposal + target + proposal approval binding
    UI->>Modal: Freeze target, diff, and binding (Cancel default)
    Op->>Modal: Confirm with y (or cancel with n / esc)
    Modal->>CLI: Apply bound proposal to backend
    CLI->>GH: Optimistic E8 write (reread + PATCH)
    GH-->>CLI: Write response
    CLI-->>UI: edge_edit result + parley.error + exit status
    Note over UI: UI projects applied / no-op / unknown
    UI->>CLI: Separate live plan for reconciliation
    UI-->>Op: Update DAG, provenance, and status footer
```

_Figure 11. Propose-then-apply sequence for mutating operations. No write leaves the UI without an explicit operator confirmation against the exact previewed digest._

| Panel | Operator action | Screen state | CLI command invoked | Parley `_schema` messages consumed |
| --- | --- | --- | --- | --- |
| 1. Switch to Doctor | Press `]` three times to `Doctor` | `Doctor` tab (Listing 5) highlights `[WRN] #210 [excluded] taskalisk.untrusted-author` and `[ERR] #42 profile.D5` | `taskalisk doctor --repo .` | `taskalisk.doctor` (`1.0.0`), `taskalisk.doctor.issue` (`1.0.0`–`1.3.0` with nested `findings[]`) |
| 2. Jump to DAG | Press `[` to `Frontier`, select `#191`, switch to `DAG` (`]`) | `DAG` tab (Listing 4) focuses `#191` and shows 4 reachable descendants (`#192`, `#198`, `#194`, `#200`) | *(none — switches tab preserving `selectedIssueId`)* | Uses `PlanObservation.nodesById` and `edges` |
| 3. Propose edit | Press `e`, pick add-blocker `#189` in target picker | Confirm modal (Listing 7) freezes `.blocked_by` diff and proposal approval binding (Cancel default) | New versioned backend edge-edit proposal contract (required before A03) | New proposal schema (no existing result schema ID/version assigned) |
| 4. Apply & reconcile | Press `y` in Confirm Modal | Modal closes; valid `edge_edit.changed: true` remains applied on exit `2` or `4` (lost output leaves effect unknown); separate live `plan` reconciles | Apply bound proposal, then separate live `taskalisk plan --repo .` | `taskalisk.edge_edit` (`2.0.0` result), `parley.error`, then fresh `taskalisk.plan` stream |

_Table 10. Panel-by-panel walkthrough of Workflow B (Doctor triage to approved edge edit). The backend proposal contract ensures the operator sees the exact diff and approval binding before GitHub is touched._

Workflow B keeps `Propose, then apply` intact even inside a fast keyboard-driven TUI.

### Workflow C: Offline bundle replay and cumulative merge budget

When GitHub is unreachable or an operator wants to inspect a historical snapshot, `taskalisk-ui` switches seamlessly to offline `.parley` bundles. Table 11 traces the four panels.

| Panel | Operator action | Screen state | CLI command invoked | Parley `_schema` messages consumed |
| --- | --- | --- | --- | --- |
| 1. Open Bundles | Press `l` on degraded Splash (or `]` to `Bundles`) | `Bundles` tab (Listing 6) lists `.parley/receipts/<run>/bundle.json`, `evaluation.json`, and `*.jsonl` | *(local `fs.readdir` + capture metadata in `.parley/receipts/`)* | *(none — local file metadata)* |
| 2. Load bundle | Press `enter` on `bundle.json` | Header displays `[OFFLINE]`; plan tabs populate while preserving omitted titles/branches (`Doctor` stays separate) | `taskalisk plan --offline --from-bundle .parley/receipts/<run>/bundle.json` | `taskalisk.plan`, `taskalisk.node`, `taskalisk.edge`, `taskalisk.frontier_node`, `taskalisk.batch` |
| 3. Compare profiles | Press `c` | Detail pane shows semantic changes between two planning profiles on the same bundle | `taskalisk compare-plans --from-bundle ... --before ... --after ...` | `taskalisk.plan_comparison` (`v1.2.0`) |
| 4. Check merge budget | Press `b` | Detail pane renders `ci-runtime-mb` prefix usage, headroom, and `[OVER]` steps | `taskalisk budget-plan --from-bundle ... --catalog ...` | `taskalisk.budget_plan` |

_Table 11. Panel-by-panel walkthrough of Workflow C (Offline bundle replay and budget planning). Zero network calls or `gh` tokens are required._

Workflow C makes UI development, testing, and air-gapped plan review completely deterministic.

## Technical design

`taskalisk-ui` runs as a TypeScript Node.js application in `ui/` that communicates with `taskalisk` through a typed `TaskaliskPort` interface, decodes Parley NDJSON into immutable `PlanObservation`, `DoctorObservation`, and `ExplanationObservation` records, and renders Bijou `Surface` trees.

### Bijou blocks and component composition

Every screen composes existing primitives and standard blocks from `@flyingrobots/bijou`, `@flyingrobots/bijou-tui`, and `@flyingrobots/bijou-tui-app` rather than custom ANSI string manipulation. Table 12 maps each UI region to its Bijou building blocks.

| UI region | Bijou package | Primitives and blocks used | Composition role |
| --- | --- | --- | --- |
| Outer shell, tabs, header, footer, command palette | `@flyingrobots/bijou-tui-app` | `createTuiAppSkeleton` | Owns tab bar, title line, `[ ]` navigation, `ctrl+p` palette, and 2-line footer (ordinary quit exits cleanly unless a pending operation exists) |
| Split & grid layouts | `@flyingrobots/bijou-tui` | `split`, `grid`, `pane` (`FrameLayoutNode`) | Powers `Frontier` (1/3+2/3), `Board` (4x2 8-col grid), `DAG`, `Doctor`, and `Bundles` |
| Splash & centered title | `@flyingrobots/bijou` | `createSurface`, `stringToSurface`, `surface.blit` | Renders centered `"Taskalisk"` + status subtitle (`ui/src/app.ts`) |
| Selectable lists & trees | `@flyingrobots/bijou` | `explorationListBlock`, `hierarchyBlock`, `browsableList` | Renders ranked `Frontier`, `Doctor` findings, `Bundles`, and `DAG` tree |
| Right-hand detail & comparison panes | `@flyingrobots/bijou` | `inspectorPanelBlock`, `denseComparisonBlock`, `tableSurface`, `badge` | Formats issue metadata, `budget-plan` tables, and `compare-plans` diffs |
| Supplemental drawer | `@flyingrobots/bijou-tui` | `inspectorDrawer` (`o` toggle) | Slides over right edge for Parley receipts, score explanations, and raw fields |
| Write & quit modals | `@flyingrobots/bijou` | `binaryDecisionBlock`, `transientOverlayBlock`, `alertSurface` | Gates `taskalisk edit`, `create --approve`, and quit confirmation |
| Footer status & key cues | `@flyingrobots/bijou` | `inlineStatusBlock`, `shortcutCueBlock`, `separatorSurface` | Displays live/offline badge, error counts, and active keybindings |

_Table 12. Mapping from taskalisk-ui screens to Bijou packages, components, and standard blocks._

Using Bijou's `Surface` and `LayoutNode` abstractions keeps every view testable offline via `createTestContext()` without a real TTY.

### System architecture and hexagonal port

The UI separates process management (the CLI adapter), Parley schema decoding, pure state projection, and Bijou rendering into distinct layers. Figure 12 shows the system components and external boundaries.

```mermaid
flowchart LR
    subgraph Terminal["Operator Terminal"]
        Bijou["Bijou TUI Shell (ui/)"]
    end

    subgraph Adapter["CLI & Bundle Adapter"]
        Runner["Subprocess Runner"]
        Parser["Parley NDJSON Validator"]
    end

    subgraph Core["Taskalisk Binary (Rust)"]
        Plan["taskalisk plan"]
        Doctor["taskalisk doctor"]
        Edit["taskalisk edit"]
        Compare["compare-plans / budget-plan"]
    end

    subgraph External["External & Local State"]
        GH["GitHub (via gh)"]
        Bundles[".parley/ bundles & receipts"]
        Locks["git-locks store"]
    end

    Bijou -->|"User action / refresh"| Runner
    Runner -->|"spawn + args"| Core
    Core -->|"stdout + stderr NDJSON"| Parser
    Parser -->|"typed Model"| Bijou
    Core <-->|"read / approved write"| GH
    Core <-->|"capture / replay"| Bundles
    Core -.->|"emit lock_args"| Locks
```

_Figure 12. System architecture of taskalisk-ui. All GitHub and bundle I/O flows through the Taskalisk binary's declared Parley output contract._

Because Taskalisk already isolates pure DAG compilation (`issue-dag-core`) and bundle replay (`issue-dag-bundle`) from `gh` and `git` I/O (`issue-dag-gh`, `issue-dag-git`), `taskalisk-ui` hides `Runner` + `Parser` behind a `TaskaliskPort` TypeScript interface. Figure 13 shows how `TaskaliskPort` supports the Phase 1 CLI subprocess adapter today and a future `wasm32` `issue-dag-core` + `GitBrowserAdapter` (`bijou-web`) path later.

```mermaid
flowchart LR
    UI["Bijou Views & State (ui/)"] --> Port["TaskaliskPort"]
    Port -->|"Phase 1: Terminal"| Sub["CliSubprocessAdapter (taskalisk + gh + git)"]
    Port -->|"Phase 2+: Optional (OD-5)"| Wasm["WasmCoreAdapter (issue-dag-core WASM)"]
    Wasm -->|"Browser (bijou-web)"| GitBrowser["GitBrowserAdapter (GitHub REST / GraphQL)"]
    Wasm -->|"Offline"| Bundle["BundleBytesAdapter (.parley bundle)"]
```

_Figure 13. Hexagonal adapter seam for taskalisk-ui. Putting TaskaliskPort between Bijou views and the Rust engine lets the same UI run over the CLI today and over WASM plus a GitBrowserAdapter in the browser later._

### Ports, adapters, and pure domain hexagon

`taskalisk-ui` enforces a strict hexagonal boundary: the **inside of the hexagon** is a 100% pure TypeScript domain model (`UiModel`, `PlanObservation`, `DoctorObservation`, `ExplanationObservation`, pure `update` transitions, pure board/DAG projections, and pure view composition) with zero I/O (`fs`, `child_process`, `process.env`, clocks, or TTY) and zero wire types (`_schema`, raw NDJSON lines, `Uint8Array`, or exit codes). All I/O, Parley NDJSON decoding, schema validation, lossless numeric checks, and ANSI/control-character sanitization happen **at the ports and adapters boundary**, so only validated, sanitized pure domain objects cross into the hexagon.

Every dependency follows SOLID principles with explicit constructor or parameter dependency injection (no global singletons or service locators). Implementation proceeds **Red -> Green first**: each gate begins by writing a calibrated failing test against the port or domain boundary using deterministic in-memory test fakes, observing the expected RED failure, and then writing the minimal domain or adapter code to reach GREEN. Table 13 lists every port, its production adapter, and its test fake.

| Port interface | Responsibility | Production adapter | Test fake (Red -> Green) |
| --- | --- | --- | --- |
| `TaskaliskPort` | Run `plan`, `doctor`, and live `explain`; decode Parley NDJSON at boundary into pure domain observations | `CliTaskaliskAdapter` (later optional `WasmTaskaliskAdapter` under `OD-5`) | `FakeTaskaliskPort` (canned/scripted observations, exit `1`/`2`/`3`/`4`, late-generation races, abort handling) |
| `ProcessRunnerPort` | Spawn `taskalisk` with structured arg array, capture stdout/stderr byte streams, handle `AbortSignal` -> `SIGTERM` | `NodeProcessRunnerAdapter` (`node:child_process.spawn`, no shell) | `FakeProcessRunner` (arbitrary byte chunking, split UTF-8, `seq` gaps, stderr `parley.startup.failed`, exit codes) |
| `ArtifactStorePort` | Discover `.parley/receipts/<run>/bundle.json`, `evaluation.json`, and `*.jsonl` metadata within 64 MiB bounds | `FsArtifactStoreAdapter` (`node:fs/promises`) | `InMemoryArtifactStore` (virtual `.parley/receipts/` tree for `Bundles` tab and offline startup tests) |
| `WriteProposalPort` | Request immutable backend proposal and apply bound proposal (gated on A03 contract) | `CliWriteProposalAdapter` | `FakeWriteProposalPort` (simulates stale proposal binding, E8 conflict, exit `2`, and lost-output exit `4`) |
| `ClockPort` | Provide current epoch timestamp for `observedAt` and staleness age | `SystemClockAdapter` (`Date.now`) | `FixedClock` (deterministic timestamps for freshness and provenance tests) |
| Bijou Host (`BijouContext`) | Terminal I/O, layout sizing, theme tokens, and `Surface` rendering | `initDefaultContext()` + `run()` (`@flyingrobots/bijou-node`) | `createTestContext()` (`@flyingrobots/bijou/adapters/test`) |

_Table 13. Complete port, production-adapter, and test-fake inventory for taskalisk-ui. All Parley codecs and terminal-escape sanitization live in adapters so only pure domain objects enter the hexagon._

Keeping all codecs, process execution, and filesystem access behind these narrow ports lets the entire UI state machine, Parley parser, and Bijou surface rendering be developed and verified Red -> Green offline with zero live GitHub or filesystem side effects.

### Data structures and Parley schema mapping

The Parley NDJSON stream emits typed records identified by `_schema`. The UI folds those records into independent, immutable observations (`PlanObservation`, `DoctorObservation`, and `ExplanationObservation`) rather than merging them into a single shared snapshot. Figure 14 models the entities and relationships in those observations, and Listing 8 defines the complete TypeScript types and `TaskaliskPort` contract.

```mermaid
erDiagram
    PLAN_OBSERVATION ||--o{ NODE : contains
    PLAN_OBSERVATION ||--o{ EDGE : contains
    PLAN_OBSERVATION ||--o{ BATCH_MEMBER : selects
    DOCTOR_OBSERVATION ||--o{ DOCTOR_ISSUE : reports
    NODE ||--o{ PULL_REQUEST : links
    NODE ||--o{ RECOVERABLE_BRANCH : has
    NODE {
        string id
        string type
        string status
        string derived_status
        number size_hours
        number rank
        number priority_score
        boolean untrusted
        boolean opaque
    }
    EDGE {
        string from
        string to
        string evidence
    }
    DOCTOR_ISSUE {
        string subject
        number errors
        number warnings
        string[] finding_codes
    }
    BATCH_MEMBER {
        string id
        string lock_args_state
        number priority_score
    }
    PULL_REQUEST {
        number number
        string repository
        boolean isDraft
    }
    RECOVERABLE_BRANCH {
        string name
    }
```

_Figure 14. Entity-relationship model of the UI's normalized Parley observations. Fields match `taskalisk.plan`, `taskalisk.node`, `taskalisk.frontier_node`, `taskalisk.edge`, `taskalisk.batch`, and `taskalisk.doctor.issue`._

```ts
export type DataSourceMode =
  | { readonly kind: 'live'; readonly repo: string }
  | { readonly kind: 'offline-bundle'; readonly bundlePath: string }
  | { readonly kind: 'offline-record'; readonly recordPath: string };

export type LockArgsState =
  | { readonly kind: 'none' }
  | { readonly kind: 'unrepresentable' }
  | { readonly kind: 'historical-unknown' }
  | { readonly kind: 'args'; readonly args: readonly string[] };

export interface ObservationProvenance {
  readonly generation: number;
  readonly source: DataSourceMode;
  readonly projectionVersion: string;
  readonly observedAt: string | null;
  readonly basisId: string | null;
  readonly complete: boolean;
}

export interface TaskNode {
  readonly id: string;
  readonly title: string;
  readonly url: string | null;
  readonly type: string;
  readonly status: string;
  readonly derivedStatus: string;
  readonly wave: number;
  readonly rank: number | null;
  readonly priorityScore: number;
  readonly sizeHours: number | null;
  readonly holds: readonly string[];
  readonly meters: readonly { readonly name: string; readonly slots: number }[];
  readonly openParents: readonly string[];
  readonly completedParents: readonly string[];
  readonly directlyUnlocks: readonly string[];
  readonly linkedOpenPrs: readonly { readonly number: number; readonly repository?: string; readonly isDraft: boolean }[];
  readonly recoverableBranches: readonly string[];
  readonly untrusted: boolean;
  readonly opaque: boolean;
}

export interface DagEdge {
  readonly from: string;
  readonly to: string;
  readonly evidence: string;
}

export interface BatchSelection {
  readonly members: readonly { readonly id: string; readonly lockArgs: LockArgsState }[];
  readonly skipped: readonly { readonly id: string; readonly reason: string }[];
}

export interface DoctorIssueSummary {
  readonly subject: string | null;
  readonly errors: number;
  readonly warnings: number;
  readonly findings: readonly { readonly code: string; readonly severity: string; readonly message: string }[];
}

export interface FrontierExplanation {
  readonly issueId: string;
  readonly summary: string;
  readonly terms: Readonly<Record<string, unknown>>;
}

export interface PlanObservation {
  readonly provenance: ObservationProvenance;
  readonly mode: 'github' | 'dag_spec';
  readonly outcome: 'compiled' | 'cycle' | 'unresolved';
  readonly ok: boolean;
  readonly errorCodes: readonly string[];
  readonly nodesById: ReadonlyMap<string, TaskNode>;
  readonly edges: readonly DagEdge[];
  readonly frontierIds: readonly string[];
  readonly batch: BatchSelection | null;
}

export interface DoctorObservation {
  readonly provenance: ObservationProvenance;
  readonly strict: boolean;
  readonly issues: readonly DoctorIssueSummary[];
}

export interface ExplanationObservation {
  readonly provenance: ObservationProvenance;
  readonly issueId: string;
  readonly explanation: FrontierExplanation;
}

export interface PendingWriteModal {
  readonly kind: 'edge-edit' | 'create-issue';
  readonly targetId: string;
  readonly diffPreview: string;
  readonly approvalBinding: string;
  readonly bodyDigest: string | null;
}

export interface WriteEffectOutcome {
  readonly kind: 'applied' | 'no-op' | 'unknown' | 'refused';
  readonly targetId: string;
  readonly message: string;
}

export interface UiError {
  readonly code: string;
  readonly message: string;
  readonly exitCode: number | null;
}

export interface UiModel {
  readonly generation: number;
  readonly plan: PlanObservation | null;
  readonly doctor: DoctorObservation | null;
  readonly explanationsById: ReadonlyMap<string, ExplanationObservation>;
  readonly selectedIssueId: string | null;
  readonly activeMilestoneId: string | null;
  readonly pendingModal: PendingWriteModal | null;
  readonly lastWriteOutcome: WriteEffectOutcome | null;
  readonly lastError: UiError | null;
}

export interface TaskaliskPort {
  plan(source: DataSourceMode, generation: number, signal: AbortSignal): Promise<PlanObservation>;
  doctor(source: DataSourceMode, strict: boolean, generation: number, signal: AbortSignal): Promise<DoctorObservation>;
  explain(repo: string, issueId: string, generation: number, signal: AbortSignal): Promise<ExplanationObservation>;
}
```

_Listing 8. Core TypeScript state structures and `TaskaliskPort` contract in ui/src/model.ts. Switching source advances `generation`, aborts in-flight `AbortSignal` requests (sending `SIGTERM` to child processes), and clears incompatible proposals._

### Parley stream to UI projection

The following excerpts illustrate separate `plan`, `doctor`, and `budget-plan` invocations. They are shortened for reading and are not parser fixtures. Each excerpt preserves its source command and record semantics. Complete, schema-valid transcripts with producer and input identities are required as decoder fixtures before accepting this mapping. Receipt-only records may create sequence gaps; sequence numbers never reset within one run. Usable result admission requires the supported `parley.end` record, drained streams, process completion, and the command's semantic rules.

```json
// 1) taskalisk plan --offline --from-bundle tests/fixtures/bundles/flyingrobots-taskalisk.bundle.json (run 01M8ZPH5Y7...)
{"_schema":{"id":"parley.run.bootstrap","version":"1.1.1"},"event":"run","paths":{"receipt":".parley/receipts/01M8ZPH5Y7DWRJ3VQ27M0N567X.jsonl"},"run":"01M8ZPH5Y7DWRJ3VQ27M0N567X","seq":0,"t":1796360148936,"tool":"taskalisk","v":"0.1.0"}
{"_schema":{"id":"taskalisk.plan","version":"1.0.0"},"artifact_hash":"316b74b5...","batch":["flyingrobots/taskalisk#1"],"error_codes":[],"event":"plan","frontier":["flyingrobots/taskalisk#1"],"metrics":{"critical_path":["flyingrobots/taskalisk#68"],"critical_path_length":6,"open_node_count":33,"reduced_open_edge_count":25,"transitive_redundant_edges_removed_count":1},"mode":"github","ok":true,"open_frontier_count":11,"outcome":"compiled","run":"01M8ZPH5Y7DWRJ3VQ27M0N567X","seq":3,"source":{"kind":"issue-frontmatter","repository":"flyingrobots/taskalisk","schema":"issue-dag/2"}}
{"_schema":{"id":"taskalisk.frontier_node","version":"1.0.0"},"completed_parents":["flyingrobots/taskalisk#31"],"derived_status":"open-frontier","directly_unlocks":["flyingrobots/taskalisk#32"],"event":"frontier_node","holds":[],"id":"flyingrobots/taskalisk#1","linked_open_prs":[{"isDraft":true,"number":19}],"meters":[],"open_parents":[],"priority_score":2961,"rank":1,"recoverable_branches":[],"run":"01M8ZPH5Y7DWRJ3VQ27M0N567X","score":{"terms":{"critical_path_depth":{"points":60}}},"seq":4,"size_hours":5,"status":"wip","title":"(title not recorded in the bundle)","type":"bug","untrusted":false,"url":null,"wave":0,"workstream":"bug"}
{"_schema":{"id":"taskalisk.batch","version":"1.0.0"},"event":"batch","members":[{"id":"flyingrobots/taskalisk#1","holds":[],"meters":[],"priority_score":2961}],"run":"01M8ZPH5Y7DWRJ3VQ27M0N567X","semaphores_with_unknown_capacity_treated_as_1":[],"seq":15,"skipped":[]}
{"_schema":{"id":"taskalisk.node","version":"1.0.0"},"derived_status":"blocked","directly_unlocks":["flyingrobots/taskalisk#10"],"event":"node","id":"flyingrobots/taskalisk#9","open_parents":["flyingrobots/taskalisk#3"],"priority_score":331,"run":"01M8ZPH5Y7DWRJ3VQ27M0N567X","seq":31,"size_hours":6,"status":"open","wave":3,"workstream":"feature"}
{"_schema":{"id":"taskalisk.edge","version":"1.0.0"},"event":"edge","evidence":"declared","from":"flyingrobots/taskalisk#3","run":"01M8ZPH5Y7DWRJ3VQ27M0N567X","seq":44,"to":"flyingrobots/taskalisk#9"}
{"_schema":{"id":"parley.end","version":"1.0.0"},"event":"end","receipt":".parley/receipts/01M8ZPH5Y7DWRJ3VQ27M0N567X.jsonl","redacted":false,"run":"01M8ZPH5Y7DWRJ3VQ27M0N567X","seq":80,"status":0}

// 2) taskalisk doctor --bundle tests/fixtures/bundles/flyingrobots-taskalisk.bundle.json (run 01M8ZDOC01...)
{"_schema":{"id":"parley.run.bootstrap","version":"1.1.1"},"event":"run","paths":{"receipt":".parley/receipts/01M8ZDOC01.jsonl"},"run":"01M8ZDOC01","seq":0,"t":1796360150000,"tool":"taskalisk","v":"0.1.0"}
{"_schema":{"id":"taskalisk.doctor","version":"1.0.0"},"errors":0,"event":"doctor","home":"flyingrobots/taskalisk","ok":true,"outcome":"planned","run":"01M8ZDOC01","seq":3,"strict":false,"warnings":1}
{"_schema":{"id":"taskalisk.doctor.issue","version":"1.0.0"},"errors":0,"event":"doctor.issue","findings":[{"code":"taskalisk.estimate-missing","message":"missing .size_hours","severity":"warning"}],"run":"01M8ZDOC01","seq":4,"subject":"flyingrobots/taskalisk#189","warnings":1}
{"_schema":{"id":"parley.end","version":"1.0.0"},"event":"end","receipt":".parley/receipts/01M8ZDOC01.jsonl","redacted":false,"run":"01M8ZDOC01","seq":17,"status":0}

// 3) taskalisk budget-plan --from-bundle ... --catalog tests/fixtures/budgets/catalog.json (run 01M8ZBUD01...)
{"_schema":{"id":"parley.run.bootstrap","version":"1.1.1"},"event":"run","paths":{"receipt":".parley/receipts/01M8ZBUD01.jsonl"},"run":"01M8ZBUD01","seq":0,"t":1796360151000,"tool":"taskalisk","v":"0.1.0"}
{"_schema":{"id":"taskalisk.budget_plan","version":"1.0.0"},"batch":{"fits":true,"members":[],"violations":[]},"bundle_sha256":"...","catalog":{},"catalog_sha256":"...","estimates":{},"event":"budget_plan","ignored_untrusted":[],"recommended":{},"requested_order":null}
{"_schema":{"id":"parley.end","version":"1.0.0"},"event":"end","receipt":".parley/receipts/01M8ZBUD01.jsonl","redacted":false,"run":"01M8ZBUD01","seq":5,"status":0}
```

_Listing 9. Separate non-executable reading excerpts for `plan`, `doctor`, and `budget-plan`. Each run maintains its own monotonic `seq` counter and numeric `parley.end.status`._

Table 14 summarizes the authoritative command-to-screen contract; per-component field bindings live in Tables 2–8 so the wire specification has a single source of truth.

| Command | Authoritative `_schema` family | Target UI observations & screens |
| --- | --- | --- |
| `taskalisk plan` | `parley.run.bootstrap`, `taskalisk.plan`, `taskalisk.frontier_node`, `taskalisk.batch`, `taskalisk.node`, `taskalisk.edge`, `parley.end` | `PlanObservation` -> Splash (Table 2), `Frontier` (Table 3), `DAG` (Table 5); `open_frontier_count` is top-level on `taskalisk.plan` |
| `taskalisk plan --explain OWNER/REPO#N` | `taskalisk.explanation` | `ExplanationObservation` -> `o` Inspector Drawer on live runs |
| `taskalisk doctor` | `taskalisk.doctor`, `taskalisk.doctor.issue` (nested `findings[]`) | `DoctorObservation` -> `Doctor` (Table 6); exit `1` on error or `--strict` warning still publishes findings |
| `taskalisk compare-plans` / `budget-plan` | `taskalisk.plan_comparison`, `taskalisk.budget_plan` | `Bundles` (Table 7) |
| `taskalisk create` / `edit` + A03 proposal | Backend proposal contract (A03), `taskalisk.create` (`approval`), `taskalisk.edge_edit` (`2.0.0`), `parley.error` | Write modal (Table 8); UI derives `applied`/`no-op`/`unknown` from `changed` + `parley.error` + exit status |
| Future A02 Board / A04 Claims | A02 view capability; `taskalisk.claim-evidence/1` (external PR 222, not yet in this checkout) | `Board` (Table 4) and future execution/claim badges |

_Table 14. Authoritative command-to-observation map. Screen component tables (Tables 2–8) reference these exact command families without duplicating conflicting schemas._

Note that `taskalisk.explanation` carries `status`, `on_frontier`, `in_batch`, `blocker_edges`, `frontier_blockers`, `hold_conflicts`, `semaphore_conflicts`, and `dispatch_hold` for one issue (`score` lives on `taskalisk.frontier_node`), `taskalisk.plan_comparison` (`1.2.0`) carries profile diffs (`newly_ready`, `newly_blocked`, `rank_changes`, `resource_conflict_changes`, `finding_consequence_changes`, `closed_prerequisite_changes`, `hold_conflict_changes`), `taskalisk.create` (`1.0.0`) carries `approval` for `--approve DIGEST`, `taskalisk.edge_edit` (`2.0.0`) carries `type` (`add_blocked_by` or `remove_blocked_by`), `parent`, `child`, `changed`, and `recorded_in`, and `parley.error` carries structured error/effect diagnostics. Because every screen reads exclusively from these normalized Parley observations, live runs and offline bundle replays share the exact same projection code.

### Storage details and caches

`taskalisk-ui` maintains **no separate database** of its own; Taskalisk's `.parley/` directory is the sole durable store on disk, paired with retained in-memory observations in the UI process. Premature general analysis caches and render-memo caches are omitted from the first implementation until measurements justify them with complete input-identity keys and bounded eviction. Table 15 specifies every storage and retention layer.

| Layer | Location / lifetime | Contents | Retention / publication rule |
| --- | --- | --- | --- |
| Observation bundles | `.parley/receipts/<run>/bundle.json` (disk, Taskalisk-owned) | Captured GitHub issues, PRs, and edit history (titles, URLs, labels, and branches omitted) | Subject to producer receipt retention; 64 MiB input ceiling |
| Evaluation records | `.parley/receipts/<run>/evaluation.json` (disk, Taskalisk-owned) | Recorded compiler evaluation outputs for `--from-record` replay | Subject to producer receipt retention; distinct from observation bundles |
| Parley receipts | `.parley/receipts/<run>.jsonl` (disk, Taskalisk-owned) | Complete NDJSON transcripts of `plan`, `doctor`, and `edit` runs | Append-only by `taskalisk` CLI; rolling retention |
| Active observations | `UiModel.plan`, `UiModel.doctor`, `UiModel.explanationsById` (in-memory) | Last completed observations per command | Only `plan.ok: true` becomes a usable planning basis; `doctor` publishes at exit `1`; historical state stays visibly historical |

_Table 15. Storage and observation retention for taskalisk-ui. Durable artifacts live under `.parley/receipts/` and follow producer retention._

Replay depends on validated artifact identity, compatible contracts, and complete retained evidence. Directory location alone is not a replay guarantee.

### Security boundaries and requirement traceability

Because Taskalisk operates on public repositories where anyone can open an issue or fork PR, `taskalisk-ui` must treat every issue title, body, and PR comment as untrusted data, never as terminal control sequences or executable instructions. Figure 15 maps the key UI requirements to their verification controls.

```mermaid
requirementDiagram

    requirement strip_ansi {
        id: 1
        text: "Strip or escape ANSI control sequences in all GitHub text before rendering"
        risk: high
        verifymethod: test
    }

    requirement untrusted_badge {
        id: 2
        text: "Surface untrusted author findings and exclude them from dispatch"
        risk: high
        verifymethod: test
    }

    requirement confirm_writes {
        id: 3
        text: "Gate all mutating CLI calls behind an explicit confirmation modal"
        risk: medium
        verifymethod: inspection
    }

    element surface_sanitizer {
        type: "TypeScript module"
        docRef: "ui/src/sanitize.ts"
    }

    element doctor_view {
        type: "Bijou view"
        docRef: "ui/src/views/doctor.ts"
    }

    element write_modal {
        type: "Bijou overlay"
        docRef: "ui/src/modals/confirm.ts"
    }

    surface_sanitizer - satisfies -> strip_ansi
    doctor_view - satisfies -> untrusted_badge
    write_modal - satisfies -> confirm_writes
```

_Figure 15. Security and safety requirements for taskalisk-ui mapped to UI components and verification methods._

Keeping these boundaries in dedicated TypeScript modules allows offline Vitest testing against hostile inputs.

## Online, offline-first, and GitHub boundaries

`taskalisk-ui` is **offline-capable and snapshot-first**, rather than requiring a continuous live connection to GitHub. On startup, it prefers the operator's requested source (`--bundle`, `--record`, or `--repo`), caches the last valid `PlanObservation` and `DoctorObservation` in memory, and offers explicit selection of retained `.parley/receipts/<run>/bundle.json` or `evaluation.json` artifacts when `gh` is unauthenticated or rate-limited (never silently substituting a bundle on failure).

### Online vs. offline-first behavior

Table 16 summarizes how each UI capability behaves when online with `gh` versus offline with a `.parley/receipts/<run>/` artifact.

| Capability | Online (`gh` authenticated) | Offline / degraded (`--from-bundle` or `gh` unavailable) |
| --- | --- | --- |
| `Frontier`, `DAG`, `Doctor` | Live `taskalisk plan` / `doctor`; `doctor` exit `1` publishes findings cleanly | Deterministic replay from `bundle.json` / `evaluation.json` (`doctor --bundle FILE` separate); zero live observation attempts even with cached credentials present; header shows `[OFFLINE]` |
| `plan --explain` (in `o` drawer) | Live `taskalisk plan --repo . --explain OWNER/REPO#N` (`exit 1` on unknown issue) | Explicitly unavailable (offline `--explain` is forbidden by the CLI contract) |
| `Bundles`, `compare-plans`, `budget-plan` | Works identically (reads local `.parley/receipts/` + `budget` catalog) | Works identically with zero network calls |
| Transient network failure mid-session | Preserves earlier observations as historical/stale and reports the failure | Operator may explicitly select a retained bundle or evaluation record (advances generation, cancels pending proposals; Doctor requires `doctor --bundle FILE`) |
| Edge edits & issue creation | Previewed via backend proposal contract (A03) or `taskalisk create` (`--title`, `--body-file`), gated by Confirm Modal | Disabled with clear `[OFFLINE: writes unavailable]` badge in modal/footer |

_Table 16. Online vs. offline-first capability matrix. Supported offline analyses use retained evidence; unrecorded fields and live-only capabilities remain explicitly unavailable._

Offline mode thus guarantees zero unintended GitHub or remote-git calls while surfacing unrecorded fields honestly.

### GitHub read-only vs. write interactions

`taskalisk-ui` never calls `gh` or the GitHub REST/GraphQL API directly in Phase 1; every GitHub interaction is mediated by `taskalisk` and classified strictly as read-only or explicitly gated write. Table 17 lists every interaction.

| Operation | Access mode | Underlying `taskalisk` / `gh` action | Gate required |
| --- | --- | --- | --- |
| Load DAG, frontier, PRs, branches | Read-only | `taskalisk plan --repo .` | None (automatic on launch / `r`) |
| Run diagnostics and trust checks | Read-only | `taskalisk doctor --repo .` | None (automatic on `Doctor` tab / `r`) |
| Preview `.blocked_by` edge change | Read-only | Backend immutable proposal operation (`edge_edit` proposal) | None (opens Confirm Modal) |
| Mutate `.blocked_by` on GitHub issue | **Write** | Apply bound `edge_edit` proposal (E8 optimistic write); valid `edge_edit.changed: true` remains applied even on exit `2` or `4`, while missing conclusive evidence leaves the effect unknown | Explicit Confirm Modal (Cancel default) showing target, diff, and proposal approval binding |
| Create new task issue on GitHub | **Write** | `taskalisk create ... --approve DIGEST` | Explicit Confirm Modal (`y`) showing body + digest |
| Merge PRs or force-push branches | **Forbidden** | *(not exposed in taskalisk-ui)* | Always requires human/CLI merge gate outside UI |

_Table 17. GitHub read-only vs. write boundary in taskalisk-ui. Only `edit` and `create --approve` can write to GitHub, and both require explicit modal confirmation._

Any write operation outside those two explicitly gated flows remains prohibited in the UI.

## Verification and rollout

We will roll out `taskalisk-ui` across six observable acceptance gates (`A00`–`A05`) rather than a dated calendar, prioritized by operator value versus implementation effort (Figure 16) and sequenced on `feat/taskalisk-ui` (Figure 17) across the capability gates in Figure 18. Every gate pairs Vitest surface tests using `createTestContext()` with recorded Parley fixtures and at least one real CLI consumer path.

```mermaid
quadrantChart
    title UI capability prioritization
    x-axis Low Effort --> High Effort
    y-axis Low Value --> High Value
    quadrant-1 Plan carefully
    quadrant-2 Build first
    quadrant-3 Defer
    quadrant-4 Quick wins
    Frontier list and inspector: [0.25, 0.90]
    Doctor findings view: [0.20, 0.85]
    Offline bundle loader: [0.30, 0.70]
    Kanban Board tab: [0.45, 0.75]
    Propose-then-apply edge modal: [0.65, 0.80]
    Interactive ASCII DAG canvas: [0.85, 0.78]
    Budget plan comparison: [0.50, 0.55]
    Live watch polling: [0.60, 0.45]
```

_Figure 16. Prioritization quadrant for taskalisk-ui features. Frontier, Doctor, and offline bundle replay deliver high value with low risk and form Phase 1._

```mermaid
gitGraph
    commit id: "1053d24 origin/main"
    branch feat/taskalisk-ui
    checkout feat/taskalisk-ui
    commit id: "505b5a9 scaffold bijou ui"
    commit id: "64a6edb make tui"
    commit id: "rfc-0008 taskalisk-ui"
    checkout main
    branch task/191-claim-authority
    commit id: "implement claim authority"
```

_Figure 17. Branch isolation for taskalisk-ui. UI work evolves in the taskalisk-ui worktree without blocking concurrent Rust compiler tasks._

```mermaid
flowchart LR
    A00["A00: Contract baseline & decoder"] --> A01["A01: Read-only workbench (Frontier, Doctor, Replay)"]
    A01 --> A02["A02: Rich inspection (8-col Board, DAG, Budgets)"]
    A02 --> A03["A03: Approved mutations (proposal/apply + E8)"]
    A03 --> A04["A04: Execution supervision (ADR 0015 claims)"]
    A02 -.->|"on OD-5 trigger"| A05["A05: Optional WASM core / browser viewer"]
```

_Figure 18. Gate-based delivery sequence for taskalisk-ui. Each gate advances only after its observable acceptance witnesses pass._

Verification criteria are scoped by the capability introduced at each gate:

1. **A00 / A01 (Protocol, Frontier, Doctor, Replay):** Arbitrary byte chunking, malformed UTF-8, separate stream/line/bundle/stderr/retained-buffer limits, lossless integer decoding, exact `_schema.id` + version pinning, atomic `plan.ok: true` promotion, `doctor` exit `1` publication, fenced generations, ANSI/OSC/DCS/bidi sanitization, 80x24 keyboard navigation, and zero live `gh`/`git` observation attempts in offline mode even with cached credentials present.
2. **A02 (Board, DAG, Comparison, Budgets):** Complete 8-column board evidence, honest DAG alias/declared-edge coverage, same-bundle `compare-plans`, and `budget-plan` prefix/omitted-estimate fidelity.
3. **A03 (Approved mutations):** Backend proposal binding, Cancel-default confirmation, E8 optimistic-write truth, `edge_edit.changed: true` survival on exit `2`/`4`, unknown-effect reconciliation, and separate live `plan` reconciliation.
4. **A04 / A05 (Claims & Optional WASM):** ADR 0015 claim/recovery barriers and OD-5 parity gates.
5. **Calibrated TypeScript checks:** `npm run typecheck` (`strict: true`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`), `npm run build`, and `npm test` pass cleanly in `ui/`.

Each gate advances only after its applicable acceptance witnesses pass without weakening assertions.

## Open decisions

Five original open decisions are resolved below, establishing the `taskalisk-ui` CLI entrypoint (`taskalisk-ui [--taskalisk-bin PATH] [--repo OWNER/REPO | --bundle FILE | --record FILE]`, exiting `0` on clean quit and non-zero on startup/fatal configuration error); optional follow-on experiments remain outside the initial release gates.

| ID | Question | Options | Resolution |
| --- | --- | --- | --- |
| `OD-1` | Binary discovery | `PATH` only vs implicit `target/release` fallback | Explicit `--taskalisk-bin` override first, otherwise installed `PATH`; no implicit checkout fallback |
| `OD-2` | Wide DAG presentation | Panning 2D surface vs focused dependency tree | Focused, collapsible dependency tree (`hierarchyBlock`) with shared-node aliases and honest omission markers |
| `OD-3` | Startup and file loading | CLI flags vs in-app picker | Support mutually exclusive `--repo`, `--bundle`, and `--record` selectors plus an in-app source selector |
| `OD-4` | CI integration | `ui/**`-only vs full contract CI | Add CI from the first UI implementation PR covering UI, producer serializers, schemas, and shared fixtures |
| `OD-5` | WASM and browser path | Automatic Phase 2 vs triggered prototype | Keep `TaskaliskPort` now; prototype offline pure-core WASM only on a measured bottleneck or accepted browser requirement |

_Table 18. Resolved original decisions. Optional follow-on experiments (explanation comparison, evidence lens, frontier history, plan branching, recovery dossier, resource pressure, merge-budget story, evidence capsule, and quiet supervision) remain outside the initial release gates._

These resolved decisions govern A00–A05 implementation unless superseded by a future ADR.

## Appendices

### Glossary

Terms below match `GLOSSARY.md` and `docs/frontmatter-model.md`.

| Term | Meaning |
| --- | --- |
| **Frontier** | Open tasks with no incomplete prerequisites in `.blocked_by`. |
| **Container** | An issue with `.kind: container` and `.children` that groups tasks or milestones without imposing execution order. |
| **Parley** | Versioned JSON Lines output protocol (`_schema` per line) emitted by `taskalisk` on stdout and stderr. |
| **Propose, then apply** | Taskalisk rule requiring every issue body or edge mutation to be previewed and explicitly approved before writing. |
| **Bundle** | A captured observation archive (`plan --capture-bundle`) used for deterministic offline replay via `--offline --from-bundle`. |
| **Lock args** | `git locks with` arguments emitted on batch members (`members[].lock_args`) to prevent resource contention. |

_Table 19. Glossary of Taskalisk and UI terms._

Additional domain terms for milestones and completion evidence are defined in `GLOSSARY.md`.

### Prior art

`taskalisk-ui` draws on four existing patterns in the FlyingRobots ecosystem and terminal tooling:

- **DOGFOOD (`flyingrobots/bijou`):** Demonstrates Bijou's `createFramedApp()` and `createTuiAppSkeleton()` patterns, inspector drawer, command palette, and deterministic `createTestContext()` surface testing.
- **Generated container views (`docs/views.md`):** Defines the adopted eight-column milestone board (`Done`, `Not planned`, `In review`, `Active`, `Parked`, `Blocked`, `Ready`, `Waiting`) and dependency graph presentation that `taskalisk-ui` makes interactive when the A02 view capability is present.
- **Claim evidence (`taskalisk.claim-evidence/1`, external PR 222):** Supplies the core claim-evidence contract for future A04 execution supervision (not yet present in this checkout) while keeping historical replay separate from live leases.
- **Lazygit / k9s:** Established keyboard-first terminal workbenches that shell out to an authoritative CLI (`git`, `kubectl`) and gate destructive writes behind explicit confirmation modals.

Together, these precedents ground `taskalisk-ui` in established terminal patterns and Taskalisk's existing contracts.

### References

The references below pin the Taskalisk contracts and Bijou shell patterns cited throughout this RFC.

1. FlyingRobots, "Taskalisk Output Contract (Parley)," `docs/topics/output/README.md`, 2026. [^1]
2. FlyingRobots, "Taskalisk Frontmatter Model (`issue-dag/2`)," `docs/frontmatter-model.md`, 2026. [^2]
3. FlyingRobots, "Taskalisk Threat Model," `docs/threat-model.md`, 2026. [^3]
4. FlyingRobots, "Views: the generated comment on a container," `docs/views.md`, 2026. [^4]
5. FlyingRobots, "Bijou TUI App Skeleton (`@flyingrobots/bijou-tui-app`)," `https://github.com/flyingrobots/bijou`, 2026. [^5]

[^1]: Supports the Parley NDJSON adapter, schema versioning, and `lock_args` contract in Technical design.
[^2]: Supports node/container fields (`.blocked_by`, `.children`, `.holds`, `.meters`, `.size_hours`, `.status`).
[^3]: Supports the ANSI sanitization and untrusted-issue exclusion requirements in Security boundaries and requirement traceability.
[^4]: Supports the Kanban column model and milestone hierarchy in Screen 3: Board tab.
[^5]: Supports the Bijou framed shell, drawer, and `createTestContext()` testing strategy.

All five references remain normative inputs to the A00–A05 implementation gates.
