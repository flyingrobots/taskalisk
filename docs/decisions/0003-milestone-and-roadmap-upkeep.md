# 0003. Milestones and the ROADMAP are generated views, kept current by a sync job

Status: Proposed, revision 3, 2026-11-28. Agent-written. Revision 3 brings the text into line with ADRs [0004](0004-views-live-in-a-generated-comment.md) to [0013](0013-define-the-root-failure-scope-and-board-partition.md), which decided the questions this ADR had left open; where one of those ADRs settles a decision below, the decision cites it. The remaining decisions can be overruled in review; the merge records acceptance. The contract details are in [views.md](../views.md), and the [Decisions Ledger](decisions-ledger.md) lists the work that remains.

## Context

Taskalisk groups work with containers. A container (`.kind: container`) lists its members in `.children` and never blocks ([frontmatter model](../frontmatter-model.md)). Two repositories use the pattern by hand:

- `flyingrobots/school` groups its milestones (#424 to #429) as containers. Each milestone body has a Mermaid graph, a board and a line of counts between markers, and its working log is in comments.
- `flyingrobots/school#75` is the ROADMAP: a container of the roadmap's tasks, pinned. Its footer reads "Compiled 2026-11-23", five days before revision 1 was drafted. Its view is already out of date.

The school views came from a prototype for #68, which colours the DAG by status. That prototype is not on `main`. The Rust binary now prints the status-coloured graph with `--emit-mermaid` (#68). Nothing in this repository publishes a view today:

- `--emit-roadmap` prints a ROADMAP block with its own marker, `BEGIN GENERATED ISSUE DAG`, and a person pastes it. The Python compiler is frozen by [0001](0001-rust-issue-dag-contract.md).
- The `edit` command rewrites a child's whole body to change one `.blocked_by` line. Its restore-on-failure path is for a failed run, not for a concurrent human edit.
- GitHub's native milestone is read in one place: the frozen Python compiler's inventory command reads its title. The node schema has a `milestone` field, but it is carried from a `--verify-dag` spec and is null in a plan compiled from GitHub.
- The `doctor` command is planned (#42, #49, #50, #52, #53) and is not built. The Parley doctor checks the output protocol and is a different tool.

Facts checked for this revision:

- Events made with `GITHUB_TOKEN` do not start new workflow runs, except `workflow_dispatch` and `repository_dispatch` ([GitHub: the GITHUB_TOKEN](https://docs.github.com/en/actions/concepts/security/github_token)).
- GitHub documents a limit of three pinned issues per repository ([GitHub: pinning an issue](https://docs.github.com/en/issues/tracking-your-work-with-issues/administering-issues/pinning-an-issue-to-your-repository)).
- GitHub's best-practices page says conditional requests are unsupported for `PATCH` unless an endpoint documents otherwise, and the Update Issue endpoint documents no such exception ([GitHub: best practices](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api)). Concurrent body edits therefore cannot be serialised by the server. This is why the views do not live in the body (decision 4).
- Concurrency with `cancel-in-progress: false` keeps one running run and replaces a pending run with a newer one. A changelog dated 2026-05-07 adds a `queue` option to hold more pending runs ([GitHub: control workflow concurrency](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency); [changelog](https://github.blog/changelog/2026-05-07-github-actions-concurrency-groups-now-allow-larger-queues)). The exact syntax of that option is not yet checked.
- The threat model's C1 policy trusts a bot only through an explicit `--trust` entry. Permissions do not make a bot trusted (`docs/threat-model.md`).
- Profile S2 makes a linked pull request override `.status`, including `blocked`. Q2 makes a ready node dispatchable only if its status is not `blocked`.
- The compiler's frontmatter parser matches the block at the start of the body, so text after the frontmatter is not read as input.
- The owner reports that GitHub renders Mermaid 12.1.0, which supports `kanban`. That report is not independently verified.

## Principles

- **A generated view is disposable; human text is not.** The ownership boundary follows from that. Wrong generated output can be regenerated. A background writer that overwrites a human decision cannot be undone safely.
- **Determinism covers the inputs that are named.** A view's digest covers its own inputs and nothing else. An artifact that omits membership cannot certify it.
- **One compile is a consistency boundary.** All views in a run derive from one observation set. Publication is a separate step with no transaction, and it is reported per target.
- **A projection names the set it describes.** A view covers the tasks reached from the named root, and claims nothing about tasks outside it.
- **Completion and acceptance differ.** The sync job never closes a container. A person accepts a milestone's outcome.

## Decisions

### Vocabulary and membership

1. **The ROADMAP is named, not discovered.** The sync workflow takes the root as an explicit input, `roadmap: owner/repo#N`. The root's children must be milestones, and a milestone's children must be tasks or gates. Any other shape stops the run ([views.md](../views.md#failures)). Discovery from the graph would have to guess which containers count, and an unrelated container would then be treated as a roadmap.

2. **Membership is `.children`, and within the selected ROADMAP a task belongs to at most one milestone.** No frontmatter field is added: a new `.` key would change the `.dag` version. A single membership rule keeps the ROADMAP's sums honest. A task in two milestones would be counted twice. The rule constrains what a view selects; it does not change what the format lets a container hold.

3. **Gates are ordinary tasks.** A gate task type would change the closed `.type` set and so require `issue-dag/3`. Containers never block, so a gate expresses its milestone's readiness through ordinary edges.

### The generated surface

4. **Views live in one generated comment per container** ([0004](0004-views-live-in-a-generated-comment.md)). Revision 2 put the views in the issue body, between markers. The owner chose the comment instead, because a body writer can overwrite a concurrent human edit. Each enrolled container has one designated comment, identified by repository, parent issue, comment ID and author, and the body carries one link to it. The publisher never writes an issue body or a human-authored comment. [views.md](../views.md#the-generated-comment) defines the comment and its record.

5. **Human text cannot be overwritten, because the writer has no path to it.** Revision 2 said a concurrent body edit would be detected. That was wrong: the protocol compared its read-back with its own earlier read, so an edit between them was lost unseen. Under decision 4 the question does not arise for bodies or human-authored comments. The generated comment itself is disposable. If something else edits it, the writer sees that its bytes no longer match the recorded hash, and ordinary publishing stops. How such a comment is cleared is an open item in [views.md](../views.md#open-items).

6. **A view's digest covers its inputs only.** Each comment's digest is a SHA-256 over its kind, renderer version, profile version and canonical inputs. No timestamp and no global compile hash enter the digest, so a change elsewhere in the repository does not rewrite a view. The ROADMAP's inputs include everything that changes a displayed row, down to the counts and estimates rolled up from tasks. Every view in a run is rendered from one compile. Publication has no transaction across comments, so the comments visible at one moment can come from different runs.

7. **Versions are separate.** The comment's record carries the protocol version `v1`, and the renderer and profile versions beside the digest, not inside it. The writer can therefore tell a version change from an input change. A comment whose renderer is newer than the binary's is refused, never downgraded.

### What the views show

8. **Board columns are a first-match function of compiler status** ([0013](0013-define-the-root-failure-scope-and-board-partition.md)). Every selected member, closed ones included, falls into exactly one of Done, Not planned, In review, Active, Parked, Blocked, Ready or Waiting, in that precedence, with the closed-state rules first. The rule reads the compiler's status and frontier and never inspects pull requests itself. A task marked `blocked` in the frontier is Blocked, not Ready. A member that no rule classifies is a finding, and the run writes nothing. The full table and the summary arithmetic are in [views.md](../views.md#board-classification).

9. **Not planned is not done.** A milestone's done count counts only completed tasks. Closing an open task as not planned lowers the open count and raises the not-planned count; the done count does not move. The compiler currently lets a not-planned blocker satisfy an edge, and profile change #36 will change that. Each view states its profile version.

10. **Generated text states facts only.** "Active: 0 · In review: 0" is generated. "Nothing is in flight" is interpretation and belongs in the human section. The footer of school#75 is the example to avoid.

11. **Size is budgeted for the comment.** The writer budgets 60,000 characters for the comment's whole payload and 24,000 for each section. These are application budgets; GitHub's limit for a comment and its counting unit are checked before the job is enabled. The issue body's length uses none of the budget. The form degrades in a fixed order, graph, then board, then counts, and never truncates a graph mid-node. A comment still over budget is refused. The full render goes into the job summary.

12. **The board is a table in v1, and the graph stays** ([0010](0010-a-table-board-with-a-dependency-graph.md)). The status-coloured graph from #68 is the v1 graph. A Mermaid `kanban` board is outside v1 and needs its own proposal, with a live render on GitHub.

13. **Trust and escaping.** Titles of untrusted issues never appear in a view; the node shows its identifier. Titles of trusted issues are escaped with the Markdown encoders. Mermaid labels use their own encoder, and interpolated display text must never contain `<!--` or `-->`. The one HTML comment the writer generates is the record that starts the comment (`views.md`, *Escaping*).

### When the views change

14. **Triggers.** The workflow runs on `issues` (opened, edited, closed, reopened, transferred, and deleted if GitHub delivers that event to workflows, which is not yet checked), on `pull_request` (opened, edited, reopened, ready for review, converted to draft, closed), on manual dispatch, and nightly. The nightly run is best effort. Labels do not trigger it, because S2 does not read labels. Writes made with `GITHUB_TOKEN` do not trigger it either, so the publisher cannot start itself, and other workflows that edit issues must dispatch it or accept the nightly delay. The full matrix is in [views.md](../views.md#triggers).

### Who runs it

15. **A reusable workflow, not a bot** ([0008](0008-build-the-approved-source-revision.md)). The workflow is hosted in `flyingrobots/taskalisk` and called by full SHA from each consumer repository. Its permissions are `contents: read`, `issues: write` and `pull-requests: read`, and it runs only for same-repository events. It builds the approved Taskalisk revision from source with locked dependencies, and records the build identity and the digest of the executable it ran. A cache entry is used only when its provenance is this trusted workflow. No GitHub App is registered.

16. **The publisher uses the workflow token, and no identity is trusted for it** ([0005](0005-publish-with-the-workflow-token.md)). Revision 2 marked this CRITICAL: under body publishing the sync job edited bodies, so its shared login, `github-actions[bot]`, would have needed a trust entry that covered every workflow in the repository. Decision 4 removed the need. The publisher writes only its own comments, the designated generated comments are excluded from planning and from completion evidence, and the trust gate does not change. Permission to publish does not make the bot trusted.

17. **Concurrency coalesces; it does not queue.** The workflow uses `cancel-in-progress: false`. A running run finishes, and a newer pending run replaces an older pending one. That eviction is intended, because every run recomputes the whole view set from current state. The `queue` option is not used.

18. **The sync job fails closed, and the scope of a failure is explicit** ([0013](0013-define-the-root-failure-scope-and-board-partition.md)). An invalid or incomplete compile, a missing required prerequisite, a missing or duplicated root, a topology violation, an unclassified member, a target identity failure and a guard refusal each write nothing for the whole run. A known enrolled comment that is malformed, of an unsupported version or over budget is refused alone, and valid peers may publish; the run is then unsuccessful. The matrix is in [views.md](../views.md#failures).

19. **Writes are protocol-bound.** Preflight validates the basis, the hierarchy, every target's identity and the guard before the first mutation, and a refusal there means zero writes. Publication then updates one comment at a time by its ID, reads it back, and records a per-target outcome: unchanged, written and verified, refused, failed, mismatch, or outcome unknown. A run can end partially published, and it reports that. An outcome that is unknown is observed again before any retry. The steps are in [views.md](../views.md#write-protocol).

### Policy and execution

20. **Regeneration is exempt from propose-then-apply, for the generated comment only** ([0006](0006-generated-writes-are-exempt-from-propose-then-apply.md)). Enrolling a container, the body link, frontmatter edits, membership changes, closing, pinning and a renderer upgrade stay propose-then-apply. The exemption goes into `AGENTS.md` only after the boundary witnesses pass. Until then it is not in force.

21. **Views do not affect planning.** `plan`, the frontier, the ranking and the batch never read a generated comment. A container never blocks, so an unfinished milestone blocks nothing. The acceptance test edits a generated comment and checks that the planning result is unchanged.

22. **The doctor and the sync job share validators.** Record, version, topology, identity, completeness and budget checks run in the sync job immediately. The doctor reuses them and adds the rules in [views.md](../views.md#doctor-rules). `taskalisk view sync --check` previews the rendered diffs and exits non-zero when any comment would change or be refused, so a renderer change can be reviewed before it reaches a comment.

23. **The renderer lives in the Rust binary.** Since #68 the Rust binary no longer refuses `--emit-roadmap` and `--emit-mermaid`: it prints the ROADMAP block, and the status-coloured graph with its legend. The renderers of the generated views in this decision are still new work in the Rust crate. That work does not wait for the cutover (#32), and the Python gets no new features.

### Outside v1 and rejected

24. **Milestones are never closed automatically** ([0012](0012-keep-gates-acceptance-and-view-scope-narrow.md)). Closing a milestone is a person's acceptance. The doctor reports `milestone.state_mismatch`.

25. **Native milestones and sub-issues are not sources** ([0009](0009-native-milestones-are-observational.md)). V1 never writes a native milestone and reports no mismatch, because no correspondence between a container and a native milestone is defined. Observed native metadata may be shown; it changes no membership, readiness, planning or total. Native sub-issues would be a second store, which `--compare-relationships` already shows is costly.

26. **Cross-repository view membership and publishing are out of v1** ([0012](0012-keep-gates-acceptance-and-view-scope-narrow.md)). A member in another repository stops the run with `view.cross_repo`, and the publisher writes only in the home repository. Prerequisite edges to other repositories are untouched: the compiler observes them as it does today, and one it cannot read makes the basis incomplete.

27. **The ROADMAP is pinned by a person.** The sync job never pins. Pinning uses one of GitHub's three slots, so the owner chooses it.

28. **No GitHub App, no kanban in v1, no new gate type, no timestamps.** Each is recorded in the decisions above.

29. **The migration of school#75** ([0013](0013-define-the-root-failure-scope-and-board-partition.md)). School#75 holds tasks directly, so under decision 1 it is not a ROADMAP, and no ROADMAP view is published for it until it is migrated. The migration inventories the existing milestone containers (#424 to #429), reuses the suitable ones and creates only what is missing. Its preview accounts for every selected task exactly once, keeps prerequisite edges and human text, and shows each membership change. The edits are proposed and applied under the usual approval, then the hierarchy is compiled and read back before publishing is enabled. V1 has no "Unassigned" row: a traversal from a root cannot list the tasks that belong nowhere.

30. **A bulk-write guard classifies why each view would change** ([0007](0007-the-bulk-write-guard-classifies-changes.md), as amended). Revision 2 limited a run to five changed regions, a number that ordinary runs exceeded. The guard now reads the cause. An input change with versions unchanged is written. Any renderer or profile change needs an explicit reviewed run, whether or not inputs changed too. Text that differs with every identity unchanged is refused. A count of target comments, set from a measured inventory, is the backstop. When the guard refuses, the run writes nothing.

## Consequences

Nothing below is filed yet. The [Decisions Ledger](decisions-ledger.md) lists each action with its owner and acceptance criterion (A-01 to A-16).

- **Reusable workflow**, in `flyingrobots/taskalisk`, with a ten-line consumer template and a recorded build identity.
- **The view writer and validators** in the Rust crate: the comment record, the digest, enrolment checks, the preflight guard, the write protocol, `view sync` and `view sync --check`.
- **Renderers:** the summary, the board table, the graph from #68, and the ROADMAP table.
- **Enrolment:** a reviewed list of containers and comment IDs in each home repository.
- **The school migration:** a previewed, approved change of school#75 into a root of milestones.
- **Acceptance spikes:** live-rendering the graph constructs, measuring API calls and the comment size limit against the real API, and checking the `deleted` event.
- **Documentation:** [views.md](../views.md) is the reference; SKILL.md and AGENTS.md's Read-first list gain pointers. `AGENTS.md` gains the exemption in decision 20 only after its witnesses pass. The frontmatter model needs no change.
- **#68** extends to milestones and the ROADMAP. It already blocks the cutover (#32).

## Open questions

The questions that revisions 1 and 2 left open are decided in ADRs 0004 to 0013. What remains is listed in [views.md](../views.md#open-items): three points the decisions do not settle, and the checks to make against GitHub before the job is enabled.

## Alternatives considered

- **Views in the issue body, between markers**: rejected ([0004](0004-views-live-in-a-generated-comment.md)). GitHub offers no conditional update, so a body writer can overwrite a human edit and report success. This was revision 2's choice.
- **A trust entry for `github-actions[bot]`, or a dedicated GitHub App identity**: not needed once the publisher stopped writing bodies ([0005](0005-publish-with-the-workflow-token.md)).
- **A flat limit on the number of changed regions**: rejected ([0007](0007-the-bulk-write-guard-classifies-changes.md)). It could not tell an upgrade from a fault, and ordinary runs tripped it.
- **Freezing every view when one comment is malformed**: rejected ([0013](0013-define-the-root-failure-scope-and-board-partition.md)). A bad comment does not make its peers' inputs invalid.
- **An "Unassigned" row for tasks in no milestone**: rejected for v1 (decision 29). It needs a defined set of all tasks, which a root traversal does not give.
- **Views written by hand**, as in school: rejected; they go stale (school#75).
- **A timestamp in each view**: rejected (decision 6).
- **A new frontmatter field for membership**: rejected (decision 2).
- **Native sub-issues as the membership source**: rejected (decision 25).
- **Discovering the ROADMAP from the graph**: rejected (decision 1).
