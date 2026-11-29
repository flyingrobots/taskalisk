# Views: the generated surface in issue bodies

Reference for the view contract that [ADR 0003](decisions/0003-milestone-and-roadmap-upkeep.md) decides. Status: proposed, not implemented. Nothing here is built yet; each rule names the test that will witness it.

> [!WARNING]
> This page describes views published inside issue bodies. [ADR 0004](decisions/0004-views-live-in-a-generated-comment.md) replaced that on 2026-11-28: views are published to one designated comment per container. The markers, the write protocol and the trust section below are superseded, and the write protocol's claim to detect a concurrent human edit is wrong. The view inputs, digests, board classification and size rules still apply. This page has not yet been rewritten.

## Roles and scope

- **ROADMAP:** the container named by the `roadmap` input of the sync workflow (`owner/repo#N`). Discovery never picks it. Its children must be milestones.
- **Milestone:** a child of the ROADMAP. Its children must be tasks, or gates, which are ordinary tasks.
- **Task:** any issue the compiler admits. A task belongs to at most one milestone.
- Every other shape is refused with `view.topology` (see the table under *Failures*).
- Membership is `.children` only. No frontmatter field is added. Views never change the graph.

## Markers

A view is the text between one begin and one end marker in an issue body:

```text
<!-- taskalisk:view v1 begin kind=milestone-summary -->
...generated text...
<!-- taskalisk:view v1 end -->
```

- `v1` is the marker protocol. Parsing and the writer's boundary rules are fixed by it. The renderer's version lives inside the region, so renderer upgrades never change a marker.
- Kinds: `milestone-summary`, `milestone-board`, `milestone-graph`, `roadmap-table`. A body has at most one pair per kind.
- Marker lines inside a fenced code block are not markers.
- Refused: duplicate or unpaired markers, nested markers, an unknown kind, and an unknown protocol version.
- The first line inside each region is a machine-readable record: `<!-- taskalisk:meta renderer=1 digest=<sha256> profile=<version> -->`. Its digest is the full SHA-256; the visible footer shows the first 16 hex characters.
- A region whose `renderer` is newer than the binary's is refused. The sync job never downgrades it.

## What the writer may touch

The writer replaces the text between each marker pair and nothing else. Bytes outside the regions must be identical to the bytes the writer read, compared after normalising CRLF to LF. This invariant is tested with CRLF bodies, because web edits submit CRLF.

## View inputs and digest

A view's inputs are the values its text is rendered from, and nothing else:

1. Member identity and written order from `.children`.
2. For each member: its state (open or closed), its close reason (completed, not planned, or unknown), its status after rule S2, whether it is in the frontier (Q1), whether it is dispatchable (Q2), its estimate or a missing marker, and its display text.
3. For each external prerequisite a member names: its identity and state. External prerequisites are never counted as members.
4. For a `milestone-graph`, the dependency edges between members, each by identifier and state. Without them, two members that swap their prerequisite would produce the same digest, and the writer would leave a stale diagram published.
5. The profile version, the renderer version and the view kind.

```text
view_digest = SHA-256(canonical JSON of [kind, renderer_version, profile_version, inputs])
```

Rules:

- The digest covers no timestamp and no global compile hash. A membership-only change changes only the views it affects.
- Display text of an untrusted issue is replaced by its identifier. The digest uses the replacement, so untrusted text never enters the digest.
- The writer's own output is never an input. The compiler reads only the leading frontmatter block (`parse_frontmatter` matches at the start of the body), so a region cannot feed back into the compile. A test compiles a body with and without its regions and compares the results.

Witnesses:

| Change | Required result |
| --- | --- |
| A task moves between two milestones | Both milestones' views change; the planning result may not |
| A member closes as not planned | The completed count changes and the not-planned count changes |
| An unrelated issue changes | No view of an unaffected milestone changes |
| The sync writes a view | A second sync with no input change writes nothing |
| A prerequisite edge moves between two members, every other input unchanged | The graph view's digest changes, and its text changes |

## Board classification

Each member is assigned exactly one column. The first rule that applies wins.

| Priority | Condition | Column |
| --- | --- | --- |
| 1 | Closed, completed | Done |
| 2 | Closed, not planned | Not planned |
| 3 | Status `in-review` (S2: a linked pull request that is not a draft) | In review |
| 4 | Status `wip` (S2: linked pull requests, all drafts) or `in-progress` (`.status: active`) | Active |
| 5 | Status `parked` (`.status: parked`) | Parked |
| 6 | Status `blocked` (`.status: blocked`, or opaque) | Blocked |
| 7 | In the frontier (Q1) and dispatchable (Q2) | Ready |
| 8 | Open, not in the frontier | Waiting |
| — | Closed with an unknown close reason, or any other state | Finding; the view is not written |

The classification reads the compiler's status and readiness. It never inspects pull requests itself, so a task with draft and non-draft pull requests appears in one column, the one S2 chose.

A task with status `blocked` and no open prerequisites is in the frontier but not dispatchable. It appears in **Blocked**, not in **Ready**.

Summary arithmetic:

```text
members = done + not_planned + open
open = in_review + active + parked + blocked + ready + waiting
```

The summary's "blocked" count is the Blocked column. "Waiting" is reported separately, so no reader mistakes it for the Blocked count.

Within a column, members appear in `.children` written order.

## Estimates

- The total is the sum of `.size_hours` over open members that have one.
- The count of open members without an estimate is printed beside the total. The total is never presented as complete.
- External prerequisites never contribute to the total.

## Size and degradation

- GitHub text is limited to 65,536 characters. The writer budgets **60,000** for the whole body, with margin for the human text that is kept.
- Each region is capped at 24,000 characters.
- The budget is checked on the whole replacement body: the preserved human text, the markers, and every generated region together.
- When the budget is exceeded, the writer degrades the form in this order: graph, then table, then counts. A degraded view never truncates a graph mid-node. Dangling edges cannot occur because the graph is dropped whole.
- If the preserved human text alone leaves too little room, the target is refused. Human text is never trimmed to make space.
- The full, undegraded render goes into the job summary, and the body names it as the place to look.
- Boards with more than 20 items are wrapped in `<details>` with a summary line giving the item count.

## Board form

The board is a table in v1. It has the columns above, each cell a list of members. A Mermaid `kanban` block is a later view kind, `milestone-board-kanban`. It ships only after a live render on GitHub confirms it. The owner reports that GitHub renders Mermaid 12.1.0, which supports `kanban`; that is the report the live check verifies.

## Escaping

- Titles of trusted issues are escaped with the cell and code-span encoders (`_md_cell`, `_md_code`) for Markdown text.
- Mermaid labels use a separate encoder. The Markdown encoders are not a Mermaid encoding contract.
- The writer-owned metadata record (`<!-- taskalisk:meta … -->`, the first line of every region) is the one comment the writer generates inside a region. It is not a boundary marker, and the writer alone produces it.
- Display text, and any other interpolated content, must never contain `<!--` or `-->`. A test asserts both: the metadata record is present and exact, and no interpolated text carries a comment delimiter.
- The tool builds every link from owner, repository and number.

## Trust

- Untrusted issues and pull requests (`issue.untrusted`, `pull_request.untrusted`) show their identifier and a marker. Their titles never appear.
- An untrusted pull request does not set a status. Pull requests that are not admitted are not read for their draft flag (S2 and the admission rules), so an untrusted pull request cannot move a task to Active.
- Untrusted frontmatter cannot cause exit 2. It is a finding about that issue; the run's validity is decided by admitted issues only.
- The publishing identity is an explicit trust entry, as the threat model's C1 policy requires: `--trust github-actions[bot]`, scoped to the home repository, after the owner vets it. Without that entry a container edited by the sync job becomes untrusted on the next compile. A test performs the automated edit, recompiles, and checks admission and planning.
- **CRITICAL:** `github-actions[bot]` is the login of every workflow in the repository that writes with `GITHUB_TOKEN`. A trust entry for that login trusts all of them. The owner must choose between a rule that limits which workflows may write, and a dedicated GitHub App identity used by this job alone, trusted as `app/<name>` (decision 16). No entry is added until the owner decides.
- The writer never writes to an issue that is not admitted.

## Write protocol

**Bulk guard (CRITICAL, decision 30).** Before the first mutation, count the regions the run would change. If the count is more than five, the run writes nothing and fails with `view.bulk`. A manual dispatch may override the limit by an explicit input, and that input is recorded in the job summary. A run after a renderer-version change is a dry run until a person has reviewed its `view sync --check` output.

1. **Before the first mutation:** compile, render every target, and validate every payload (markers, versions, topology, budget). Record the intended text of each target.
2. **For each target:** re-read the body immediately before writing, splice the regions into that fresh body, and check the whole-body budget. Then update the body.
3. **Verify:** read the body back. Compare its bytes outside the regions with the bytes read in step 2 (CRLF-normalised), and its regions with the intended text.
4. **Record a per-target outcome:**

   | Outcome | Meaning |
   | --- | --- |
   | `unchanged` | The current region text already equals the intended text; nothing was written |
   | `written-and-verified` | Written, and the read-back matches |
   | `refused` | Validation failed before any write |
   | `conflict` | The read-back bytes outside the regions differ from those read in step 2 |
   | `failed` | The write was rejected |
   | `outcome-unknown` | The request timed out or its response was lost |

5. **On `conflict`:** do not restore any whole body. Write the preimage, the intended body and the observed body into the job summary as artifacts, record a warning, and continue. The next run regenerates the region. This keeps a human edit recoverable without an automatic second overwrite.
6. **On `outcome-unknown`:** observe the body again before retrying. Never retry a write blind.
7. **Partial publication:** a run can end with some targets written and others not. Each target's outcome is reported, and the run never claims atomicity.

The mutation step is the only step that writes. Rate limits are measured against the real API before the job is enabled; the fake `gh` is not evidence for production cost.

## Failures

| Finding | Effect |
| --- | --- |
| Invalid frontmatter, a cycle, or unresolved prerequisites | Fail the run; write nothing |
| Incomplete observation (`gh` or `git` failure) | Fail the run; write nothing |
| No root, or more than one root named | Fail the run |
| A milestone whose children include a container, or a task that is also in another milestone | Skip that milestone's views; report `milestone.mixed_children` or `milestone.multi_membership` |
| A child in another repository | Skip that container's views; report `view.cross_repo` |
| Duplicate, unpaired or nested markers | Skip that body; report `view.markers` |
| A region whose renderer is newer than the binary | Refuse that region; report `view.version` |
| An unknown kind or protocol version | Skip that marker; report `view.markers` |
| A task that is not in any milestone | Count it under "Unassigned" in the ROADMAP table; report `milestone.unassigned` as a warning |
| An untrusted member | Show its identifier only |

A failing view is reported, never silently absent. A stale view is the signal that something failed; the doctor reports `view.stale`.

## Triggers

| Event | Why it matters |
| --- | --- |
| `issues`: opened, edited, closed, reopened, transferred, deleted | Membership, state, body edits, identity |
| `pull_request`: opened, edited, reopened, ready for review, converted to draft, closed | Linked pull requests drive S2 status |
| `workflow_dispatch` | Manual reconciliation, and the hook for other writers |
| `schedule` (nightly) | Catches events that were not delivered; best effort, since scheduled runs can be delayed |

Labels do not trigger runs: S2 does not read labels. The workflow never uses `pull_request_target`. That trigger runs with the base repository's write permissions for events from forks, and this workflow needs neither a pull request's code nor its secrets. Base-repository events plus the same-repository guard give the same coverage without that exposure.

Issue edits made by other workflows with `GITHUB_TOKEN` do not start this workflow. Those writers must dispatch it or accept the nightly delay.

## Workflow

- Hosted as a reusable workflow in `flyingrobots/taskalisk`, called by full SHA from each consumer repository. A consumer's file is about ten lines.
- Inputs: the `roadmap` reference and the pinned Taskalisk revision.
- Permissions: `contents: read`, `issues: write`, `pull-requests: read`. Any permission not listed is `none` once a `permissions` block exists.
- Guard: the publishing job runs only when the event's pull request is from the same repository. Fork pull requests get a read token and no write path.
- Build: `cargo install --locked --git https://github.com/flyingrobots/taskalisk --rev <sha>`, with the toolchain from the pinned revision's `rust-toolchain.toml`, cached by revision and lockfile.
- Concurrency: `group: taskalisk-views-<repository>` with `cancel-in-progress: false`. GitHub then keeps one running run and one pending run; a newer pending run replaces the older one. That eviction is intended: every run recomputes the whole view set from current state, so the newest run supersedes the older one. `queue: max` is not used.
- Each run collects current state after it enters the concurrency group, so a superseded run never publishes stale input.
- The job summary carries the full renders, the per-target outcomes and any conflict artifacts. It links to a static page for the workflow's runs, not a per-run URL, so the body does not change on every run.

## Stopping and rollback

- To stop writes, disable the workflow or cancel its queued runs first. Removing markers stops future writes to that body only. A run already in progress can still write a body it read earlier, so stopping comes before marker removal.
- Removing markers leaves the generated text in place. A person deletes it, or `view remove` does so when it is built, under the same approval rules as `view init`.

## Doctor rules

The doctor is not built. Its rules are specified here, and they reuse the validators the sync job already runs.

| Code | Finding |
| --- | --- |
| `roadmap.none`, `roadmap.multiple` | The named root does not exist, or the hierarchy has more than one root |
| `roadmap.not_pinned` | The root is not pinned. GitHub documents a limit of three pinned issues per repository, so pinning is checked, not forced |
| `milestone.orphan` | A milestone is not a child of the root |
| `milestone.empty` | A milestone has no children |
| `milestone.multi_membership` | A task is a child of two milestones |
| `milestone.mixed_children` | A container has both task and container children |
| `milestone.unassigned` | A task under the root is in no milestone |
| `milestone.state_mismatch` | A milestone is open with every child closed, or closed with open children. Reported; never closed automatically |
| `view.stale` | A region's digest differs from the digest of its current inputs |
| `view.drifted` | A region's text differs from its recorded digest even though the inputs match, which means someone edited it |
| `view.markers` | Duplicate, unpaired or nested markers |
| `view.size` | A region or the body is at its budget |
| `view.version` | A region's renderer is newer than the binary's |
| `view.cross_repo` | A child is in another repository, which v1 does not support |
| `native.milestone_mismatch` | Deferred until a correspondence between a container and a native milestone is defined |

Stale, drifted and unverified are different states. A failed compile does not prove a view is wrong; it means the view's current correctness could not be established. The doctor reports the three states separately.

## Acceptance witnesses

Each witness is a test or a recorded live check, named when it is implemented.

- A membership change without a dependency change: affected views change, and the planning result is unchanged. Planning means the frontier, the ranking and the batch, not every receipt field, because a body edit can change observation provenance without changing a plan.
- A second sync with no input change writes nothing.
- An explicitly blocked task with no open prerequisites appears in Blocked, not Ready.
- A task with draft and non-draft linked pull requests appears in exactly one column.
- The publishing identity edits a container; the next compile admits it and the plan is unchanged.
- A human edits a body during a run: the outcome is `conflict`, the artifacts hold the preimage, and no whole body is restored.
- Several long regions with long human prose: the whole body stays within budget, or the target is refused with human text intact.
- A marker and renderer version change: the output is labelled with the renderer that produced it.
- A write succeeds but the response is lost: the outcome is `outcome-unknown` and the body is observed before any retry.
- One target writes and the next is refused: the run reports both outcomes.
- A pull request changes the sync code: the workflow still runs the pinned revision, not the pull request's code.
- Rate limits: a representative real run is measured for REST and GraphQL calls and elapsed time before the job is enabled.
- Mermaid: the constructs that Taskalisk emits, including titles with quotes, brackets and backticks, render on GitHub before the kanban kind is enabled.

## Open items

- The `issues: deleted` event and the exact semantics of `queue: max` are not yet checked against GitHub's current workflow reference; the implementation issue must check them before the workflow is written.
- Whether GitHub renders a bare `#123` list item as a title with a state icon is unverified. If it does, the board could list references and drop titles entirely; that is a spike, not a v1 decision.

