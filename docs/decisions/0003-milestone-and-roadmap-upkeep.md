# 0003. Milestones and the ROADMAP are generated views, kept current by a sync job

Status: Proposed, revision 2, 2026-11-28. Agent-written and not yet human-reviewed. Revision 2 applies the review in Reader's inbox (receipt: `FB` items, labelled by severity). Each decision can be overruled in review; the merge records acceptance. The contract details are in [views.md](../views.md).

> [!WARNING]
> Decisions 4, 5, 16, 19, 20 and 30 below are superseded by ADRs [0004](0004-views-live-in-a-generated-comment.md), [0005](0005-publish-with-the-workflow-token.md), [0006](0006-generated-writes-are-exempt-from-propose-then-apply.md) and [0007](0007-the-bulk-write-guard-classifies-changes.md), which the owner decided on 2026-11-28. Decision 5 says a concurrent human edit is detected. That is wrong: the protocol could overwrite one and report success. The text below has not yet been revised to match. The [Decisions Ledger](decisions-ledger.md) lists the work that remains.

## Context

Taskalisk groups work with containers. A container (`.kind: container`) lists its members in `.children` and never blocks ([frontmatter model](../frontmatter-model.md)). Two repositories use the pattern by hand:

- `flyingrobots/school` groups its milestones (#424 to #429) as containers. Each milestone body has a Mermaid graph, a board and a line of counts between markers, and its working log is in comments.
- `flyingrobots/school#75` is the ROADMAP: a container of the roadmap's tasks, pinned. Its footer reads "Compiled 2026-11-23", five days before revision 1 was drafted. Its view is already out of date.

The school views came from a prototype for #68, which colours the DAG by status. That prototype is not on `main`. Nothing in this repository writes a view into an issue body today:

- `--emit-roadmap` prints a ROADMAP block with its own marker, `BEGIN GENERATED ISSUE DAG`, and a person pastes it. The Python compiler is frozen by [0001](0001-rust-issue-dag-contract.md).
- The `edit` command rewrites a child's whole body to change one `.blocked_by` line. Its restore-on-failure path is for a failed run, not for a concurrent human edit.
- The compiler's node records carry the title of GitHub's native milestone. Nothing else uses it.
- The `doctor` command is planned (#42, #49, #50, #52, #53) and is not built. The Parley doctor checks the output protocol and is a different tool.

Facts checked for this revision:

- Events made with `GITHUB_TOKEN` do not start new workflow runs, except `workflow_dispatch` and `repository_dispatch` ([GitHub: the GITHUB_TOKEN](https://docs.github.com/en/actions/concepts/security/github_token)).
- GitHub documents a limit of three pinned issues per repository ([GitHub: pinning an issue](https://docs.github.com/en/issues/tracking-your-work-with-issues/administering-issues/pinning-an-issue-to-your-repository)).
- GitHub's best-practices page says conditional requests are unsupported for `PATCH` unless an endpoint documents otherwise, and the Update Issue endpoint documents no such exception ([GitHub: best practices](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api)). Concurrent body edits therefore cannot be serialised by the server.
- Concurrency with `cancel-in-progress: false` keeps one running run and replaces a pending run with a newer one. A changelog dated 2026-05-07 adds a `queue` option to hold more pending runs ([GitHub: control workflow concurrency](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency); [changelog](https://github.blog/changelog/2026-05-07-github-actions-concurrency-groups-now-allow-larger-queues)). The exact syntax of that option is not yet checked.
- The threat model's C1 policy trusts a bot only through an explicit `--trust` entry. Permissions do not make a bot trusted (`docs/threat-model.md`).
- Profile S2 makes a linked pull request override `.status`, including `blocked`. Q2 makes a ready node dispatchable only if its status is not `blocked`.
- The compiler's frontmatter parser matches the block at the start of the body, so text after the frontmatter is not read as input.
- The owner reports that GitHub renders Mermaid 12.1.0, which supports `kanban`. That report is not independently verified.

## Principles

- **A generated view is disposable; human text is not.** The ownership boundary follows from that. Wrong generated output can be regenerated. A background writer that overwrites a human decision cannot be undone safely.
- **Determinism covers the inputs that are named.** A view's digest covers its own inputs and nothing else. An artifact that omits membership cannot certify it.
- **One compile is a consistency boundary.** All views in a run derive from one observation set. Publication is a separate step, and it is reported per target.
- **Completion and acceptance differ.** The sync job never closes a container. A person accepts a milestone's outcome.

## Decisions

### Vocabulary and membership

1. **The ROADMAP is named, not discovered.** The sync workflow takes the root as an explicit input, `roadmap: owner/repo#N`. The root's children must be milestones, and a milestone's children must be tasks or gates. Any other shape is refused with the findings in [views.md](../views.md#failures). Discovery from the graph would have to guess which containers count, and an unrelated container would then be treated as a roadmap.

2. **Membership is `.children`, and a task belongs to at most one milestone.** No frontmatter field is added: a new `.` key would change the `.dag` version. A single membership rule keeps the ROADMAP's sums honest. A task in two milestones would be counted twice.

3. **Gates are ordinary tasks.** A gate task type would change the closed `.type` set and so require `issue-dag/3`. Containers never block, so a gate expresses its milestone's readiness through ordinary edges.

### The generated surface

4. **Views live in the issue body, between markers.** The owner asked for the DAG and the board to be illustrated in the issue body, so the body is the surface. The writer changes only the text between marker pairs, and the invariant is that every byte outside them is unchanged. [views.md](../views.md#what-the-writer-may-touch) defines the markers and their parsing.

5. **Concurrent human edits are detected, not prevented.** GitHub has no server-side precondition for a body update, so a human edit that lands between the writer's read and its write can be lost. The writer re-reads immediately before its write, verifies the result after it, and reports any conflict with the preimage, the intended body and the observed body as artifacts. It never restores an older whole body. The residual overwrite risk is accepted for v1. If the owner needs an absolute guarantee that no human text is lost, the alternative is a bot-owned comment that links from the issue. Choosing it changes this decision and the placement of the views, and it is recorded as the alternative under [Alternatives](#alternatives-considered).

6. **A view's digest covers its inputs only.** Each view's digest is a SHA-256 over its kind, renderer version, profile version and canonical inputs. No timestamp and no global compile hash enter the digest, so a change elsewhere in the repository does not rewrite a view. The writer compares a region's digest with the digest of its current inputs and writes only when they differ. Every view is rendered from one compile, so the milestones and the ROADMAP agree with each other.

7. **Versions are separate.** The begin marker carries the protocol version `v1`, and the renderer's version lives in the region's first line. A renderer upgrade therefore needs no marker change. A region whose renderer is newer than the binary's is refused.

### What the views show

8. **Board columns are a first-match function of compiler status.** Each open task falls into exactly one of Done, Not planned, In review, Active, Parked, Blocked, Ready or Waiting, in that precedence. The rule reads the compiler's status and frontier and never inspects pull requests itself. A task marked `blocked` in the frontier is Blocked, not Ready. The full table and the summary arithmetic are in [views.md](../views.md#board-classification).

9. **Not planned is not done.** A milestone's done count counts only completed tasks. The compiler currently lets a not-planned blocker satisfy an edge, and profile change #36 will change that. Each view states its profile version, and a profile change re-renders every view through the digest.

10. **Generated text states facts only.** "Active: 0 · In review: 0" is generated. "Nothing is in flight" is interpretation and belongs in the human section. The footer of school#75 is the example to avoid.

11. **Size is budgeted for the whole body.** GitHub text is limited to 65,536 characters, and the writer budgets 60,000 for the body as a whole, including the human text it keeps. The form degrades in a fixed order, graph, then table, then counts, and never truncates a graph mid-node. If the human text alone leaves too little room, the target is refused. The full render goes into the job summary.

12. **The board is a table in v1.** A Mermaid `kanban` block is a later view kind. It ships after a live render on GitHub confirms the owner's report. The status-coloured graph from #68 is the v1 graph.

13. **Trust and escaping.** Titles of untrusted issues never appear in a view; the node shows its identifier. Titles of trusted issues are escaped with the Markdown encoders. Mermaid labels use their own encoder, and interpolated display text must never contain `<!--` or `-->`. The one comment in a region is the writer-owned metadata record that starts it, which is not a marker (`views.md`, *Escaping*).

### When the views change

14. **Triggers.** The workflow runs on `issues` (opened, edited, closed, reopened, transferred, deleted), on `pull_request` (opened, edited, reopened, ready for review, converted to draft, closed), on manual dispatch, and nightly. The nightly run is best effort. Labels do not trigger it, because S2 does not read labels. Writes made by other workflows with `GITHUB_TOKEN` do not trigger it either, so those writers must dispatch it or accept the nightly delay. The full matrix is in [views.md](../views.md#triggers).

### Who runs it

15. **A reusable workflow, not a bot.** The workflow is hosted in `flyingrobots/taskalisk` and called by full SHA from each consumer repository. Its permissions are `contents: read`, `issues: write` and `pull-requests: read`, and it runs only for same-repository events. It builds the pinned Taskalisk revision with `cargo install --locked --git` and caches the result, so consumer repositories do not wait for release binaries. A GitHub App is not worth it now: it needs a registration, a private key and a receiver that stays up, and it adds a permission surface that the threat model must cover. Revisit it when a container lives in another repository or a change must show within seconds.

16. **CRITICAL: The publishing identity is trusted explicitly, and that grant is wider than the sync job.** Without an explicit `--trust github-actions[bot]` entry for the home repository, a container the sync job edits becomes untrusted on the next compile, and the dashboard disqualifies its own source. The login `github-actions[bot]` is shared by every workflow in the repository that writes with `GITHUB_TOKEN`, so the entry trusts all of them, not only the sync job. A dedicated GitHub App identity would scope the grant to `--trust app/<name>`, which the threat model already normalises (C1). The owner must choose between accepting the wider grant with a rule that limits which workflows may write issues, and a dedicated App identity used only for this job. The second choice reverses decision 15 for identity reasons, not for authentication. Until the owner decides, no trust entry is added. The entry is a trust decision for the owner to vet and approve; it is not granted by this ADR. An acceptance test performs the automated edit, recompiles, and checks admission and planning.

17. **Concurrency coalesces; it does not queue.** The workflow uses `cancel-in-progress: false`. A running run finishes, and a newer pending run replaces an older pending one. That eviction is intended, because every run recomputes the whole view set from current state. The `queue` option is not used.

18. **The sync job fails closed.** An invalid or incomplete compile, a missing or duplicated root, or a topology violation writes nothing and fails the run. A view that could not be rendered from complete data is never written. Failure effects by finding are in [views.md](../views.md#failures).

19. **Writes are protocol-bound.** The writer validates every target before its first mutation. For each target it re-reads the body, splices the regions into that fresh body, and writes. It then reads the body back and records a per-target outcome: unchanged, written and verified, refused, conflict, failed, or outcome unknown. A run can end partially published, and it reports that. An outcome that is unknown is observed again before any retry. The steps are in [views.md](../views.md#write-protocol).

### Policy and execution

20. **Regeneration is exempt from propose-then-apply, for regions only.** Creating containers, adding markers, editing frontmatter, pinning and trusting an identity stay propose-then-apply. The exemption covers writing the text between markers, derived from frontmatter with no judgement involved. It requires the owner's approval, and it applies only after the writer in decisions 4 to 6 and 19 exists.

21. **Views do not affect planning.** `plan`, the frontier, the ranking and the batch never read a view region. A container never blocks, so an unfinished milestone blocks nothing. The acceptance test edits a region and checks that the planning result is unchanged.

22. **The doctor and the sync job share validators.** Marker, version, topology, completeness and budget checks run in the sync job immediately. The doctor reuses them and adds the rules in [views.md](../views.md#doctor-rules). `taskalisk view sync --check` previews the rendered diffs and exits non-zero on drift, so a renderer change can be reviewed before it reaches a body.

23. **The renderer lives in the Rust binary.** The binary already has `--emit-mermaid` and `--emit-roadmap`. This work does not wait for the cutover (#32), and the Python gets no new features.

### Deferred and rejected

24. **Milestones are never closed automatically.** Closing a milestone is a person's acceptance. The doctor reports `milestone.state_mismatch`.

25. **Native milestones and sub-issues are not sources.** A native milestone is a mirror at most, and a mismatch finding waits for a defined correspondence. Native sub-issues would be a second store, which `--compare-relationships` already shows is costly. Both are deferred.

26. **Cross-repository containers are out of v1.** Membership, prerequisite observation and writes are separate capabilities, and v1 grants none of the cross-repository ones. A cross-repository child is reported as `view.cross_repo`.

27. **The ROADMAP is pinned by a person.** The sync job never pins. Pinning uses one of GitHub's three slots, so the owner chooses it.

28. **No GitHub App, no kanban in v1, no timestamps.** Each is recorded in the decisions above.

29. **The migration of school#75.** School#75 holds tasks directly, so under decision 1 it is not a ROADMAP. The migration creates milestone containers, moves the children under them, and previews the result with `--check`. Until then, tasks outside any milestone appear as Unassigned in the ROADMAP table.

30. **CRITICAL (author's opinion, adopted): a bulk-write guard limits what one run can change.** A renderer regression, or a compile that reads a bad observation, can rewrite every view in every repository in one run. The sync job therefore refuses to write more than five regions in one run by default. A larger change needs a manual dispatch with an explicit override input, and a run after a renderer-version change is a dry run (`view sync --check`) that a person reviews before the first live write. The limit is a safety bound, not a scheduling rule, and it is enforced before the first mutation.

## Consequences

Nothing below is filed yet. Filing follows the owner's approval of this ADR.

- **Reusable workflow**, in `flyingrobots/taskalisk`, with a ten-line consumer template.
- **The view writer and validators** in the Rust crate: markers, the digest, the writer protocol, `view sync` and `view sync --check`.
- **Renderers:** the summary, the board table, the graph from #68, and the ROADMAP table.
- **The trust entry** for the publishing identity, after the owner's vetting.
- **Acceptance spikes:** live-rendering the kanban and graph constructs, measuring API calls against the real API, and checking the `queue` syntax and the `deleted` event.
- **Documentation:** [views.md](../views.md) is the reference; SKILL.md and AGENTS.md's Read-first list gain pointers. The frontmatter model needs no change.
- **#68** extends to milestones and the ROADMAP. It already blocks the cutover (#32).

## Open questions

1. Approve the exemption in decision 20, for regions only?
2. **CRITICAL:** Approve a trust entry for the publishing identity, and choose its scope (decision 16)? Until this is answered, no entry is added.
5. **CRITICAL:** Accept the shared `github-actions[bot]` identity with a rule restricting which workflows may write issues, or use a dedicated GitHub App identity for this job only (decision 16)? The author's opinion is that the App is worth its cost for this decision alone.
3. Keep in-body views (decision 5), or move them to a bot-owned comment to get a stronger no-loss guarantee?
4. Confirm the three-pin limit against the live repository's behaviour before the doctor relies on it.

## Alternatives considered

- **A GitHub App** that reacts to events: deferred (decision 15).
- **Views written by hand**, as in school: rejected; they go stale (school#75).
- **A timestamp in each view**: rejected (decision 6).
- **A new frontmatter field for membership**: rejected (decision 2).
- **Native sub-issues as the membership source**: rejected (decision 25).
- **Automatic restoration of a whole body after a conflict**: rejected (decision 5). Restoring an older body can overwrite a newer human edit.
- **A bot-owned comment as the generated surface**: the strongest option against lost human edits. It is the alternative for open question 3, not the v1 choice, because the owner asked for the DAG in the issue body.
- **Discovering the ROADMAP from the graph**: rejected (decision 1).
