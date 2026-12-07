# Changelog

The Taskalisk skill's releases. Each output message schema
under `skills/taskalisk/schemas/` has its own version and moves only when that message changes. A
schema version under `Unreleased` is a draft and may change in place.

## Unreleased

From flyingrobots/taskalisk#254 on, new entries are written in each pull request body's `## Changelog` section, not here (`CONTRIBUTING.md`, Changelog entries). Nothing edits this file between releases: the release workflow writes the next release section from those sections.

- **The skill now uses the Rust CLI** (flyingrobots/taskalisk#32). Build from
  source. Git history retains the former compiler. The Rust tests use the
  same conformance corpus and saved compatibility results.

### Added

- **Container templates and the skill's guide to containers** (flyingrobots/taskalisk#287). The canonical issue templates now include `roadmap`, `milestone`, `release` and `workstream`, each a `.kind: container` with `.children` and no `.blocked_by`, opening with one line that says what it is and what it is not; the release template has a "Scheduled by" section. They are installed in `.github/ISSUE_TEMPLATE/`. `SKILL.md` gains "Containers: ROADMAP, milestones, releases and workstreams" (purpose and children of each, the template and title to file it from, one milestone per task, adding a new task to its milestone, closing a milestone, and previewing with `taskalisk views render`), and `WRITING-TASKS.md` says which container a split uses. The format gains no key: the template and title carry the container's kind. The release template's final frontmatter waits on flyingrobots/taskalisk#230 (flyingrobots/taskalisk#232).

- **ROADMAP and milestone view comments** (flyingrobots/taskalisk#277). `taskalisk views render --roadmap OWNER/REPO#N` compiles the same live plan as `taskalisk plan` and renders the generated comment of the named ROADMAP and of each of its milestones, as `docs/views.md` specifies: the first-line record with its view digest and text hash, the counts, the table board and the status-coloured Mermaid dependency graph. A ROADMAP that is not root, milestones, tasks renders nothing and reports why. Untrusted titles never appear. A comment over its budget degrades or is refused. The command makes no GitHub write. Results use the new `taskalisk.view` 1.0.0 schema. The compiler now records each closed node's close reason (`issue_dag_core::CloseReason`).

- **Empty Outcome warning** (flyingrobots/taskalisk#227). The new `taskalisk.outcome-empty` warns when a task's `## Outcome` section has no letter or digit outside code and HTML. A missing heading still draws only `taskalisk.outcome-missing`. The finding uses the draft schemas `taskalisk.finding` 1.4.0 in `plan` and `taskalisk.doctor.issue` 1.4.0 in `doctor`, on the lines that carry it.

- **Symbol joins in titles** (flyingrobots/taskalisk#226). `taskalisk.title-joins` also reports a title that joins two words with a standalone `&` or `+`. A symbol inside a word, such as `R&D` or `C++`, or touching a code span or inline markup, such as `**A**& B`, does not count. In `plan` output the finding uses the draft schema `taskalisk.finding` 1.3.0 and names the first joiner and its offset in `detail`. The other task-writing warnings stay at 1.2.0.

- **`--human` executor preflight names rejected pull requests and ignored settings** (flyingrobots/taskalisk#251). `taskalisk execute --dry-run --human` now prints a `Rejected pull request OWNER/REPO#N` line for each pull request the planner did not admit, and an `Ignored repository settings` line when the checkout holds `.taskalisk/settings.toml`. The JSON result is unchanged.

- **Deliberately held tasks** (flyingrobots/taskalisk#228). `taskalisk parked` compiles the same live plan as `taskalisk plan` and lists each open, trusted task held by `.status: parked`, `.status: blocked` or an `issue-dag/3` `.deferred` reason. Each task shows the reason exactly as decoded, its recoverable branches and linked pull requests, and whether open prerequisites also hold it. A parked home task with no branch and no linked pull request draws the new `taskalisk.parked-without-work` warning, which `taskalisk.doctor.issue` 1.3.0 also lists with the catalogue. The command makes no GitHub write. Results use the new `taskalisk.parked` 1.0.0 schema.

- **The compiled DAG as build artifacts on every plan** (flyingrobots/taskalisk#234). A plan that is `ok`, live or replayed, writes `dag.json`, `dag.md`, `dag.dot` and `manifest.json` beside its receipt in `.parley/receipts/<run>/`, where retention deletes them with it. `dag.json` (new schema `taskalisk.dag` 1.0.0) is the compiler's graph as data: nodes with their state, declared, reduced and completed edges, waves, frontier, critical path, and a `milestone` that is null until native milestones are observed. `dag.md` is the `--emit-mermaid` diagram and its legend; `dag.dot` draws the same graph for Graphviz; `manifest.json` (new schema `taskalisk.artifact_manifest` 1.0.0) lists each file's size and SHA-256 with the plan's `artifact_hash`. Each file gets a `taskalisk.artifact` 1.0.0 line, and `--human` prints the paths. Every command's successful `--human` run, not only `plan`'s, now ends with `run <id>; receipt at <path>`. A file that cannot be written is `artifact.unwritable`, exit 4. A plan that is not `ok` writes none.

- **The skills document the Parley output** (flyingrobots/taskalisk#229). `taskalisk` maps the run's lines, schemas and receipt, lists what to check before acting, and tells an agent to show the user the output. `taskalisk-execute` carries the same rule. A test fails when a declared result schema is missing from the skill.

- **Live destination checks for verified repository aliases** (flyingrobots/taskalisk#211). `plan --alias-settings FILE` plans from fresh GitHub identity under operator settings, and `edit --alias-settings FILE` applies one checked dependency edit at the verified destination. `plan --check-alias-destination ISSUE` rechecks repository identity, actor, effect scope and `main` branch rules between planning and use, and emits `taskalisk.repository_alias_destination` 1.0.0 with `launch_authorized: false`. A changed or unavailable identity or policy refuses with no write. Worker launch and resume remain unavailable through an alias.

- **Executor dry run** (flyingrobots/taskalisk#9). `taskalisk execute --dry-run --config-dir DIR` compiles the live plan, checks that main is green, reads the task lease inventory and reports the tasks it would start with the configured agent, plus the reason for each exclusion. It selects only trusted issues whose current body matches the digest the operator approved with `--approved-body OWNER/REPO#N=SHA256` (line endings normalised to LF); `--approve` without a digest selects nothing. It never adopts a pull request the planner did not admit, such as one from a fork. It refuses unless the operator settings configure the production sandbox and its GitHub App broker. It performs no GitHub writes and starts no agents. Results use the new `taskalisk.preflight` 1.0.0 schema.

- **Same-host task reservations** (flyingrobots/taskalisk#192). The Rust library reserves the canonical task key, its holds and its weighted meters in one Git Locks 0.9.0 transaction, keeps a durable per-task admission intent, and refuses resource sets split across authorities and holds under `task/`. An undefined meter or a Git Locks `transaction` refusal with exit 1 is a definitive refusal; with any other exit status, or after an exit 2 store error, the attempt stays unconfirmed. Verification of a held grant tolerates unrelated commits to the same store. CI runs the reservation tests against the SHA-256-verified 0.9.0 release. No CLI command uses the adapter yet. [Same-host task reservations](docs/topics/claims/README.md)

- **Replayable claim authority evidence** (flyingrobots/taskalisk#191). The Rust contract records exact scope, store, task and attempt identities, distinguishes unconfirmed mutations, and replays the decision offline.

- **Offline replay of verified repository aliases** (flyingrobots/taskalisk#210). Alias captures retain identity, inventory binding, ordering, and provenance. Replay reproduces plans and refusals without network reads. Alias plan summaries use schema 1.4.0.

- **Verified repository aliases preview** (flyingrobots/taskalisk#209). The internal planner accepts explicit GitHub identity evidence and resolves historical references while keeping baseline ordering for rank and batch ties.

- **Repository move diagnostics** (flyingrobots/taskalisk#208). Run `taskalisk doctor --repository-moves --repo OWNER/NAME` to capture GitHub repository IDs and compare them after a move. Supply `--bundle` to locate references from a captured graph. The report can identify continuity without changing the planner or issue bodies.

- **Batch lock arguments** (flyingrobots/taskalisk#6). Batch schema 1.1.0 adds `members[].lock_args` for Git Locks 0.9.0 atomic admission of resource-bearing tasks. A null projection asks the caller to resolve an unrepresentable claim before admission.

- **Version-four resource keys** (flyingrobots/taskalisk#151). `issue-dag-planning/4` admits all three published document formats. A version-four `.holds` key with a backtick fails `format.L5` and prevents roadmap rendering. The plan and doctor use versioned output schemas for the new format and finding.

- `taskalisk budget-plan` (flyingrobots/taskalisk#18) evaluates cumulative merge budgets offline, reports headroom, and flags unsafe merge orders and batches.

- **Mermaid fixture validation** (flyingrobots/taskalisk#152) runs in CI with a pinned CLI and Chrome build and names any failed diagrams.

- `taskalisk compare-plans` (flyingrobots/taskalisk#34) compares the dispatch frontier, ranking, resource conflicts and finding consequences for two profiles on one saved observation bundle.

- **The skill ZIP packages both `taskalisk` and `taskalisk-execute`**
  (flyingrobots/taskalisk#153). Each folder carries its own license, notice,
  and checksums. Install the Rust CLI from the same source revision.


- **Mermaid issue nodes** (flyingrobots/taskalisk#141) show longer titles clipped at word boundaries, distinct draft, active, and parked styles, and canonical GitHub issue links. The legend lists every class.

- **The ROADMAP block and a status-coloured Mermaid diagram in the Rust binary**
  (flyingrobots/taskalisk#68). `crates/taskalisk/src/views.rs` renders, without I/O, the
  Python's ROADMAP block (`--emit-roadmap`) and Mermaid flowchart, and a new flowchart that
  colours nodes by state and draws completed prerequisites with dashed borders and dotted edges.
  The current colours are listed in the `--emit-mermaid` legend. The binary's `--emit-roadmap`
  and `--emit-mermaid`, refused until now, write one `taskalisk.rendering` line after the other
  results for a plan that is `ok`, live or replayed; `--emit-mermaid` writes the coloured
  diagram, with the legend in the line's new optional `legend` field. The binary writes the
  line at a new schema version, `taskalisk.rendering` 1.1.0
  (`skills/taskalisk/schemas/taskalisk.rendering.v1.1.0.schema.json`): `legend` is new, and
  `format: "mermaid"` now means the coloured diagram. The 1.0.0 schema that release 2.0.0
  shipped is unchanged, and `tests/test_binary_schemas.py`
  now holds the digest of each schema that release named (decision 0002: a change after the
  first release is a new version, never an edit in place). `edit` refuses both flags (exit
  3): a view belongs to `plan`, and `edit --help` does not list the message. The block and
  the plain flowchart match the Python byte for byte on all 144 captured fixtures whose plan is
  `ok` in `tests/fixtures/render/views/python/`, and the block
  matches on the fake backlog of the binary's tests, but for three differences. The block names
  the Rust artifact hash where the two hashes differ. A Mermaid label also turns `{` and `}`
  into parentheses and drops control and bidirectional characters, so no title opens a Mermaid
  directive (threat model C5). A title in the block has each backtick escaped, so no title
  opens, closes or unbalances a code span and a resource key stays in its own (C5); in the
  Python's block, which is frozen, one backtick in a title takes the key beside it out of its
  code span. The binary's `--emit-mermaid` is not the Python's plain
  flowchart: it is the coloured diagram, whose node keys also differ. The
  coloured diagrams are golden files under `tests/fixtures/render/views/rust/`; a new capture
  variant, `golden-plan-rich--every-status`, has a node in each state, and its `--titles` twin
  holds hostile titles (HTML, Mermaid syntax, Markdown, line breaks, NUL, bidirectional
  controls, a title past the limit). `SKILL.md` documents the legend and how to post the
  diagram on a pinned container issue. Tests check that no view shows the title of an untrusted
  issue (C3). The Mermaid CLI check in CI is tracked separately by flyingrobots/taskalisk#152.

- **Edge edit reason removed** (flyingrobots/taskalisk#5). `edit --reason` is no longer accepted. The edge edit result uses schema 2.0.0, and the published 1.0.0 schema remains available for old receipts.

- **The Rust binary's `edit`: an edge edit checked before its write** (flyingrobots/taskalisk#1;
  supersedes the Python draft #19). `taskalisk edit --add-edge|--remove-edge "<parent>-><child>"`
  follows the vendored edge-edit contract (E1 to E10). `issue-dag-core` gains the
  forge write port `ForgeWrite` (`writer`, `replace_body`), the overlay `Proposed`, `check_edit`
  (the scope, the child's admission and task document, the rewrite, and the plan with the edit
  compiled in memory against the plan without it, the child seeded when `--root` does not reach
  it; a new cycle, found by reachability as E6a defines it, or a new violation, out-of-scope
  reference or unknown prerequisite refuses the edit), `writer_admitted` and `recheck`, the final
  reread. `issue-dag-gh` implements the port: `gh api user`, and one `gh api -X PATCH ... --input -`
  with the JSON body on standard input (`WriteFailure`, `gh.mutation_failed`). The binary asks for
  the writer only when the body changes, rereads the child through a fresh forge immediately before
  the one `PATCH`, never retries and never restores, and plans the validated proposal after the
  write. New error codes: `edge.cycle`, `edge.graph_invalid`, `edge.writer_untrusted` and
  `edge.conflict`, all exit 2, as the issue asks; the output contract reserves exit 1
  (`docs/topics/output/README.md`). The fake `gh` answers `gh api user`, records each
  `PATCH` in the edit history under the authenticated account, can apply another person's edit just
  before a given edit-history read (`edit_on_read`), and can lose a `PATCH`'s answer after applying
  it (`patch_lost`). The optimistic concurrency limit (E8) is stated in the skill, the output
  contract and the threat model (T13). The Python script is unchanged. `edit` refuses `--from-bundle`,
  `--from-record`, `--offline` and `--capture-bundle` (exit 3): an edit reads GitHub live. The fake
  can also fail a given edit-history read (`edit_on_read.fail`) or change an issue before a given
  REST read (`edit_on_get`), for the final reread's failures. After review: an edit is refused as
  incomplete only when the plan with the edit is incomplete (E6), so `--remove-edge` can remove a
  reference to an issue that does not exist; the first draft also refused when the plan without
  the edit was incomplete. The skill and the output contract now say that a run can write the
  edit and still exit 2 when the backlog already had an error, and that the `edge_edit` line with
  `changed: true`, not the exit status, shows that the body was written. After the second review:
  when the plan without the edit is incomplete, another error already in the backlog no longer
  refuses the removal, and a removal is never refused as `edge.cycle` (E6, E6a). The binary works
  out which errors of the plan with the edit are already there
  (`crates/issue-dag-core/src/edit/incomplete_baseline.rs`). An error it cannot show to be there,
  in practice the finding that a transferred `--root` receives about itself, is
  refused as `edge.graph_invalid` with `detail.compared: false`, a new variant
  `EditRefusal::Uncompared`. An applied edit whose stdout is lost exits 4 with no `edge_edit`
  line; the skill and the output contract now name that exception.

- **Live `doctor`** (flyingrobots/taskalisk#50). Run `taskalisk doctor` to diagnose the current
  GitHub repository. `--repo OWNER/NAME` selects a repository and `--root OWNER/REPO#N` seeds
  discovery from a specific issue. Failed GitHub reads exit 2 without a diagnostic summary.

- **`doctor --bundle`** (flyingrobots/taskalisk#49, part of #42). The Rust binary's
  `taskalisk doctor --bundle FILE` prints every finding of a recorded observation bundle, with no
  `gh` or `git` read (the bundle is planned through a recorded forge, as `plan --from-bundle`
  plans it): document and profile findings, the cause of an incomplete run (`profile.D11` to
  `D13`), body warnings (without the title check: a bundle holds no title), shape warnings, plan
  warnings and trust warnings, which nothing printed before. Two new draft message schemas,
  `taskalisk.doctor` (a summary: outcome, error and warning counts, `strict`, `ok`) and
  `taskalisk.doctor.issue` (one line per issue or pull request, then the plan, with its findings),
  in `skills/taskalisk/schemas/binary/`, the new home of schemas only the binary writes (decision
  D22; it folds into the top level at the cutover, #32),
  whose code enum a test holds equal to `CODES`. It exits 0 with no error finding, 1 with one, and
  2 when the bundle cannot be read, is not a bundle or is incomplete evidence; `--strict` counts a
  warning as an error (#47's acceptance item, moved here by coordinator decision D18). `--json` is
  accepted and is the default; `--human` prints each issue with its findings under it, GitHub text
  escaped. `Run::end_with` lets a run end with its own status: never 3, and 2 once an error was
  reported. Review fixes before the merge: the body recorded under a transferred reference is no
  longer judged, since the run never admitted it, so its warnings no longer appear under the new
  address or twice. The cause finding of an incomplete run named a reference only when exactly one
  slot of the bundle recorded its reason and cause; otherwise its `subject` was null, where it
  could have named a reference the run never read. flyingrobots/taskalisk#51 (below) replaced
  this rule. `taskalisk --help` lists `doctor` after `plan`. The docs say that `doctor`
  writes a receipt and that retention of 50 can delete a bundle kept under `.parley/receipts/`.

- **Why a reference lookup failed** (flyingrobots/taskalisk#51). When an issue lookup answers HTTP
  404, the `gh` adapter now looks up the owner (`users/<owner>`), then the repository
  (`repos/<owner>/<repo>`), and records the part not found beside the slot (bundle rule OB17):
  `owner` (D11), `repository` (D12) or `number` (D13). A private repository the token cannot see
  answers like a missing one, so it is recorded as `repository`. `GhForge::not_found` answers what
  was recorded, `observations()` and captured bundles carry it, and a replay reports it. The
  extra lookups run only after a 404, never for an issue that was found, and each owner and
  repository is looked up once per run, a failed lookup included. A follow-up that fails other
  than with 404 records no cause and a `gh.` failure (fail closed). The two follow-up lookups
  never put an owner that is not a GitHub login, or a repository named `.` or `..`, in a request
  path; the issue lookup's path is unchanged. In `issue-dag-core`, `Outcome::Incomplete::cause`
  is now an `Option<Cause>`: the `NotFound` part and the `reference` whose lookup recorded it.
  When several slots the run read record the same reason and cause, it is the least of those
  references. The public `Undecided::NotFound` now holds `(String, Cause)`, where it held
  `(String, NotFound)`. The binary's `issue.not_found`
  takes `detail.reference` from the cause rather than parsing the reason, and its problem text
  names the part not found; for `repository` it says that a private repository the token cannot
  see looks the same. The fake `gh`
  answers `users/<login>` and `repos/<owner>/<repo>`, with `private_repositories` and `fail_paths`.
  After the merge with `doctor --bundle` (#49) and `edit` (#1): `EditRefusal::Incomplete::cause` is
  an `Option<Cause>` too. An edit refused for a reference that `gh` cannot find is now
  `issue.not_found` with `detail.rule`, `detail.not_found` and `detail.reference`, where it was
  `gh.response_invalid` while the adapter recorded no cause. Its problem is the plan's text, so
  it carries the same sentence about a private repository. A child that answers 404 on the final
  reread is now `edge.conflict` with `detail.conflict: address`, where it was
  `gh.response_invalid`; nothing is written. The cause finding of `doctor` is now
  always about the cause's reference, which the run read. This replaces the rule in the `doctor`
  entry above, which named a reference only when exactly one slot recorded the reason and cause.
  The `taskalisk.doctor.issue` schema says so (still `1.0.0`, a draft). The finding's message for
  `profile.D12` now says that the owner has no repository of that name that the token can see,
  and that a private repository the token cannot see looks the same; the message for
  `profile.D13` says "that the token can see". The fake `gh`'s `edit_on_get` takes
  `"remove": true`: the issue is gone from that read on.

- **Trust findings** (flyingrobots/taskalisk#46). The admission policy now returns why it does not
  trust an actor alongside the decision: the login as recorded and the rule that decided
  (`Distrust`: `AD5.1` a deleted account, `AD2` outside the scope, `AD5.3` a bot, `AD5.6` an
  association, `AD5.7` a permission below `write` or none; `AD9` for a pull request whose head is
  not a branch of the home repository). A run keeps the reasons in `Graph` and `Discovered`
  (`untrusted_issue_reasons`, `untrusted_pull_request_reasons`), so an invalid run reports them
  too (decision D13). In the public `Discovered`, these reason maps replace the fields `untrusted`
  and `untrusted_pull_request_order` (their keys and numbers, in the same order), while `Graph` keeps both. `issue-dag-core`'s
  new `trust_findings` reports one warning per actor
  that failed: `taskalisk.untrusted-author`, `taskalisk.untrusted-editor` and
  `taskalisk.untrusted-pull-request`, catalogued in `CODES` and documented in
  `docs/topics/findings/README.md`. A `TrustFinding` carries its subject (a `TrustSubject`: an
  issue, or a pull request by repository and number as observed, so none is dropped for a number
  no reference can hold), the login and the rule, and never a title or a line of a body; tests check this with hostile body text and hostile titles.
  The Rust renderer writes the trust gate's message and reasons in `issue.untrusted` and
  `pull_request.untrusted` as the Python does, which closes the renderer's last gap: the parity
  tests and the Python fixture check allow no missing field, the binary's CLI tests validate every
  line with no exception (`tests/validate_lines.py` drops `--allow-render-gaps`), and the
  `artifact_hash` equals the Python's in 143 of the 173 cases. Two capture variants reach several
  untrusted editors of one body (with hostile text appended to it) and a stranger's pull request
  closing two issues.

- **Capture an observation bundle and replan from it offline** (flyingrobots/taskalisk#59). The
  Rust binary's `plan --capture-bundle` (off by default) writes the `issue-dag-observations/1`
  bundle a live plan was made from, and its retained `taskalisk-evaluation/1` record, to
  `.parley/receipts/<run>/bundle.json` and `evaluation.json`, beside the receipt, gitignored and
  retained with it, every declared secret redacted. `plan --from-bundle FILE` and
  `plan --from-record FILE` replan with no `gh` or `git` read (the record through
  `issue-dag-bundle::replay`, decision D14); `--offline` disables those reads, and without a
  recorded source exits 2 (`plan.reads_disabled`). A missing slot is `bundle.incomplete` (OB5),
  an unavailable one `observation.unavailable`; neither is read as empty. `issue-dag-bundle` gains
  `dump`, the inverse of `load`, which writes every corpus bundle back to the same JSON. A replayed
  node's title is `(title not recorded in the bundle)` and its URL null, because a bundle holds no
  display (OB12); the renderer now writes `url: null` for a shown issue whose URL is unknown
  rather than leaving the required member out. `tests/fixtures/bundles/` holds a bundle of
  flyingrobots/taskalisk and the result it planned to. See `docs/topics/output/README.md`, *The
  Rust binary*.

- **An invalid run reports what discovery read** (flyingrobots/taskalisk#44). Under decision D13 a
  run whose edges form a cycle or name an unknown prerequisite, which reports no graph (profile
  rule F3), still reports its containers, unmodeled, untrusted and opaque issues, untrusted pull
  requests and not-planned prerequisites: `issue-dag-core` gains `Discovered`, carried by
  `Outcome::Invalid::discovered` and given by `Graph::discovered`, and the Rust renderer lists
  them as the Python does. This closes the renderer's gap for such runs: the parity test no longer
  leaves their discovery findings out, and a cyclic run's `artifact_hash` now equals the Python's,
  in 87 of the 171 cases. Four capture variants reach a three-issue cycle beside an unmodeled
  issue, a cycle beside not-planned prerequisites read out of order, and an unknown prerequisite
  beside a stranger's pull request and beside untrusted issues. New core tests keep and break each
  cross-document rule (X1, X2, X3) and G4; a three-issue cycle gives each of its issues a G4
  finding (F5). The renderer's intended difference stays: with an unknown prerequisite and a cycle
  together, the 1.x document names no cyclic node.

- **Which part of a reference could not be found** (flyingrobots/taskalisk#126). The vendored
  issue-dag specification (flyingrobots/issue-dag#9) adds bundle rule OB17: an unavailable issue
  slot may record `not_found` (`owner`, `repository` or `number`) beside its free-text reason, and
  any other value or placement is refused. Profile rules D11 to D13 name the three causes; D10
  keeps the run incomplete whatever the cause, and a cause is no finding. `issue-dag-core` gains
  `NotFound`, `Observations::not_found`, `Forge::not_found` (default `None`) and
  `Outcome::Incomplete::cause`, reported under OB16 for the slot with the least reason (no cause
  first); its codes `profile.D11`, `profile.D12` and `profile.D13` are in `CODES` and
  `docs/topics/findings/README.md`. `issue-dag-bundle` reads and checks OB17. The corpus tooling
  validates OB17, allows `cause` only in normative cases, compares findings with repeats (CC8), and
  keeps one X3 per occurrence in the Python projection. #125's D10 test now pins the causes. A task
  that names the same unknown prerequisite twice gets one X3 finding (F5); the Python's one per
  occurrence is difference 27. 25 new graph cases; corpus digest
  `sha256:4f008167c292e543961fbdd3604bfc96267323e86ce52fa37c5ccccb22674ab3`. The `gh` adapter
  recorded no cause until flyingrobots/taskalisk#51 (above).

- **The Rust document core** (flyingrobots/taskalisk#27). A Cargo workspace at the repository root
  (Rust 1.100.0, pinned in `rust-toolchain.toml`) holds `crates/issue-dag-core`, a library with no
  I/O and no dependencies: a hand-written `issue-dag/2` carrier parser and validator, the typed
  record a valid document decodes to, and the `.blocked_by` rewrite of edge-edit rule E4, which
  changes that one line and keeps every other byte, CRLF line ends included. All 165 document cases
  of the vendored corpus pass; for each `--python` twin the crate matches the normative case.
  Pending their specification text: a key repeated under C7 is present but judged by no other rule,
  while the rest of the document is judged; a repeated `.dag` leaves the version unknown, so C7 is
  the document's only violation, as C4 and P3 stop judging; an invalid document reports no warnings.
  CI runs the job "Rust workspace": `cargo fmt`, `clippy -D warnings` and `cargo test`, all locked.

- **The Rust graph core** (flyingrobots/taskalisk#28). `issue-dag-core` now plans over recorded
  observations, still with no I/O: the run parameters and observation slots as domain values, the
  `Forge` and `LocalRepository` ports with a `RecordedForge` that answers from them, the admission
  policy `taskalisk/threat-model` (AD1 to AD10, CODEOWNERS parsed as AD7 states), and `plan`:
  rejection (I2, the policy name included), discovery and closure (D1 to D10), opaque, untrusted
  and unmodeled issues, the cross-document rules (X1 to X3), the graph (G1 to G5), status (S1,
  S2), readiness (Q1, Q2) and the outcome classes (F1 to F5) with findings labelled as F5 states.
  An unavailable observation makes the run incomplete, never empty; a slot that was never recorded
  is an error, not an outcome. A run's findings are the crate's one `Finding` type (#43's), which
  gains `concerns`, the reference a D3, D5, X2 or X3 finding is about; the rules of a run have
  stable codes in the same table (`profile.D3`, `profile.D4`, `profile.D5`, `profile.X2`,
  `profile.X3`, `profile.G4`, declared with `Rule` and `PROFILE_RULES`), all errors. Admission,
  input and outcome rules give no finding: they make a run incomplete or rejected. A new crate,
  `issue-dag-bundle`, reads an
  `issue-dag-observations/1` bundle into the core and rejects one that breaks OB1 to OB13, or that
  gives a JSON member twice. Cycles (G4) use Kahn's algorithm and the reduction (G5) descendant
  bit sets, so a 5,000-task chain or wide graph plans in under a second. All 179
  graph cases of the vendored corpus pass; for each `--python` twin the crate matches the
  normative case. Ranking and batch selection came next (flyingrobots/taskalisk#29, below).
  Choices the specification leaves open: an admitted pull request's draft flag is read only where
  S2 needs it, for an open node of the home repository the pull request closes (I5); an invalid
  run reports its graph unless a prerequisite is unknown (X3) or the edges form a cycle (G4); a
  bot's `app/` prefix and `[bot]` suffix are matched without regard to case; a bundle with an
  `observations` member the bundle rules do not define is rejected. A key repeated in an invalid
  document contributes nothing to its reading, as format rule C7 now rules
  (flyingrobots/taskalisk#104).

- **The gh adapter** (flyingrobots/taskalisk#56). A new crate, `crates/issue-dag-gh`, implements
  the core's `Forge` port by running `gh` (an argument vector, never a shell string; `gh` on `PATH`
  unless another program is configured). It makes the Python compiler's reads with its limits: the
  REST issue list (`--paginate`, 1,000 issues) and issue, the body edit history in GraphQL (a page
  that claims another without a cursor, a repeated cursor, or more than 1,000 pages is refused),
  `gh pr list` with closing references (`--limit 500`), the collaborator permission and the first
  CODEOWNERS file. It fails closed: a failed read, an answer in the wrong shape, or a list that
  fills its limit is a `GhError` with the Python's code (`gh.command_failed`,
  `gh.response_invalid`, `gh.list_limit_reached`), and its slot is answered unavailable, so the run
  is incomplete and exits 2, never planned from an empty answer. HTTP 404 means "none" only for a
  permission (not a collaborator) and a CODEOWNERS path; an issue that answers 404 is unavailable
  (D10). Each slot is read once, and what was read replays through `RecordedForge`. As in the
  Python, the body's edit history is read only after the author is trusted, so an issue a stranger
  wrote costs no further query (threat model C15): the `Forge` port gains `body(reference)`, which
  the planner calls only after admission, and an issue of the home listing is filled from the
  listing, never fetched again; `Issue` has no body, and `Observations` keeps the bodies
  read in their own map, `bodies`. The bundle format is unchanged: the loader reads an issue
  slot's nested `body` into that map, a bundle may leave out a body the run never reads (OB14),
  and a run that reads one not recorded finds it missing (OB5). An issue listed on two pages makes the listing unavailable
  (OB6), and an edit-history page without a boolean `hasNextPage` is refused. `gh` runs without
  `GH_FORCE_TTY`, `CLICOLOR_FORCE`, `GH_DEBUG` and `DEBUG`, and with `GH_PROMPT_DISABLED=1`,
  `NO_COLOR=1`, `GH_NO_UPDATE_NOTIFIER=1` and `GH_PAGER=cat`, which no configured variable
  overrides; text the server returns is left out of an error's reason. Unlike the Python, a pull
  request's head repository is not observed.

- **The git adapter** (flyingrobots/taskalisk#57). A new crate, `issue-dag-git`, implements the
  core's `LocalRepository` port by running `git` with argument lists, never a shell:
  `for-each-ref` with NUL-separated fields for local and remote-tracking branches (tip and
  subject, a subject that is not UTF-8 read leniently; `origin/HEAD` and other symbolic refs left
  out), `worktree list --porcelain -z` for
  worktrees (path, head, branch or detached or bare, locked, prunable, whether the directory
  exists), `status --porcelain -z` in each worktree for its dirty state, and `rev-list
  --left-right --count --end-of-options` for ahead/behind (an empty revision or base, or one
  holding `..`, is refused as `InvalidRevision` instead of being read as `HEAD` or a range). The
  port gains `branches`, `worktrees` and `ahead_behind`, with the value types `Branch`,
  `BranchScope`, `Worktree`, `Checkout` and `AheadBehind`, because the inventory reports them and
  the port held only local branch names.
  `GitRepository::open` takes the top level of a work tree (main or linked) and records its git
  directory and work tree (`rev-parse --absolute-git-dir --show-toplevel`); a subdirectory, a
  `.git` directory and a bare repository are refused. Every read runs against the recorded
  `--git-dir` and `--work-tree` and never discovers again, so a repository whose `.git` is gone
  fails instead of reading the repository above it; each worktree's `status` names that
  worktree's own `.git` the same way, after checking that it belongs to the opened repository (a
  worktree directory replaced by another repository fails as `ForeignWorktree`, and a linked
  worktree whose `.git` is another worktree's, as after two directories are swapped, fails as
  `MisplacedWorktree`; a locked worktree whose directory holds no `.git`, such as an unmounted
  volume, has `dirty` unknown); a submodule's or
  `--separate-git-dir` repository's main worktree, which git lists at its git directory, is read
  through the recorded work tree. It fails closed: each `read_*` method returns a `GitError`
  when `git` fails or answers in a shape it cannot read (an empty worktree listing included), for
  a caller that needs the kind of failure, and the port answers `Unavailable` with the error's
  text, never an empty list. It only reads: every call passes `--no-optional-locks` and turns off
  `core.fsmonitor` and `core.untrackedCache`, so `status` neither rewrites the index nor runs a
  configured monitor command (a clean filter the user configured can still run, with the trust of
  the user's own `git status`), and removes every inherited `GIT_*` variable (`GIT_DIR`,
  `GIT_CONFIG_*`, `GIT_CEILING_DIRECTORIES`, `GIT_NO_REPLACE_OBJECTS` and the rest), so a run
  inside a hook reads the repository it was given. A missing worktree directory is reported
  (`path_exists` false, `dirty` unknown), not dropped.

- **Ranking and batch selection in the Rust core** (flyingrobots/taskalisk#29). `issue-dag-core`
  gains `rank`, which scores every open node of a reported graph (K1 to K5: in-flight and parked
  terms from the S2 status, a trusted linked pull request included; descendants by bit set; depth;
  out-degree in the reduced graph), orders them with identifiers compared as text (K6), and gives
  the waves (K7) and the critical path through reduced predecessors (K8); and `select`, which
  builds the batch from the dispatchable ready set in rank order (B1 to B5). Keys are subtrees in
  one key space, looked up in an ordered index of held subtrees instead of a pairwise scan; a
  semaphore without a capacity counts as 1 and is reported for every node B5 considers, including
  one skipped for a key conflict. One decision function returns either admission or the skip
  reason (`holds conflict`, or `semaphore full` with the semaphores over capacity), so every
  reason comes from the predicate that made the decision. The corpus test now compares every
  member of CC6, the ready set in rank order: all 179 graph cases pass. A 5,000-node chain, fan or
  wide frontier ranks and selects in well under a second in a debug build. Choices the
  specification leaves open: a graph whose edges form a cycle has no ranking at all (a run never
  reports one); the critical path is empty when no node is open; `unknown_capacity` and each
  skip's semaphores are in ascending order.

- **The Rust plan renders to the skill's JSON lines** (flyingrobots/taskalisk#58). A new library
  crate, `crates/taskalisk`, whose `render` module turns the outcome of a `/2` run, ranked by
  `rank` and batched by `select`, into the `taskalisk.plan`, `frontier_node`, `batch`, `node`,
  `wave`, `edge` and `finding` messages in the contract's line order, without the writer's
  envelope; keys are sorted, so equal plans give identical bytes. It performs no I/O; the command
  line that writes the lines is #31. For it (decision D13) the core's `Node` now carries the
  record's `.type` and a valid `.size_hours`, and the admitted pull requests S2 reads (number and
  draft flag), and `Ranking` exposes each node's score terms (`Terms`, with their weights and
  points). An optional `Display` input supplies what only the adapters read: issue and pull request
  titles and URLs, recoverable branches, and the CODEOWNERS persons and teams. The plan line always
  carries `artifact_hash`: the SHA-256 (by the RustCrypto `sha2` crate, MIT or Apache-2.0) of the
  result document the renderer emits, in the 1.x shape, written as Python's `json.dumps` writes it,
  DEL, controls and astral characters included. It equals the Python's hash only where that
  document holds no intended difference and no gap; elsewhere it is a different, deterministic
  hash, a permanent exception recorded in `docs/topics/output/README.md`. On the 157 graph cases of
  the corpus where the Python and the specification agree, on one planned again with titles that
  hold control, Latin-1, astral and line-separator characters, and on nine variants that reach
  what no case does (an opaque issue a container and a task name, whose `referenced_by` lists
  both in the order read, from the core's new `Node.named_by`; containers, opaque and untrusted
  issues read out of sorted order, listed in the order read, from the core's new
  `Graph.visit_order`; not-planned prerequisites listed by task read, then in the task's
  `.blocked_by` order, from `Graph.not_planned_order`, two tasks naming them in opposite orders
  included; strangers' pull requests listed out of order, from
  `Graph.untrusted_pull_request_order`; and a run with both an unknown prerequisite and a cycle,
  which is `unresolved` as in 1.x, which checks prerequisites first; the core still reports its G4
  findings, and the output README records the omission as the renderer's intended difference;
  and unknown prerequisites listed by task, then as declared, from `Outcome::Invalid::unknown`),
  every line equals the Python's (`tests/capture_render_parity.py`), `artifact_hash` in 82 of the 167, once these gaps are
  removed, and the suite checks the list is exact: the trust gate's reasons in `issue.untrusted`
  and `pull_request.untrusted` (#46), and the discovery findings of a run whose graph is not
  reported, a cycle or an unknown prerequisite (#44). Every rendered line validates against its
  schema except for those fields. One difference is intended, not a gap: a frontmatter finding
  compares by `code` and `subject`, which the skill reads; its message is prose the schema does
  not fix, and the core writes fixed text, one line per rule. On a dense graph the renderer no longer
  scans per edge: redundant edges are looked up by key and reachability is a bit set per
  node, so a 400-node graph where every node blocks every later one renders in under a second in a
  release build, down from minutes. A new `perf_` test bounds it (`cargo test --release --
  --ignored perf_`), with a default-suite twin that checks the result.

- **Evaluation records and offline replay** (flyingrobots/taskalisk#30). `issue-dag-bundle` gains
  the evaluation record `taskalisk-evaluation/1`: the observation bundle a run planned from, held
  whole in an observation slot, the evaluator's name and version, and the result in the corpus's
  CC6 form, with the formats, the profile, the discovery scope (home, roots, read scope, trust
  policy) and the facts not observed (every unavailable slot, by its path in the bundle) beside
  them. A record is compact JSON with its members in ascending order. `evaluate` plans a bundle and
  records it; `unretained` records a run that kept no bundle, the hook for the binary's live `plan`
  (#31). `replay` takes no forge, so it plans only through `RecordedForge` over the retained bundle,
  and reports the result reproduced or differing, byte for byte, with the recorded and the replaying
  evaluator, so a difference shows whether the evaluator changed; when the bundle is not retained,
  is not a bundle, lacks a slot the run reads, or names a format or profile this evaluator does not
  implement, it reports replay unavailable and plans nothing. A record that contradicts its own
  bundle is refused. Every graph case of the corpus replays from its record to the same bytes. The
  CC6 projection moved from the corpus test into the crate (`outcome_json`), and that test uses it.

- **Repeated keys, warnings and refusal order in the specification** (flyingrobots/taskalisk#104).
  The vendored issue-dag specification now states the rulings the Rust core implements: no rule of
  sections 3 to 5 labels a repeated key, so labels never depend on line order, while its lines keep
  their C6 and C8 labels; a repeated `.dag` gives C7 as the document's only violation; V10 warns
  only on a document with no violation, X1 included; edge-edit rule E3a refuses an invalid document,
  then a non-task, then a self edge; CC5 sorts labels by their UTF-8 bytes and lets an invalid
  result hold `"warnings": []`. The corpus gains 17 normative cases and 12 `--python` twins
  (differences 4, 19, 20, 21 and 22), digest `sha256:7204de0f…`.

- **Profile and bundle gaps in the specification** (flyingrobots/taskalisk#110). The vendored
  issue-dag specification (flyingrobots/issue-dag#7) now states the rulings the Rust graph core
  follows: a pull request's draft flag is required only when S2 reads it (I4, I5); a key repeated
  under C7 contributes no reference to discovery (D8); the bot prefix `app/` and suffix `[bot]`
  match without regard to case (AD3, AD4); a bundle with a repeated JSON member or an unknown
  `observations` member is not a bundle (OB1, new OB15); `unknown_capacity` and `semaphores` are
  in ascending byte order (CC6). The corpus gains 8 normative graph cases and 2 `--python` twins
  (differences 23 and 24, both defects of the Python), digest `sha256:aed5aeaa…`. The Rust core
  passed every new case unchanged; `issue-dag-bundle` gains a test for OB15. The title of each
  `--python` twin is now its disagreement note, what the compiler does, rather than the normative
  claim it disagrees with.

- **Which lookup a run reports when several could not be made** (flyingrobots/taskalisk#117).
  The vendored issue-dag specification states the rule the Rust core follows (new bundle rule
  OB16): a run reads every slot the rules reach, reports a missing slot before an unavailable one,
  and reports the least of each kind (missing slots by their path from `observations`,
  unavailable ones by reason), so the order of the roots never changes the result. Corpus rule
  CC6 gains the outcome `unusable` with the `missing` slot, and the `unavailable` reason of an
  incomplete run in normative cases. The corpus gains 22 normative graph cases, `graph/ob16-*`,
  each in both orders of its roots, and 16 `--python` twins (differences 25 and 26, compatibility
  exceptions), digest `sha256:5d8d5e86…`. `issue-dag-core`: a `Missing` slot carries its path and
  is ordered by it, and every unavailable draft flag S2 reads is read, the least reason reported,
  instead of stopping at the first. `scripts/corpus/` replays a normative case or twin whose bundle
  lacks a slot as `unusable`, and still refuses any other case with a lacking slot; its bundle
  validator accepts an issue without a body (OB8, OB14) and a bundle without the home pull
  requests (OB5, OB15), as the Rust reader does. The evaluation-record test of #118 now also
  requires each `unusable` case to be refused for want of exactly its `missing` slot, and counts
  both kinds.

- **Document findings with stable codes** (flyingrobots/taskalisk#43). `issue-dag-core`
  judges a body with its issue's address, so rule X1 always applies, and returns findings: a stable
  code, a severity (error, or warning for the V10 advisory), the address as subject, and a message.
  A code is the rule's V12 label prefixed by the specification that states it: `format.C4` to
  `format.V10`, `version.P3` and `profile.X1`, tabled on `code` in the crate docs.
  Findings sort by subject, then code text. A message is fixed text that names keys and rules only,
  never a value or a line of the body; a body without a document has no findings.

- **Body warnings for a task** (flyingrobots/taskalisk#48). `issue-dag-core`'s `body_warnings`
  checks a valid task document's body against Taskalisk's writing convention
  (`skills/taskalisk/WRITING-TASKS.md`), not the format, so its codes carry the prefix `taskalisk.`:
  `taskalisk.outcome-missing`, `taskalisk.scope-missing` and `taskalisk.acceptance-missing` for a
  missing level-2 heading, matched exactly and case-sensitively outside code blocks and comments;
  `taskalisk.outcome-sentences` and `taskalisk.outcome-items` for an Outcome of more than one
  sentence or list item; `taskalisk.title-joins` for a title that joins two things with "and" or a
  semicolon. The title is an optional input, since the observation bundle records none; without
  it that check is skipped. Each is a warning with fixed text, tabled with the document codes and
  sorted the same way; a body filled minimally from each canonical template has none. A missing
  section's message names the exact heading it requires. `CODES` is the one public catalogue of
  every finding code with its severity, document codes, then profile codes, then body warnings;
  every family of findings registers there. The body is read as CommonMark renders it, parsed by
  `pulldown-cmark` (no default features, no extensions): headings may be ATX or setext, and
  code spans, code blocks and HTML, and real paragraph boundaries, are the parser's.
  `issue-dag-core` thus gains its first dependency: it still does no I/O, and depends only on
  `pulldown-cmark`, which supersedes "no dependencies" in the #27 entry above.

- **A reference page for the finding codes** (flyingrobots/taskalisk#60). `docs/topics/findings/README.md`
  has one entry per code of the catalogue `CODES`: the document codes, the planning profile's codes
  (`profile.D3` to `profile.G4`) and the six `taskalisk.*` body warnings, each with its severity,
  the rule or convention section it cites, an example, and what to do about it. `version.P3` gives
  separate advice for a retired version and for an unknown one. The test `finding_reference`
  enumerates the codes from `CODES`, so a code without an entry, or an entry for no code, fails it,
  as does a link or anchor on the page that does not resolve.
- **A finding's code is a catalogued `Code`** (flyingrobots/taskalisk#60). A finding's code is now
  an `issue_dag_core::Code` instead of a `&'static str`. A `Code` has no public constructor: the
  crate builds one only from an entry of `CODES`, so no emitter can give a finding a code that is
  in no catalogue. `Code::as_str`, its `Display` and its `Debug` give the unchanged code text, and
  codes order by it. `Code::severity` reads the catalogue, the one place each code's severity is
  defined, and every finding takes its severity from its code; `Code::all` lists the catalogue.
  `Finding`'s `code` and `severity` are no longer public fields: they are read with
  `Finding::code()` and `Finding::severity()` and cannot be assigned, so a finding's severity
  always matches its code. A caller that read `finding.code` as a string uses
  `finding.code().as_str()`, and one that read `finding.severity` uses `finding.severity()`.
- **A warning for a redundant edge** (flyingrobots/taskalisk#62). `issue-dag-core` gains a family
  of plan-shape warnings, `shape_warnings`, read from a plan's `Graph` and registered in `CODES`
  after the body warnings: Taskalisk's advisories from the skill's doctrine on graph health, which
  never make a run invalid. Its first code, `taskalisk.redundant-edge`, is given once per edge the
  transitive reduction removes (G5): the subject is the dependent, the finding concerns the
  prerequisite, and its detail is the node the edge is implied via: the first child of the
  prerequisite, in reference text order, that reaches the dependent, the Python compiler's
  `implied_via` for the same edge, `edge.redundant`. The descendant sets are built once, so the
  4,998 redundant edges of a 5,000-task chain whose every task is also blocked by its first take
  well under a second; a `perf_` test guards it, and the CI perf guard now expects 8.
- **A warning for an open task with no edges** (flyingrobots/taskalisk#47). `shape_warnings` gains
  `taskalisk.isolated-task`, given once per open node with no edge in or out, when the plan has at
  least two open nodes; a plan of a single task draws none. Edges are those between open nodes, as
  for the Python compiler's `isolated_open_nodes` metric. `ShapeFinding::detail` becomes an
  `Option<Detail>`: `None` for a warning that measures nothing beyond its finding.
- **A warning for a container with one child or none** (flyingrobots/taskalisk#63).
  `shape_warnings` gains `taskalisk.small-container`, given once per open container whose
  `.children` names fewer than two distinct issues. `Graph` gains `closed_containers`, the
  containers whose issue the run observed closed. `ShapeFinding::detail` becomes an
  `Option<Detail>`: `None` for a warning that measures nothing beyond its finding.
- **A warning when edge density is outside its band** (flyingrobots/taskalisk#61).
  `issue-dag-core` gains plan warnings, `plan_warnings`, read from a plan's `Graph`: advisories
  on a plan as a whole, from the skill's doctrine on graph health. A `PlanWarning` is not a
  `Finding`, since it concerns no single issue: it has a catalogued `Code` (registered in `CODES`
  after the shape warnings, listed in `PLAN_WARNINGS`), its code's severity, a fixed message and a
  `PlanDetail`. Its first code, `taskalisk.edge-density`, is given once when the plan has more than
  one open node and its density, `edge_density`, reduced edges over `n(n-1)/2` rounded to four
  places with ties to even (as Python's `round`, and now also the renderer's metric), is outside
  `DENSITY_BAND`, `0.01` to `0.50` inclusive; the detail gives the reduced edges, the open nodes,
  the density and the band. The Python compiler's `edge_density` and band are the same.
- **A warning for an open task with no estimate** (flyingrobots/taskalisk#64). `shape_warnings`
  gains `taskalisk.estimate-missing`, given once per open task with a document whose
  `Node::size_hours` (#114) is absent; closed tasks, opaque nodes and containers draw none. Its
  detail is `None`.

- **Why a reference could not be read, in part** (flyingrobots/taskalisk#45). The test
  `unreadable_references` pins the three causes today's observations tell apart: outside the read
  scope (`profile.D3`), a pull request (`profile.D4`, with `profile.X3` to each open task that
  writes it) and transferred (`profile.D5`). Each gives one finding with its code, and a D3 or D5
  reference written by two documents gives each one. The finding reference gains a section on
  them. Owner, repository and issue number not found are not told apart and get no code: bundle
  rule OB8 records a reference that resolves to no issue as one unavailable slot with a free-text
  reason, and profile rule D10 makes the run incomplete, with no findings. Telling them apart needs
  a change to the issue-dag specification first, which is flyingrobots/taskalisk#126.

- **A provenance check for the vendored Parley writer** (flyingrobots/taskalisk#77).
  `scripts/check_vendored_writer.py` fetches the writer from flyingrobots/parley at the pinned
  commit and requires it to equal the pin and the copy; CI runs it. The offline pin test proves
  only that copy and pin agree, and the output reference now says which check proves what.

- **The Rust binary plans a live backlog** (flyingrobots/taskalisk#31). `crates/taskalisk` gains a
  binary, `taskalisk`, with one command, `plan` (`taskalisk plan --repo <checkout>`, or the 1.x
  `--from-github`). It resolves the home repository with `gh repo view`, reads the branches through
  `issue-dag-git` and the backlog through `issue-dag-gh`, plans with the core, and writes the
  renderer's lines with the display input filled from the adapters (decision D13): issue titles and
  URLs, recoverable branches, and the CODEOWNERS persons and teams. It accepts `--repo`, `--root`,
  `--sem-capacity`, `--trust`, `--trust-owner`, `--trust-repo`, `--trust-codeowners`, `--human`
  and `--help`; every other flag of the Python's (`--emit-roadmap`, `--emit-mermaid`,
  `--since-last`, `--compare-relationships`, `--min-confidence`, `--milestone`, `--dry-run`,
  `--schema`, the edge flags) and the `edit`, `verify` and `inventory` commands are a startup
  failure, exit 3, never ignored. The Parley envelope is a Rust port of the vendored writer's, not
  a call to it: the bootstrap line, one sequence across stdout, stderr and the receipt,
  `.parley/receipts/<run>.jsonl` with the head, steps, a copy of every result and error, the
  declared input `github:issues` and `inv`, and `end`; the `gh` token variables redacted; sidecars;
  retention by count (50); `--human`. A failed `gh` or `git` read exits 2 with `parley.error` lines
  and no plan; a cycle, an unresolved prerequisite or invalid frontmatter exits 2 after the plan's
  lines; a sink failure exits 4. Every plan records its evaluation (`taskalisk-evaluation/1`, from
  `issue-dag-bundle`'s `unretained`) as a receipt step; the live bundle is not retained, so its
  replay is unavailable until #59. A declared secret's value is redacted from `resolved` too,
  before the head and `inv`, with its pointers in `redacted.resolved`. Where the Python writer
  relocates a receipt, the binary refuses to start (exit 3): `startup.secret_in_path` when the
  working directory's path holds a token's value, `startup.receipt_stageable` when a user's
  `.parley/.gitignore` has no line `*` or a negation that can re-include `receipts/`. An incomplete run whose not-found cause
  the core records (#133) reports `issue.not_found`, with the rule (`D11`, `D12` or `D13`), the
  cause and the reference in its `detail`. A plan the core makes while the gh
  adapter recorded a failed read exits 2 with the failures and no plan. Against
  `tests/fake_gh.py` its result lines equal the Python's on the same backlog but for one gap: an
  untrusted issue's or pull request's finding lacks the trust gate's reasons (#46), so those lines
  do not validate yet. A live run on this
  repository's backlog (`crates/taskalisk/tests/live.rs`, opt-in) gives the Python's outcome,
  frontier, batch and metrics, with no untrusted issue. `issue-dag-gh` now keeps each issue's title
  and URL from the answers it already has, and each open pull request's URL, now asked of
  `gh pr list` (`url` joins its `--json` fields), in `GhForge::shown`; the URL is shown only,
  never in `PullRequest`, so the bundle format and the corpus digest do not change. It runs `gh` in a given directory
  (`current_dir`), and resolves a directory's repository (`repository_of`). The skill still runs
  the Python.

### Changed

- **The issue templates, cut to one shape.** Every template in `skills/taskalisk/templates/issue/`
  now runs: frontmatter, the six shared sections (Outcome, Scope, Out of scope, Prerequisites,
  Safe intermediate state, Acceptance), Background, the type's own sections, Risks and a
  Definition of Done. Cut: the "You are the engineer" instruction block (an issue body is data,
  never instructions), the `# Type` heading, Why now, Stakeholders, Related Issues and the section
  numbering. Added for features, tasks and bugs: Contracts touched and Docs and changelog. The
  feature and task Definition of Done now asks only for what Acceptance and the merge gate do not
  already say: the evidence the pull request leaves, what closes the issue and what is filed
  instead, and any release, install or migration step. `.size_hours` is defined as focused hours
  by one implementer. `WRITING-TASKS.md`, the skill and `.github/ISSUE_TEMPLATE/` follow.
- **One crate per port adapter** (flyingrobots/taskalisk#57). Decision 0001, section 2, is amended:
  the git adapter is `issue-dag-git` (#57); the `gh` adapter is to be its own crate, `issue-dag-gh`
  (#56); the renderers and the command line go in the binary crate (#31); the in-memory
  `RecordedForge` is in the core. Section 8, item 4, now names the issue of each adapter (#56,
  #57) and of the command line and renderers (#31, #58).

### Fixed

- **Test fixtures no longer fail on Linux with "Text file busy"** (flyingrobots/taskalisk#289).
  Fixtures wrote each fake `git-locks`, `gh` or `git` script with `fs::write` and ran it while other test threads
  spawned processes. Linux refuses to run a file that any process holds open for writing, and a child forked by another
  thread during the write held it, so opening a Git Locks fixture store failed with `Unavailable`: 85 of 500 runs of
  `git_locks_reservations` in `rust:1.100.0-bookworm`, and every failure in an instrumented sample was `ExecutableFileBusy`.
  A short-lived `/bin/sh` now writes every fixture executable, so the test process never opens one. 500 runs: 0 failures.

- **`--human` escapes the bidirectional marks** (flyingrobots/taskalisk#265). U+200E (left-to-right mark), U+200F (right-to-left mark)
  and U+061C (Arabic letter mark) in issue titles and other GitHub text are now printed as `\u200e`, `\u200f` and `\u061c`,
  like the overrides and isolates `--human` already escaped. Contributed by @mir-ashiq.

- **`taskalisk parked` shows why a plan does not compile** (flyingrobots/taskalisk#228). On a backlog with invalid frontmatter or an unknown prerequisite it emitted only the summary errors, so `graph.unresolved_prerequisites` counted references it never named and `frontmatter.invalid` pointed at `frontmatter.violation` findings it never printed. It now emits the findings of the compiled graph (`render::lines`: for example `frontmatter.violation`, `prerequisite.unknown`, `issue.untrusted`, `container.excluded`, `graph.cyclic_node`), in JSON and `--human`, before the errors, but not the task-body lint warnings (`taskalisk.*-missing` and similar) that `plan` adds. `parked --help` declares every `taskalisk.finding` version `plan --help` does. The exit status stays 2 and the command still lists nothing.

- **Receipts no longer hold a declared token found in an input path** (flyingrobots/taskalisk#244).
  The receipt head scrubbed only `argv` and `resolved`. A value set in `GH_TOKEN`,
  `GITHUB_TOKEN`, `GH_ENTERPRISE_TOKEN` or `GITHUB_ENTERPRISE_TOKEN` that also appeared in an
  input path reached the head's `inputs` and `effects` and the `parley.receipt.inputs` line
  unchanged. The paths that could carry it were those read by `doctor --bundle`,
  `plan --from-bundle` and `--from-record`, `compare-plans --from-bundle`, `compare-repo-moves`
  (`--baseline`, `--candidate`, `--execution-scope`), `doctor --repository-moves
  --repository-baseline` and `plan --alias-settings`; `budget-plan` and `create` already refused
  such a path. Those fields are now scrubbed. In the head and `parley.receipt.inputs` the strings
  under `sha256`, `inv`, `tool`, `v`, `name`, `id`, `version`, `code`, `op` and `error` are kept
  as written, the same fields the vendored Parley writer keeps. The head's `redacted.inputs`
  lists the input indexes that were replaced, and each replaced effect gets a
  `parley.redaction` line. Declared values are now replaced longest first, so a token that
  contains another leaves no tail. Input digests do not change; `inv` now covers the redacted
  paths. A run with no declared token set writes the same receipt as before. Receipts written by
  earlier builds of `main` may hold a token in an input path or effect; check `.parley/receipts/`
  from those builds.

- **The release perf job checks every bound that exists** (flyingrobots/taskalisk#120). The job
  "Rust planning bounds (release)" required a minimum number of `perf_` tests to pass. The number
  was written into the workflow by hand: six, then eight. A new bound did not fail the job until
  someone raised the number, and until then losing any one bound passed unnoticed.
  It now lists the `perf_` tests, runs the ignored ones, and `scripts/check_perf_tests.py` fails
  unless every listed test passed. A test is its binary and its name. The script names each test
  that did not pass, and prints its count even when none did. A `perf_` test that loses its
  `#[ignore]` is listed but not run, so the job fails on it. A new offline test requires every test
  ignored as a wall-clock bound to be named `perf_`, and the reverse, so a bound renamed out of the
  filter fails the Python suite.

- **The gh adapter's tests no longer fail on Linux with "Text file busy"** (flyingrobots/taskalisk#122).
  Each forge test wrote its fake `gh` as a new executable file while other test threads spawned
  processes. Linux refuses to run a file that any process holds open for writing, and a child
  forked by another thread held it, so about 1 run in 25 failed (8 of 200 in
  `rust:1.100.0-bookworm`). The fake `gh` is now a symlink to `tests/fake_gh.py`, which is
  executable in git, so no test writes an executable. 200 runs: 0 failures.

- **Review findings on the Rust graph core** (flyingrobots/taskalisk#105, merged before its review
  finished). Each fix has a test that failed before it. The planner no longer stops at the first
  lookup it cannot make. It reads every slot the rules reach, so neither the order of the roots
  nor the order of discovery changes the result (D2), and a slot that was never recorded is never
  hidden behind an unavailable one (OB5). That holds for roots, for discovered prerequisites, for
  pull-request admission and for the editors of one body (AD8). When several lookups fail, a
  missing one is reported before an unavailable one, and the least of its kind is chosen. A
  transferred seed from the home listing that no document names gets no D5 finding: only a root
  keeps the finding itself (F5). `Admission::trusted` checks the read scope before the allowlist,
  so an allowlisted login is never trusted outside it (AD2). `Finding` compares, sorts and hashes
  by subject, code and concerned reference alone, so its message and severity are not part of its
  identity (F5). The bundle reader rejects a scope owner that is not a name of rule L1, such as one
  with a space or a non-ASCII letter. The planner parses each body once, and skips the reduction's
  n² descendant sets when no node has two children; test-only counters pin both. The 1 s bounds
  on large graphs, for planning and for ranking and selection (#29), left the default suite,
  which they made flaky under load, for an ignored `perf_` suite that the new CI job "Rust
  planning bounds (release)" runs.

- **The threat model no longer calls a failed trust check "untrusted"** (flyingrobots/taskalisk#101).
  Control C1 said a check that cannot be made is untrusted, and also that any trust lookup that
  cannot run exits 2. The second governs, as the compiler already does: a failed check fails the
  run and is never read as untrusted or trusted. The issue-dag admission policy (rule AD10) states
  the same. No behaviour changes.

- **An abbreviated or contradicting mode flag is a usage error** (flyingrobots/taskalisk#73).
  Every flag must be spelled in full: a prefix such as `--from` or `--verify` used to run
  `inventory` and exit 0. Under an explicit command, a mode flag naming another command
  (`inventory --from-github`, `verify … --from-github`) is refused. Both are startup failures,
  exit 3. Every documented spelling selects the same command as before. Compatibility: a call
  that relied on an undocumented abbreviation (`--min-conf`, `--from`) must spell the flag out.

- **A ROADMAP cell keeps a hostile title inert** (flyingrobots/taskalisk#75). The backslash is
  escaped first, every Unicode line break (CR, NEL, U+2028 and the rest) becomes a space, every
  other C0 or C1 control character (ESC included) and every bidirectional control is dropped, and
  a bare URL, a `www.` address, an email address or a mention gets a zero-width space so it does
  not link, whatever precedes it; a character reference such as `&#64;` stays text. A resource
  key is shown as written in its code span, no longer with doubled backslashes or `\[` escapes.
  A title that needs none of this renders byte-for-byte as before.

- **A repeated edit-history cursor ends the run** (flyingrobots/taskalisk#76). Reading an
  issue's body edit history, a page that repeats an earlier cursor, or a history past 1,000 pages
  of 100 edits, is `gh.response_invalid` (exit 2) instead of a loop without end.

- **A secret in a URL query string or fragment is redacted** (flyingrobots/taskalisk#78). The
  value of a query or fragment parameter named `token`, `access_token`, `key`, `secret`,
  `password`, `sig`, `signature`, `auth` or `code`, in any case, is replaced by `[redacted]` in
  `gh` and `git` text before it reaches a line or the receipt, as `user:secret@` already was.
  Other parameters, and the quotes, brackets or full stop around a URL, are kept.

- **A bad edge object in a `--verify-dag` spec is `dag_spec.invalid`** (flyingrobots/taskalisk#74).
  A `confidence` that is not a finite number (a string, a bool, null, NaN, an infinity), or an
  `isHard` that is not a boolean, is refused before any plan line. Before, it ended in
  `uncaught.exception`, sometimes after a `plan` line with `ok: true`, or compiled as if valid. An
  integer confidence beyond the float range is refused the same way, and a spec nested too deeply
  to parse is `dag_spec.unreadable`.

- **One `retryable` for every `gh.` and `git.` code** (flyingrobots/taskalisk#79). The
  `gh.response_invalid` remedy no longer says to rerun, since the code is not retryable;
  `SKILL.md` names both exceptions (`gh.list_limit_reached`, `gh.response_invalid`); the output
  reference gains the missing `root.invalid_reference` row. No flag, code or schema changes; the
  `gh.response_invalid` remedy text changed.

## 2.1.2 - 2026-11-24

### Changed

- **The vendored Parley writer is `parley_emit.py` 0.3.0** (flyingrobots/taskalisk#86), up from
  0.1.1, pinned by the digest on flyingrobots/parley's release `parley-emit-py-v0.3.0`. It
  implements Parley spec 0.2.1. What a caller of the skill can see:
  - a line in which a declared secret was replaced, and which no longer fits its schema, is
    withheld and the run ends with status 4 and a `redaction.schema_conflict` error; before, the
    line was published. The secrets Taskalisk declares are the `gh` token variables, and none of
    its messages carries one, so no ordinary run changes;
  - an incomplete receipt is kept for 24 hours before retention may delete it;
  - a `.parley/.gitignore` negation the writer cannot evaluate sends receipts to the state
    directory, with a `receipt.relocated` warning.
  No Taskalisk message, schema or exit status of its own changes. All fifteen of its schemas are
  ones the new writer can evaluate.

## 2.1.1 - 2026-11-24

### Added

- **A license: Apache-2.0** (flyingrobots/taskalisk#72). `LICENSE` and `NOTICE` at the root, and in
  the release archive as `taskalisk/LICENSE` and `taskalisk/NOTICE`. Earlier releases carried no
  license and so granted nothing. No behaviour or schema changes.

## 2.1.0 - 2026-11-23

### Added

- **Canonical issue templates** in `skills/taskalisk/templates/issue/`, one for each task `.type`,
  derived from Parley's and made project-neutral. Each opens with the frontmatter block and the six
  body sections `WRITING-TASKS.md` requires, in order. The skill says how to install them into a
  repository's `.github/ISSUE_TEMPLATE/`, and `tests/test_issue_templates.py` holds every template
  to the compiler's own frontmatter validator and to `WRITING-TASKS.md`'s section table.

## 2.0.0 - 2026-11-23

A breaking change to the output (flyingrobots/taskalisk#70). Running agents read the installed
copy's output, and the 1.x document is gone (decision 0002): update whatever parses it before
replacing an installed copy.

### Changed

- **Every line is JSON under a declared schema, written through Parley.** The single indented
  document is replaced by JSON Lines from the vendored Parley writer (spec 0.2): a bootstrap line,
  result lines, `parley.error` lines on stderr, and `end`. See `docs/topics/output/README.md`.
- **Exit statuses** follow Parley:

  | 1.x | 2.0 |
  | --- | --- |
  | 0 success | 0 |
  | 1 invalid frontmatter, cycle, unknown prerequisite, refused edit, unreadable DAG spec | 2, with a `parley.error` whose code says which (`frontmatter.invalid`, `graph.cycle`, `graph.unresolved_prerequisites`, `edge.*`, `dag_spec.*`) |
  | 1 bad edge syntax, self-edge; 2 a `--root` that is not `owner/repo#N` | 3, one `parley.startup.failed` line, no receipt: checked before the run starts |
  | 2 `gh` or `git` failure, truncation, trust lookup failure, root out of scope | 2, with codes `gh.*`, `git.*`, `root.*` (`retryable` true for a failed call) |
  | 2 argparse usage error, text on stderr | 3, one `parley.startup.failed` line |
  | traceback | 2, `uncaught.exception`; the traceback only in the receipt |

  New in 2.0: a missing or damaged schema file in an installed skill is a startup failure, exit 3,
  code `startup.declaration_unreadable`; a missing `scripts/parley_emit.py` is the one documented
  exception, Python's own import error and exit 1.

- **Where each 1.x field went:**

  | 1.x document | 2.0 lines |
  | --- | --- |
  | `ok`, `error` | `taskalisk.plan` `ok` and `error_codes`; the `parley.error` lines' `problem` |
  | `metrics`, `open_frontier_count` | `taskalisk.plan` `metrics`, `open_frontier_count` |
  | `open_frontier_ranked[]` | `taskalisk.frontier_node`, one per node, with `rank` and `score.terms`; ids in `taskalisk.plan` `frontier` |
  | `waves` | `taskalisk.wave` (ids per wave) and `taskalisk.node` (Wave 1 and later) |
  | `conflict_free_frontier_batch`, `batch_skipped`, `semaphores_with_unknown_capacity_treated_as_1` | `taskalisk.batch` `members`, `skipped`, `semaphores_with_unknown_capacity_treated_as_1`; ids in `taskalisk.plan` `batch` |
  | `edges[]` | `taskalisk.edge` |
  | `transitive_redundant_edges_removed[]` | `taskalisk.finding` `edge.redundant` |
  | `soft_or_low_confidence_edges[]` | `taskalisk.finding` `edge.soft_or_low_confidence` |
  | `unknown_dependencies[]`, `stale_merged_hints[]`, `cyclic_nodes[]` | findings `prerequisite.unknown`, `prerequisite.stale_merged_hint`, `graph.cyclic_node` |
  | `source.kind`, `schema`, `repository`, `roots`, `trust` | `taskalisk.plan` `source` |
  | `source.untrusted_issues[]` | finding `issue.untrusted` |
  | `source.untrusted_linked_prs[]` | finding `pull_request.untrusted` |
  | `source.unmodeled_open_issues[]` | finding `issue.unmodeled` |
  | `source.opaque_nodes[]` | finding `issue.opaque` |
  | `source.containers_excluded[]` | finding `container.excluded` |
  | `source.not_planned_parents[]` | finding `parent.not_planned` |
  | `frontmatter.violations`, `frontmatter.warnings` | findings `frontmatter.violation`, `frontmatter.warning` (`subject` is the issue); the count in `taskalisk.plan` `violating_issues` |
  | `relationship_drift` | `taskalisk.plan` `relationships.in_sync`; findings `relationship.only_in_frontmatter`, `relationship.only_in_github` |
  | `github_errors[]` | one `parley.error` each, `detail: {source, error, phase}` |
  | `mutation` | `taskalisk.edge_edit` |
  | `meta.artifact_hash` | `taskalisk.plan` `artifact_hash` (the same value) |
  | `--emit-roadmap`, `--emit-mermaid` text on stdout | `taskalisk.rendering` `text`; `--human` prints it as is |
  | inventory `worktrees`, `unmerged_branches`, `github.open_prs`, `github.open_issues`, `inventory_errors` | `taskalisk.inventory.summary`, `.worktree`, `.branch` (`scope`), `.pull_request`, `.issue`; `parley.error` |

- A failed `--compare-relationships` lookup no longer reports a drift computed from a partial
  read; the plan line's `relationships.in_sync` is null and the errors say why.
- `--emit-roadmap` with `--emit-mermaid`, and `--emit-mermaid` in inventory, are usage errors
  (1.x ignored one of them).
- A `--verify-dag` node whose `title`, `type`, `workstream`, `url`, `holds`, `meters` or
  `size_hours` has the wrong type is a `dag_spec.invalid` error (1.x crashed or printed it).
- Arguments, references included, are validated before the run starts (Parley spec 3.2): a bad
  edge, a self-edge or a malformed `--root` makes no `gh` call and leaves no receipt.

### Fixed

- A line break in an issue title no longer ends a Mermaid node label and starts a line of its own
  in the rendered diagram (threat model C5).

### Added

- Commands `plan`, `edit`, `verify` and `inventory`; the 1.x mode flags still select them.
- Fifteen message schemas at 1.0.0: `taskalisk.plan`, `taskalisk.frontier_node`, `taskalisk.node`,
  `taskalisk.wave`, `taskalisk.batch`, `taskalisk.edge`, `taskalisk.finding`, `taskalisk.edge_edit`,
  `taskalisk.rendering`, `taskalisk.frontier_change`, `taskalisk.inventory.summary`,
  `taskalisk.inventory.worktree`, `taskalisk.inventory.branch`,
  `taskalisk.inventory.pull_request`, `taskalisk.inventory.issue`.
- A frontier node states its score's terms (`in_flight`, `parked`, `descendants`,
  `critical_path_depth`, `out_degree`) with their weights.
- `--help` and `--schema` as JSON Lines; `--human` prints a ranked table and the findings.
- `--since-last`: the frontier's changes since the previous receipt of the same question.
- `edit --dry-run`: checks an edge edit and writes nothing.
- A receipt per run under `.parley/receipts/`, with a step for each lookup and trust decision,
  and issue bodies recorded as a declared input by id and digest only.
- `GH_TOKEN`, `GITHUB_TOKEN`, `GH_ENTERPRISE_TOKEN` and `GITHUB_ENTERPRISE_TOKEN` are declared
  secrets; a credential inside a URL in `gh` or `git` output is redacted.
- The vendored writer `scripts/parley_emit.py` is the released `parley_emit.py` 0.1.1
  (flyingrobots/parley tag `parley-emit-py-v0.1.1`), pinned by `scripts/parley_emit.pin.json`; it
  ships in the release and its `SHA256SUMS`. That version takes the command by position, ends its
  own flags at `--`, keeps receipts out of a checkout whose `.parley/.gitignore` re-includes them,
  and publishes schema documents unscrubbed.
- `verify` records a DAG file it could not read as an unread input under `dag_spec.unreadable`,
  with no `inv`; a file that was read but is not JSON is recorded by the bytes read.

## 1.0.0 - 2026-11-15

The first release: the skill as a self-contained ZIP with per-file checksums (#55).
