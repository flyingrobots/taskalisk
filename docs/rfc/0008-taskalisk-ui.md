---
title: Taskalisk UI
subtitle: A Bijou terminal workbench for inspecting the issue DAG, triaging findings, and supervising dispatch
summary: Proposes the information architecture, operator workflows, Parley integration, and security boundaries for taskalisk-ui.
type: proposal
status: draft
visibility: public
created: 2026-12-03T15:25:00-08:00
related:
  - flyingrobots/taskalisk#11
  - flyingrobots/taskalisk#14
  - flyingrobots/taskalisk#33
  - flyingrobots/taskalisk#42
  - docs/rfc/0001-native-milestones.md
  - docs/rfc/0005-cumulative-merge-budgets.md
  - docs/rfc/0007-taskalisk-claiming.md
  - docs/topics/output/README.md
  - docs/threat-model.md
---

# RFC 0008 · Taskalisk UI

## Table of contents

This document outlines the design, data flow, and rollout plan for `taskalisk-ui`, a terminal user interface built with Bijou. Use the links below to jump to any section.

- [Overview mind map](#overview-mind-map)
- [Executive summary](#executive-summary)
- [Summary](#summary)
- [Design proposal](#design-proposal)
- [Technical design](#technical-design)
- [Verification and rollout](#verification-and-rollout)
- [Open decisions](#open-decisions)
- [Appendices](#appendices)

Jump to [Design proposal](#design-proposal) for the screens and workflows, or to [Technical design](#technical-design) for the Parley integration and security boundary.

## Overview mind map

`taskalisk-ui` organizes Taskalisk's CLI outputs into five operator surfaces that share one read-only Parley projection and one explicit write gate. Figure 1 maps the full scope of the workbench.

```mermaid
mindmap
  root((taskalisk-ui))
    Frontier and Dispatch
      Ranked ready tasks
      Lock-aware batches
      In-flight PR links
      Recoverable branches
    DAG and Milestones
      Transitive reduction view
      Milestone rollups
      Cross-repo blockers
      Critical path focus
    Doctor and Trust
      Grouped issue findings
      Untrusted author gate
      Transferred refs
      Strict mode toggle
    Execution and Claims
      Active task leases
      Git Locks contention
      Baker Street status
      Merge gate predicates
    Offline and Budgets
      Bundle replay
      Profile comparison
      Cumulative merge budget
      Receipt inspector
```

_Figure 1. Information architecture of taskalisk-ui. Each branch corresponds to a dedicated tab or drawer fed by the Taskalisk binary._

Every surface in Figure 1 is a projection of existing `taskalisk` commands rather than a separate planning engine.

## Executive summary

Taskalisk already computes a transitively reduced dependency graph, ranked frontier, lock-aware dispatch batches, `doctor` diagnostics, and budget plans as versioned Parley JSON Lines, yet operators currently inspect those outputs by reading raw JSON or long `--human` prose in a scrollback buffer. Building `taskalisk-ui` as a Bijou terminal workbench over the `taskalisk` binary gives maintainers and dispatchers an interactive, keyboard-driven view of what is ready, what is blocked, what is broken, and what is in flight—without duplicating compiler logic or bypassing the `Propose, then apply` security boundary.

| Option | Pros | Cons | Remarks |
| --- | --- | --- | --- |
| Bijou TUI consuming `taskalisk` Parley NDJSON via `TaskaliskPort` | Zero duplicated DAG logic; enforces existing trust, `gh` auth, and receipt boundaries; works locally and over SSH; keeps a clean seam for WASM later | Subprocess spawn latency on refresh and what-if simulations | Recommended for Phase 1; aligns with `docs/topics/output/README.md` and `ui/` |
| Rust `issue-dag-core` compiled to WASM + TypeScript/Bijou (`bijou-node` / `bijou-web`) | In-memory library calls for instant what-if planning and bundle replay; runs in browsers via a `GitBrowserAdapter` (GitHub REST/GraphQL `fetch`) | Requires `wasm-bindgen` build plumbing and re-implementing `gh`/`git` adapters in TS/browser | Recommended Phase 2+ target behind the same `TaskaliskPort` seam |
| Extend `taskalisk --human` prose only | No new package or runtime dependencies | Cannot support live filtering, split-pane inspection, interactive diffing, or keyboard navigation | Insufficient for multi-agent dispatch and triage |

_Table 1. Architectural options for presenting Taskalisk state. Consuming Parley NDJSON from Bijou keeps the Rust compiler as the single source of truth._

We recommend building `taskalisk-ui` in `ui/` using `@flyingrobots/bijou-tui-app` as a thin, schema-validated presentation and confirmation layer over the `taskalisk` CLI.

## Summary

Maintainers and agent coordinators need a fast, structured way to answer four recurring questions: what can we work on next, why is a task blocked or untrusted, which tasks can run concurrently without colliding on `git-locks`, and which open pull requests are ready to merge. Today, answering these questions requires running `taskalisk plan`, `taskalisk doctor`, `taskalisk budget-plan`, and `gh pr status` separately and mentally correlating issue numbers across terminal output.

`taskalisk-ui` solves this by turning Taskalisk's Parley JSON Lines stream into a multi-tab terminal workbench with a persistent status bar, a supplemental inspector drawer, and explicit confirmation modals for any state-changing action. Read-only inspection works both live against GitHub and offline against captured `.parley` bundles.

## Design proposal

The UI follows Bijou's framed-shell conventions: top tabs represent peer destinations, the supplemental drawer holds contextual details and receipts without stealing the main canvas, modals gate every mutating action, and the two-line footer reports live compiler status and keyboard shortcuts.

### Operator workflows and user journey

An operator's typical session moves from loading the latest plan, triaging any `doctor` findings, inspecting a ready frontier task or proposed batch, and optionally approving a prerequisite edge edit or launching execution. Figure 2 traces this end-to-end journey.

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

_Figure 2. End-to-end operator journey in taskalisk-ui. Discovery and inspection happen without side effects, while mutations pause at an explicit confirmation modal._

Keeping inspection instant and mutations explicitly gated lets operators explore large backlogs safely before touching GitHub issues or lock stores.

### Workspace layout and primary tabs

The framed shell organizes Taskalisk's capabilities into five peer tabs, each optimized for a distinct operator job, with `[` and `]` switching tabs and `o` toggling the contextual inspector drawer. Table 2 defines each tab and its primary panels.

| Tab | Primary layout | Left or top pane | Right or detail pane | Key actions |
| --- | --- | --- | --- | --- |
| `Frontier` | 1/3 + 2/3 split | Ranked dispatchable tasks and batch badges | Selected issue summary, `.size_hours`, `.holds`, `.meters`, linked PRs, and `lock_args` | `r` refresh, `b` batch preview, `e` propose edge |
| `Board` | Columnar Kanban | Columns: Blocked, Frontier, In Flight, Merge Gate, Settled | Card metadata and milestone filter | `m` filter milestone, `enter` inspect |
| `DAG` | Split with graph | Transitive reduction graph / TreeView of blockers | Upstream prerequisites, downstream dependents, and external repo edges | `f` focus node, `x` toggle transitive edges |
| `Doctor` | Master-detail list | Findings grouped by severity and issue (`issue.untrusted`, cycle, transferred ref) | Evidence, remediation hint, and trust scope explanation | `s` toggle `--strict`, `o` open drawer |
| `Bundles` | Split comparison | Saved `.parley` bundles and evaluation records | `compare-plans` profile diff and `budget-plan` merge-order table | `c` compare profiles, `l` load offline bundle |

_Table 2. Primary tabs in taskalisk-ui. Each tab maps directly to existing Taskalisk commands and schemas._

The `Board` tab adapts Taskalisk's milestone view model directly into an interactive terminal board, as shown in Figure 3.

```mermaid
kanban
  Blocked
    task42[taskalisk#42 doctor checks]
    task14[taskalisk#14 merge gate predicates]
  Frontier
    task191[taskalisk#191 claim authority]
    task192[taskalisk#192 reserve task leases]
  InFlight[In Flight]
    task201[taskalisk#201 pilot task claims]
  MergeGate[Merge Gate]
    task10[taskalisk#10 task lifecycle PR]
  Settled
    task175[taskalisk#175 batch lock args]
```

_Figure 3. Kanban board projection of Taskalisk state. Column membership is derived strictly from compiled DAG readiness, PR state, and merge-gate predicates._

Figure 3 shows how frontier readiness and execution state stay visually distinct, preventing an operator from mistaking an in-flight draft PR for an unclaimed frontier task.

### Task lifecycle and state visibility

Every task node rendered in `Frontier`, `Board`, or `DAG` occupies one deterministic state derived from the latest compiler run and PR observations. Figure 4 models the observable task states and transitions displayed by the UI.

```mermaid
stateDiagram-v2
    [*] --> Untrusted: non-allowlisted author
    [*] --> Blocked: incomplete .blocked_by
    [*] --> Frontier: all prerequisites closed
    Blocked --> Frontier: blockers closed
    Frontier --> Leased: claim acquired
    Leased --> InFlight: draft PR opened
    InFlight --> MergeGate: Baker Street READY + CI green
    MergeGate --> Settled: PR merged and issue closed
    InFlight --> Stalled: lease expired or worker stopped
    Stalled --> Leased: resumed on approved branch
    Frontier --> Parked: .status parked
    Parked --> Frontier: .status active
```

_Figure 4. Task lifecycle state machine surfaced in taskalisk-ui. Untrusted and parked nodes are kept visible in Doctor and Board views without entering dispatch batches._

Surfacing `Untrusted`, `Parked`, and `Stalled` alongside `Frontier` ensures operators immediately see why an expected issue is missing from the dispatch queue.

### Propose, then apply for mutations

Taskalisk's core doctrine forbids silent writes to GitHub issues or shared lock stores. Any mutating action initiated from `taskalisk-ui`—such as adding or removing a `.blocked_by` edge (`taskalisk edit`), creating a task (`taskalisk create --approve DIGEST`), or launching a batch—must pass through a preview-and-confirm modal. Figure 5 shows the exact interaction sequence.

```mermaid
sequenceDiagram
    actor Op as Operator
    participant UI as taskalisk-ui (Bijou)
    participant Modal as Confirm Modal
    participant CLI as taskalisk CLI
    participant GH as GitHub / Git Locks

    Op->>UI: Press e to add blocker edge
    UI->>CLI: taskalisk edit --dry-run (or preview)
    CLI-->>UI: Parley preview + body digest
    UI->>Modal: Show exact frontmatter diff and digest
    Op->>Modal: Confirm with y (or cancel with n / esc)
    Modal->>CLI: taskalisk edit --add-edge ...
    CLI->>GH: Apply approved write
    GH-->>CLI: Updated issue state
    CLI-->>UI: Parley result + new plan
    UI-->>Op: Update DAG and status footer
```

_Figure 5. Propose-then-apply sequence for mutating operations. No write leaves the UI without an explicit operator confirmation against the exact previewed digest._

This modal gate guarantees that keyboard navigation mistakes cannot mutate remote GitHub state.

### Trust and security boundaries

Because Taskalisk operates on public repositories where anyone can open an issue or fork PR, `taskalisk-ui` must treat every issue title, body, and PR comment as untrusted data, never as terminal control sequences or executable instructions. Figure 6 maps the key UI requirements to their verification controls.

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

_Figure 6. Security and safety requirements for taskalisk-ui mapped to UI components and verification methods._

Treating sanitization and write confirmation as first-class UI modules keeps security invariants testable offline in Vitest.

## Technical design

`taskalisk-ui` runs as a TypeScript Node.js application in `ui/` that spawns `taskalisk` as a child process, parses Parley NDJSON lines into an immutable view model, and renders Bijou `Surface` trees. It never imports or re-implements DAG reduction, trust evaluation, or lock-argument encoding.

### System architecture and data flow

The UI separates process management (the CLI adapter), Parley schema decoding, pure state projection, and Bijou rendering into distinct layers. Figure 7 shows the system components and external boundaries.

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
    Core -->|"stdout NDJSON"| Parser
    Parser -->|"typed Model"| Bijou
    Core <-->|"read / approved write"| GH
    Core <-->|"capture / replay"| Bundles
    Core -.->|"emit lock_args"| Locks
```

_Figure 7. System architecture of taskalisk-ui. All GitHub and bundle I/O flows through the Taskalisk binary's declared Parley output contract._

Because all data enters through `Parser`, the UI can switch seamlessly between live `--repo .` runs and offline `--offline --from-bundle` replays using the exact same model and views.

### Hexagonal port and WASM browser path

Because Taskalisk already isolates pure DAG compilation (`issue-dag-core`) and bundle replay (`issue-dag-bundle`) from `gh` and `git` I/O (`issue-dag-gh`, `issue-dag-git`), `taskalisk-ui` can sit behind a `TaskaliskPort` interface in TypeScript. Phase 1 implements `TaskaliskPort` with the `taskalisk` CLI subprocess adapter, while a future WASM build of `issue-dag-core` can power both instant in-memory what-if edits in Node and a browser-hosted `@flyingrobots/bijou-web` build using a `GitBrowserAdapter` backed by GitHub REST or GraphQL `fetch` calls. Figure 8 shows how both adapters share the same Bijou views and `TaskaliskSnapshot` model.

```mermaid
flowchart LR
    UI["Bijou Views & State (ui/)"] --> Port["TaskaliskPort"]
    Port -->|"Phase 1: Terminal"| Sub["CliSubprocessAdapter (taskalisk + gh + git)"]
    Port -->|"Phase 2+: Terminal / Web"| Wasm["WasmCoreAdapter (issue-dag-core WASM)"]
    Wasm -->|"Browser (bijou-web)"| GitBrowser["GitBrowserAdapter (GitHub REST / GraphQL)"]
    Wasm -->|"Offline"| Bundle["BundleBytesAdapter (.parley bundle)"]
```

_Figure 8. Hexagonal adapter seam for taskalisk-ui. Putting TaskaliskPort between Bijou views and the Rust engine lets the same UI run over the CLI today and over WASM plus a GitBrowserAdapter in the browser later._

Isolating `TaskaliskPort` from day one avoids rewriting any Bijou components if `issue-dag-core` is later compiled to `wasm32-unknown-unknown`.

### Projection data model

The Parley NDJSON stream emits typed records identified by `_schema`. The UI folds those records into a normalized, immutable `TaskaliskSnapshot` for fast cross-tab lookup. Figure 9 models the entities and relationships in `TaskaliskSnapshot`.

```mermaid
erDiagram
    PLAN_SNAPSHOT ||--o{ NODE : contains
    PLAN_SNAPSHOT ||--o{ EDGE : contains
    PLAN_SNAPSHOT ||--o{ FINDING : reports
    PLAN_SNAPSHOT ||--o{ BATCH_MEMBER : proposes
    NODE ||--o{ PULL_REQUEST : links
    NODE ||--o{ RECOVERABLE_BRANCH : has
    NODE {
        string id
        string kind
        string type
        string state
        number size_hours
        boolean in_frontier
        boolean dispatchable
        string status
    }
    EDGE {
        string from_id
        string to_id
        boolean transitive
    }
    FINDING {
        string code
        string severity
        string issue_id
        string repository
        string message
    }
    BATCH_MEMBER {
        string issue_id
        string[] lock_args
        number rank
    }
    PULL_REQUEST {
        number number
        string repository
        boolean is_draft
        string author
    }
    RECOVERABLE_BRANCH {
        string branch_name
        string head_sha
    }
```

_Figure 9. Entity-relationship model of the UI's normalized Parley snapshot. Normalizing by node ID lets Frontier, Board, DAG, and Doctor tabs share selection state._

Sharing a single `selectedIssueId` across tabs means pressing `enter` or switching from `Doctor` to `DAG` keeps the operator focused on the same issue.

### Prioritizing views by impact and effort

Not all five tabs need to land at once. Figure 10 plots candidate UI capabilities on two axes—implementation effort versus operator value—to sequence delivery cleanly.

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

_Figure 10. Prioritization quadrant for taskalisk-ui features. Frontier, Doctor, and offline bundle replay deliver high value with low risk and form Phase 1._

This ordering lets maintainers use `taskalisk-ui` productively in Phase 1 while the interactive DAG layout and write modals are built incrementally.

### Compatibility, failure handling, and branch isolation

Every `taskalisk` invocation can fail due to missing `gh` authentication, network timeouts, `--strict` doctor warnings, or an unrecognized `_schema` version. Table 3 specifies how `taskalisk-ui` handles each failure mode without crashing the terminal session.

| Failure condition | Detection mechanism | UI behaviour | Recovery action |
| --- | --- | --- | --- |
| `taskalisk` binary not on `PATH` | `ENOENT` on `spawn` | Show setup banner with `cargo install --path crates/taskalisk --locked` | Retry or load offline bundle |
| Unrecognized `_schema` major version | Schema version check in Parley validator | Show compatibility error in status footer and Diagnostics drawer | Prompt user to rebuild `taskalisk` or update `ui/` |
| `gh` auth missing or rate-limited | Non-zero exit + Parley error record | Preserve last good `TaskaliskSnapshot`; show warning badge in footer | Switch to `Bundles` tab for offline replay |
| Untrusted or malformed issue text | ANSI escape / control-char sanitizer | Strip CSI/OSC sequences; render plain escaped text | Never execute or interpret raw issue text |

_Table 3. Failure modes and degraded states for taskalisk-ui. Preserving the last valid snapshot keeps the workbench usable during transient network errors._

Development of `taskalisk-ui` itself stays isolated on its own worktree and feature branch (`feat/taskalisk-ui`), separate from `main` and task execution branches, as illustrated in Figure 11.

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

_Figure 11. Branch isolation for taskalisk-ui. UI work evolves in the taskalisk-ui worktree without blocking concurrent Rust compiler tasks._

## Verification and rollout

We will roll out `taskalisk-ui` in four phases, each delivering a runnable, tested increment on `feat/taskalisk-ui` before opening a pull request against `main`. Every phase pairs Vitest unit tests using Bijou's `createTestContext()` with recorded Parley fixtures from `tests/fixtures/`.

```mermaid
gantt
    title taskalisk-ui rollout plan
    dateFormat YYYY-MM-DD
    section Phase 1 Read-only core
        Parley NDJSON parser and snapshot model :p1a, 2026-12-04, 2d
        Frontier tab and inspector drawer      :p1b, after p1a, 2d
        Doctor tab and ANSI sanitizer          :p1c, after p1b, 2d
    section Phase 2 Boards and bundles
        Kanban Board tab and milestone filter  :p2a, after p1c, 2d
        Bundles tab and offline replay         :p2b, after p2a, 2d
    section Phase 3 DAG and mutations
        DAG explorer pane                      :p3a, after p2b, 3d
        Propose-then-apply edge edit modal     :p3b, after p3a, 2d
    section Phase 4 Execution and budgets
        Budget-plan and compare-plans views    :p4a, after p3b, 2d
        Watch mode and Baker Street status     :p4b, after p4a, 2d
```

_Figure 12. Phased delivery schedule for taskalisk-ui. Each phase ends with a green Vitest suite and a runnable `make tui` checkpoint._

Verification criteria across all phases require:

1. **Deterministic surface tests:** Every tab and modal has Vitest tests rendering into `createTestContext()` against golden Parley NDJSON fixtures, with calibration (verified failing when behavior is broken).
2. **Sanitization tests:** Fuzz/property inputs containing ANSI escape sequences, OSC hyperlinks, and control characters render safely without leaking raw escapes to the `Surface`.
3. **Strict TypeScript checks:** `npm run typecheck` (`strict: true`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`) and `npm run build` pass cleanly in `ui/`.
4. **Offline smoke run:** `make tui` launches against a fixture bundle when `GH_TOKEN` is absent, proving zero hard dependency on live GitHub for UI development.

## Open decisions

Four design questions remain open for maintainer review before Phase 2 and Phase 3 implementation begins.

| ID | Question | Options | Current leaning |
| --- | --- | --- | --- |
| `OD-1` | Should `taskalisk-ui` discover `taskalisk` from `PATH` only, or fall back to `../target/release/taskalisk` in a source checkout? | `PATH` only vs `PATH` with `target/release` fallback | Check `PATH` first, then `../target/release/taskalisk` when running inside the repo |
| `OD-2` | How should the `DAG` tab render graphs wider than 120 terminal columns? | Panning 2D surface vs collapsible indented dependency tree (`TreeView`) with focus | Collapsible dependency tree by default, with optional 2D box-art view |
| `OD-3` | Should `make tui` accept a `--bundle FILE` argument for instant offline launch? | CLI flag passthrough (`make tui ARGS="--bundle ..."`) vs in-app file picker only | Support both CLI flags (`--repo`, `--bundle`) and an in-app `Bundles` tab |
| `OD-4` | Should `ui/` be included in root CI (`.github/workflows/test.yml`) when `ui/` changes? | Add Node/Vitest job on `ui/**` paths vs manual local checks until Phase 1 lands | Add a path-filtered `ui` CI job once Phase 1 lands |
| `OD-5` | When should we add a `wasm32` build of `issue-dag-core` + `GitBrowserAdapter` (GitHub REST/GraphQL) for in-memory what-if planning and `bijou-web`? | After Phase 2 (behind `TaskaliskPort`) vs defer indefinitely | Prototype behind `TaskaliskPort` once Phase 1-2 views stabilize |

_Table 4. Open decisions requiring maintainer input before merging Phase 2+ work._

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

_Table 5. Glossary of Taskalisk and UI terms._

### Prior art

`taskalisk-ui` draws on three existing patterns in the FlyingRobots ecosystem and terminal tooling:

- **DOGFOOD (`flyingrobots/bijou`):** Demonstrates Bijou's `createFramedApp()` and `createTuiAppSkeleton()` patterns, inspector drawer, command palette, and deterministic `createTestContext()` surface testing.
- **Generated container views (`docs/views.md`):** Defines the milestone board columns (`Blocked`, `Frontier`, `In Flight`, `Merge Gate`, `Settled`) and dependency graph presentation that `taskalisk-ui` makes interactive.
- **Lazygit / k9s:** Established keyboard-first terminal workbenches that shell out to an authoritative CLI (`git`, `kubectl`) and gate destructive writes behind explicit confirmation modals.

### References

1. FlyingRobots, "Taskalisk Output Contract (Parley)," `docs/topics/output/README.md`, 2026. [^1]
2. FlyingRobots, "Taskalisk Frontmatter Model (`issue-dag/2`)," `docs/frontmatter-model.md`, 2026. [^2]
3. FlyingRobots, "Taskalisk Threat Model," `docs/threat-model.md`, 2026. [^3]
4. FlyingRobots, "Views: the generated comment on a container," `docs/views.md`, 2026. [^4]
5. FlyingRobots, "Bijou TUI App Skeleton (`@flyingrobots/bijou-tui-app`)," `https://github.com/flyingrobots/bijou`, 2026. [^5]

[^1]: Supports the Parley NDJSON adapter, schema versioning, and `lock_args` contract in Technical design.
[^2]: Supports node/container fields (`.blocked_by`, `.children`, `.holds`, `.meters`, `.size_hours`, `.status`).
[^3]: Supports the ANSI sanitization and untrusted-issue exclusion requirements in Trust and security boundaries.
[^4]: Supports the Kanban column model and milestone hierarchy in Workspace layout and primary tabs.
[^5]: Supports the Bijou framed shell, drawer, and `createTestContext()` testing strategy.
