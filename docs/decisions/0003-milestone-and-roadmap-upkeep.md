# 0003. Milestones and the ROADMAP are generated views, kept current by a sync job

Status: Proposed, by the agent the owner delegated the decisions to, on 2026-11-28. This page is agent-written and has not had a human review. Each decision below can be overruled in review; the merge records acceptance.

## Context

Taskalisk groups work with containers. A container (`.kind: container`) lists its members in `.children` and never blocks; [the frontmatter model](../frontmatter-model.md) defines that. Two repositories already use the pattern by hand:

- `flyingrobots/school` groups its milestones (#424 to #429) as containers. Each milestone body has a Mermaid graph, a kanban board and a line of counts between markers, and its working log is in comments.
- `flyingrobots/school#75` is the ROADMAP: a container of the roadmap's tasks, pinned to the repository. Its footer reads "Compiled 2026-11-23", five days before this decision was drafted, so the view is already out of date.

The school views come from a prototype for #68, which colours the DAG by status and adds a legend. That prototype is not on `main`. Nothing in this repository writes a view into an issue body today:

- `--emit-roadmap` prints a ROADMAP block with its own marker, `BEGIN GENERATED ISSUE DAG`, and a person pastes it. The Python compiler is frozen by [0001](0001-rust-issue-dag-contract.md), so it gets no new features.
- `--emit-mermaid` prints a Mermaid flowchart.
- The `edit` command rewrites a child's whole body to change one `.blocked_by` line, and it restores the body when its run fails. The issue edit history is the ledger.
- The compiler's node records carry the title of GitHub's native milestone. Nothing else uses it.
- The `doctor` command is planned (#42, #49, #50, #52, #53) and is not built. The Parley doctor checks the output protocol; it is a different tool.

Facts about GitHub that this design depends on:

- Events made with the repository's `GITHUB_TOKEN` do not start new workflow runs, except `workflow_dispatch` and `repository_dispatch` ([GitHub: the GITHUB_TOKEN](https://docs.github.com/en/actions/concepts/security/github_token)). A job can edit issue bodies without starting itself again.
- A parent issue can have up to 100 sub-issues ([GitHub changelog, 2024-12-12](https://github.blog/changelog/2024-12-12-github-issues-projects-close-issue-as-a-duplicate-rest-api-for-sub-issues-and-more/)).
- The owner reports that GitHub renders Mermaid 12.1.0, which supports `kanban` blocks. I have not checked that independently. The first sync in a test repository must confirm it (Decision 12).
- Unverified: GitHub allows three pinned issues per repository. I could not confirm that limit from GitHub's documentation, so the doctor rule for pinning waits on checking it.

```mermaid
flowchart LR
  T[Event or nightly run] --> C[Compile from GitHub]
  C -->|exit 2 or incomplete| F[Write nothing and fail]
  C --> R[Render each view]
  R --> D{Text changed?}
  D -->|no| N[Stop: nothing to write]
  D -->|yes| W[Write inside the markers only]
  W --> V[Read back and check the edit history]
```

_Figure 1. One run of the sync job. Every view is rendered from one compile, so the milestones and the ROADMAP agree with each other._

## Decisions

### Vocabulary and membership

1. A **milestone** is a container whose `.children` are tasks. The **ROADMAP** is the root container: a container that no other container lists, whose `.children` are milestones. A home repository has exactly one root. The sync job finds milestones and the root from the graph, never from titles, labels or pins. A container that has both task children and container children is a finding.

2. Membership is `.children` alone. No frontmatter field is added. A new `.` key would change the `.dag` version, as the frontmatter model's versions section requires, and the view configuration belongs in the body. Nothing about rendering goes into a `.` key, which keeps the format tool-neutral.

### Where the views live

3. A view is the text between one pair of markers in an issue body:

   ```text
   <!-- taskalisk:view begin kind=milestone-graph version=1 -->
   ...generated text...
   <!-- taskalisk:view end -->
   ```

   The kinds are `milestone-graph` (the graph and the board of one milestone), `milestone-summary` (its count line) and `roadmap-table` (the ROADMAP's table of milestones). Each kind has its own version. A version bump re-renders every view of that kind.

4. The sync job writes only inside a pair of markers. Everything else in the body is human text: Outcome, Scope, Decisions and the acceptance list. A container without markers is never written. A one-time command, `taskalisk view init`, adds the markers after approval. Removing the markers stops the job from writing that body; the generated text stays until someone deletes it.

5. A body with two begin markers of one kind, an unpaired marker, or markers nested inside each other is refused. The job writes nothing to it and reports `view.markers`.

### What the views show

6. Every view is a pure function of the compile output, with the discipline of the existing `render_roadmap_block`. A view contains no timestamp. Its footer names the compile digest (the first 16 characters of `artifact_hash`, as `--emit-roadmap` already prints) and the profile version. The sync job compares the new text with the current text and writes only when they differ. Without that rule every run edits every container, and a timestamp would cause that on its own.

7. Generated text states facts only. A judgement such as "nothing is in flight" belongs in the human section, because it goes stale. The footer of school#75 is the example to avoid.

8. The **milestone-summary** line gives the counts of open, done, blocked and not-planned tasks, and the sum of `.size_hours` over open tasks. A task with no estimate is not counted in the sum; the number of such tasks is printed beside the total. The total is never presented as complete.

9. The **milestone-graph** view is the status-coloured flowchart from #68. It collapses done tasks into one node, as school#75 does, and draws prerequisites from outside the milestone as dashed nodes. It also carries a board with these columns. Each column comes from the compile output, never from the view:

   | Column | Source |
   | --- | --- |
   | Done | closed, completed |
   | Not planned | closed, not planned (shown apart; see Decision 10) |
   | In review | status `in-review` |
   | Active | status `wip` or `in-progress`, or a draft pull request |
   | Ready | derived status `open-frontier` |
   | Blocked | derived status `blocked` |
   | Parked | `.status: parked` |

   The status names are the ones #68 uses. The implementation issue checks them against the compile output's fields. A task that fits no column is a finding, never a silent omission.

10. **Not planned is not done.** A milestone's done count counts only closed-completed tasks. Today the compiler lets a not-planned blocker satisfy an edge (corpus case `g2-not-planned-satisfies`). Profile change #36 will change that, so every view states its profile version, and a profile change alters the digest and re-renders every view.

11. **Size.** Each region is capped at 24,000 characters. Above the cap the view keeps the summary and the first items, then links to the milestone issue for the rest and says what was cut. GitHub text is limited to 65,536 characters, the limit `--emit-roadmap` already documents. The repository measured a 999-issue backlog compiling in about 78 seconds against the fake `gh`, so a full compile per event is affordable.

12. **Mermaid.** The `kanban` block relies on the owner's report that GitHub renders Mermaid 12.1.0. The first sync in a test repository renders one view of each kind and the result is recorded in that run's notes. If a block fails there, the board falls back to a table with the same columns, and that change is a new view version.

13. **Trust and escaping.** Titles of untrusted issues (`issue.untrusted`, `pull_request.untrusted`) never appear in any view. Those nodes show their ID and a marker, the rule the trust findings already follow. Titles of trusted issues go through the existing cell and code escaping (`_md_cell`, `_md_code`; [threat model](../threat-model.md) C5). The tool builds links from owner, repository and number only. Text from comments never enters a view.

### When the views change

14. The sync job runs on these events of the home repository: `issues` (edited, closed, reopened, transferred), `pull_request` (opened, ready for review, converted to draft, closed), `workflow_dispatch`, and a nightly `schedule`. It does not use `pull_request_target`. A pull request from a fork gets a read-only token, so the event-driven job does not run on it; the nightly sweep reads its state through the API instead.

15. A change to one task affects every milestone that lists it, every milestone whose tasks depend on it (the dashed nodes), and the ROADMAP. The sync job does not work out that subset. It compiles once, renders every view, and writes only the views whose text changed. The compile is the expensive step, and it runs once per job.

16. **Milestone upkeep** is therefore needed whenever a task in a milestone changes state, is added or removed, or is edited, and whenever the milestone's own frontmatter changes. **ROADMAP upkeep** is needed whenever a milestone's summary changes, a milestone is added or removed, or the root changes. Because the ROADMAP aggregates everything, it changes on almost every event; the cost is one more write only when its text actually changed.

### Who runs it

17. **A CI job, not a bot.** Each repository that uses views runs a GitHub Actions workflow that invokes `taskalisk view sync` with `permissions: { contents: read, issues: write }` and nothing more. A GitHub App is not worth it now. An App needs a registration, a private key and a receiver or runner that stays up, and it adds its own permission surface under [threat model](../threat-model.md) C8. The work is batch and event-driven, and `GITHUB_TOKEN` covers the home repository. Revisit an App when a container lives in another repository, because `GITHUB_TOKEN` is scoped to one repository, or when a change must show within seconds.

18. **Concurrency.** The workflow sets `concurrency: { group: taskalisk-views-<repository>, cancel-in-progress: false }`, so runs queue and two runs never write the same body at once. The queue does not serialise human edits; Decision 20 covers those.

19. **Fail closed.** If the compile exits 2 (invalid frontmatter, a cycle, unresolved prerequisites) or is incomplete (a `gh` or `git` failure, an unavailable observation), the job writes nothing, fails, and lists its findings. A view left by a failed run is stale, and the doctor reports `view.stale`. A view is never rendered from partial data.

20. **Writing a region.** The job reads the body, replaces the text between each marker pair, and writes the body back. It then reads the edit history. If that history shows another editor's version between the one the job read and the one it wrote, the job restores that editor's version from the history, replaces only the region in it, and fails with `view.conflict`. The next run starts from the restored text. GitHub replaces a whole body on each edit, so this check is what keeps a human edit from being lost silently.

21. Writes go only to containers of the home repository whose frontmatter is trusted. The job never writes to a stranger's issue ([AGENTS.md](../../AGENTS.md), Security).

22. **Policy.** The sync job writes regions only, and its output is a deterministic function of the frontmatter. [AGENTS.md](../../AGENTS.md) requires propose-then-apply for issue writes that take judgement, such as edge edits. This decision proposes an exemption for region regeneration only. Creating containers, adding markers, editing frontmatter and pinning stay propose-then-apply. The exemption needs the owner's approval (open question 1).

### The execution plan

23. Views do not affect dispatch. `plan`, the frontier, rank and batch selection never read a view region. A container never blocks ([the frontmatter model](../frontmatter-model.md)), so an unfinished milestone blocks nothing. A gate is an ordinary task with ordinary edges, so it affects the plan as any task does. A test edits a view region and checks that no plan output changes.

24. Later, and optional: `plan` may emit a read-only `taskalisk.milestone` line with the summary counts. It is a new message, with its own schema version under `skills/taskalisk/schemas/`.

### Doctor

25. The milestone and ROADMAP checks are doctor rules. The doctor is not built yet (#42, #49, #50, #52, #53), so these rules are specified here and implemented with it. The doctor is read-only; it proposes fixes and does not apply them.

    | Code | Finding |
    | --- | --- |
    | `roadmap.none`, `roadmap.multiple` | the repository has no root, or more than one |
    | `roadmap.not_pinned` | the root is not pinned (waits on the pin limit being verified) |
    | `milestone.orphan` | a milestone is not a child of the root |
    | `milestone.empty` | a milestone has no children |
    | `milestone.multi_membership` | a task is a child of two milestones |
    | `milestone.mixed_children` | a container has both task and container children |
    | `milestone.state_mismatch` | a milestone is open with every child closed, or closed with open children; reported, never closed automatically |
    | `view.stale` | a view's digest differs from the current compile |
    | `view.markers` | markers are duplicated, unpaired or nested |
    | `view.size` | a region is at its cap |
    | `view.cross_repo` | a child is in another repository, which v1 does not support |
    | `native.milestone_mismatch` | GitHub's milestone field disagrees with the container |

    The final codes are settled when the doctor is built.

### GitHub's native features

26. The native milestone is a mirror, never a source. GitHub gives an issue one milestone, so a task that belongs to two milestones is a doctor finding (`milestone.multi_membership`). The sync job does not write native milestones in v1, and due dates are not modelled.

27. Native sub-issues are deferred. Mirroring `.children` into them adds a second relationship store that has to stay in sync, which is the problem `--compare-relationships` already solves for `blocked_by`. A parent takes at most 100 sub-issues. A milestone will rarely reach that limit; a ROADMAP could.

28. People pin the ROADMAP. The sync job never pins.

### Delivering the tool to CI

29. The job needs a Taskalisk binary. Release binaries are out of scope for #32, and the Python gets no new features (0001). Two options exist: build from source in CI with the toolchain pinned in `rust-toolchain.toml`, cached between runs; or wait for a release-binary issue. I recommend building from source now and filing release binaries separately.

30. The renderer and the writer live in the Rust binary, in `crates/taskalisk`. The binary already has `--emit-mermaid` and `--emit-roadmap`, so this work does not wait for the cutover (#32). The new markers are `taskalisk:view`. The Python's `BEGIN GENERATED ISSUE DAG` marker stays as it is until the Python is removed.

### Working log and human text

31. The working log stays in comments. Taskalisk neither writes nor reads comments. A decision that changes the graph becomes a frontmatter edit, proposed and applied the way edges are. An accepted decision that does not change the graph goes into the human Decisions section of the body.

### Rollback and versioning

32. Rollback is removing the markers. A `taskalisk view remove` command, if one is built, is proposed and applied like `view init`.

33. Each view kind carries a version. A bump re-renders the views of that kind. Golden renders pin each version.

## Consequences

The design implies the work below. None of it is filed yet; filing follows the owner's approval of this decision.

- **Delivery.** A CI job that builds the binary from source, with a cache; release binaries as a separate issue.
- **#68.** Its status colours and legend extend to milestones and the ROADMAP. #68 already blocks the cutover (#32).
- **The view writer, in the Rust crate.** Markers, region replacement, the edit-history check, and the commands `view init`, `view sync` and `view remove`.
- **Renderers.** The milestone summary, the milestone graph with its board, and the ROADMAP table.
- **The workflow template**, installed per repository.
- **Doctor rules** (Decision 25), after #42.
- **Documentation.** The output contract for views, SKILL.md, and AGENTS.md's Read-first list. The frontmatter model needs no change, because membership already exists.
- **Later and optional.** The native milestone mirror, the sub-issue mirror and the `plan` milestone line.

The view writer does not have to wait for the cutover (#32). The skill can switch to the binary later.

## Open questions

1. Should region regeneration inside markers be exempt from propose-then-apply? Recommended: yes, for regions only (Decision 22).
2. How does CI get the binary? Recommended: build from source now (Decision 29).
3. Native milestones: report only, in v1? Recommended: yes (Decision 26).
4. The sub-issue mirror: defer? Recommended: yes (Decision 27).
5. Cross-repository containers: out of v1? Recommended: yes.
6. A `gate` task type would change the closed `.type` set and so needs `issue-dag/3`. Recommended: no; gates stay ordinary tasks.
7. Should containers close automatically when their children finish? Recommended: no; the doctor reports the mismatch (`milestone.state_mismatch`).
8. The three-pin limit must be verified before the doctor relies on it.

## Alternatives considered

- **A GitHub App** that reacts to events: rejected for now (Decision 17).
- **Views written by hand**, as in school: rejected, because they go stale (school#75).
- **A timestamp in each view**: rejected (Decision 6).
- **A new frontmatter field for milestone membership**: rejected (Decision 2).
- **Native sub-issues as the source of membership**: rejected; they would be a second store (Decision 27).
