# Moriarty testimony — baker-street-pr-579-r1

This paper records the Moriarty inquiry for pull request taskalisk/taskalisk#579 at sealed head `3f120aa01839b50c6521d96328e35a1f3f8dc33e`. It does not issue a case decision, Repair Menu, probe-graduation decision, or decision check. The header asked for plain voice.

The scoped question was under what conditions the published default-branch read-scope implementation fails. The strongest attacks were working-tree authority, contents-API symlink following, fail-open parsing, replay refetch, and a command that still used a home-owner-only scope. Those attacks did not produce a widened live scope in the executed fixtures. Three confirmed findings remain: execute preview omits the required working-tree ignore report, execute preview hides a published-scope failure behind an unrelated completeness error, and execute dry-run appends a generic plan error after the correct published-scope error.

## 1. Header and execution basis

| Field | Value |
| --- | --- |
| Case ID | baker-street-pr-579-r1 |
| Role | Moriarty, initial inquiry |
| Timestamp | 2026-12-19T01:20:33-08:00 |
| Target | GitHub pull request taskalisk/taskalisk#579, head `3f120aa01839b50c6521d96328e35a1f3f8dc33e` |
| Requested decision | Whether that head is READY to merge as the implementation of issue taskalisk/taskalisk#576. This paper does not answer that question. |
| Review series | github:taskalisk/taskalisk/pull/579, round 1, prior_case NONE, review_basis FULL |
| Sealed base / merge-base | `48a191b17dee4b4fb6776e8e0ac4c11391aa8500` |
| Subject worktree | `~/git/taskalisk-wt-576-published-scope`, HEAD `3f120aa01839b50c6521d96328e35a1f3f8dc33e`, porcelain empty before and after probes |
| Dirty / untracked inputs | NONE at seal and at the post-probe check |
| Author overlap | The front office authored pull request 579. The pull request author is flyingrobots. Front-office conclusions were not used as evidence. |
| Phase | initial inquiry |
| Plain voice | true |
| Write directory | `$TMPDIR/…` |

_Table 1. Case identity and sealed basis. The worktree matched the sealed head and stayed unmodified._

Execution used a scratch export of tracked files at the sealed head under `$TMPDIR/…`. The release binary was built there. Product probes ran only from that scratch binary, with `tests/fake_gh.py` or a recorded patch of that fake (`evidence/fake_gh_probe.py`) placed first on `PATH`. Probe processes unset `GH_TOKEN`, `GITHUB_TOKEN`, `GH_ENTERPRISE_TOKEN`, and `GITHUB_ENTERPRISE_TOKEN`. Each product command had a 60-second timeout. Temporary fixture directories were created under the host temp directory and removed by the harness after each probe. The subject worktree was treated as read-only. A scratch copy is not a sandbox.

Network policy: GitHub metadata reads were authorized. This inquiry saved one earlier metadata observation of `main` at `evidence/github-main-metadata.json`. Product probes stayed offline against the fake `gh`. Live planning against production repositories was not run. Credentials were not inspected.

Commands run from the scratch copy:

- `cargo test --offline --locked -p taskalisk --lib published_scope`
- `cargo test --offline --locked -p taskalisk --test published_scope`
- `python3.13 $TMPDIR/…`
- `python3.13 $TMPDIR/…`

What I read: the Moriarty packet, including the stateful code review reference; the named snapshots and GitHub JSON; the sealed worktree files for the changed loader, callers, tests, RFC-0020, ADR-0020, threat model C2 and C6, README, skill doctrine, findings remedies, output documentation, and `.taskalisk/scope.toml`. I did not read sibling packets, sibling testimony, or front-office notes. I already knew Baker Street record vocabulary from the packet itself. I did not know sibling conclusions.

## 2. Evidence manifest

| ID | Locator | Saved path | Digest | Bytes |
| --- | --- | --- | --- | --- |
| E-packet | `$TMPDIR/…` | same | sha256:72028228fb24f680c63dbc34e1afed0586b968cdff5847ddefc64eab86619d17 | 51317 |
| E-seal | seal identity | `$TMPDIR/…` | sha256:545f74a0bb53f03de5cd03d5c2e43c6cccaee377bf35d604cf9fe91eb6c2c6ac | 3050 |
| E-diff | base to head | `$TMPDIR/…` | sha256:dab173e971d01af472d3809140d297a19471a8fe074af0f5f0b6fb52f3f78c45 | 83759 |
| E-pr-body | PR 579 body snapshot | `$TMPDIR/…` | sha256:c1f3d5edf95f3db54109c5244f22329a9f452263442fcc6ae489d56a7fba9638 | 1473 |
| E-pr | PR 579 JSON | `$TMPDIR/…` | sha256:b573e1846db81a134b451203074ee445f022e11f056672890b698f6dbf18e1aa | 3260 |
| E-576 | issue 576 JSON | `$TMPDIR/…` | sha256:f29a8025a82a093d9a5bc2d770a4b4e811296ff04117470bde9f469edcb47d9a | 3557 |
| E-575 | issue 575 JSON | `$TMPDIR/…` | sha256:9bf767e50ab609cf636e74e4490068cad526656ab2426fb906e5a1d4b540d22f | 154 |
| E-meta | repo meta JSON | `$TMPDIR/…` | sha256:4c5b9fd8345480176d2247253dd002100b7e55c2e98266b796c50900126c7ab0 | 76 |
| E-main | GitHub metadata of main | `moriarty/evidence/github-main-metadata.json` | sha256:a9fc8f74235b28a64f23020048a9ebd94dc7bc2c556e0609146093d6530780a8 | 503 |
| E-probes | per-probe `result.json` hashes | `moriarty/evidence/probe-result-hashes.json` | see that file | N/A |
| E-first | first harness results | `moriarty/evidence/probe-results.json` | sha256:8f85edcd5e1d884ba4aa1b0c4aee98b0c1abfe147e6a987dd2636bf085e03d82 | 6337 |
| E-remaining | remaining harness results | `moriarty/evidence/remaining-probe-results.json` | sha256:554e5f5555d86b1089382cc8ebab89d70430cdb50090bf96045acd3b06cadfe7 | 3576 |
| E-tests | published_scope integration | `moriarty/evidence/cargo-test-published-scope.stdout` | sha256:8aa3ea1dc74040fc731dbe20a02edb2c9ad4e199584e60564fd432506028fef3 | 1073 |

_Table 2. Material evidence identities. Repository citations below use `repo:path#Lstart-Lend@3f120aa01839b50c6521d96328e35a1f3f8dc33e`._

Runtime observed on this host: rustc 1.100.1, cargo 1.100.1, Python 3.13.15. Scratch `published_scope.rs` SHA-256 `c5b74705d5fd0d3ac23b40ec05075caf72cd0bdaac38655e327e548f1308a6ae`. Worktree blob IDs matched the seal for `published_scope.rs` (`30a439f9b2d7b31852a911554d3667f55fc69e25`), `published_scope.rs` tests (`27f0f73a03feb1009e94c077513aecf8b9656b1f`), `tests/fake_gh.py` (`41da31ac0e1652f8026a8362df1ddca6bf82352a`), and `.taskalisk/scope.toml` (`7ef4343741910b04040064b445d7316d659bdb9b`).

Issue 575 snapshot is sparse: number, state CLOSED, title, and URL only. RFC-0020 and ADR-0020 were read from the sealed worktree, as the packet allows.

## 3. Claims

### M-C-1

- Proposition: A live compile at this head loads `.taskalisk/scope.toml` only as a regular-file blob from GitHub at the home default-branch commit, using git trees and blobs rather than the contents API.
- Asserting source: issue 576 acceptance; RFC-0020 R-001; PR body.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:crates/taskalisk/src/published_scope.rs#L111-L148@3f120aa01839b50c6521d96328e35a1f3f8dc33e`; M-A-1 log contains `/git/trees/` and `/git/blobs/` and does not contain `/contents/` for the scope path; receipt digest `sha256:6baba20efd7cd3e55ceb1af965e5a7cf0601e493de3bc2f635aec942f8591a5a` of the fixture bytes.
- Reasoning: The loader pins the commit, walks the commit tree, accepts only modes `100644` and `100755`, and reads the blob with `Accept: application/vnd.github.raw`. The control probe admitted `other/lib` and recorded that path.
- Limits: Fake `gh` and one fixture commit. Live GitHub tree and blob responses were not executed.

### M-C-2

- Proposition: A confirmed missing published file keeps the home owner plus CLI flags.
- Asserting source: issue 576 acceptance; RFC-0020 R-002.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-18 admitted `other/lib` with `--trust-repo` and no published file; shipped test `a_missing_published_file_keeps_the_home_owner_and_cli_flags` passed in M-A-45.
- Limits: One home repository fixture.

### M-C-3

- Proposition: An invalid, oversized, non-UTF-8, symlink, directory, submodule, truncated-tree, or unreadable published path fails the live plan closed before foreign issues are listed.
- Asserting source: issue 576 acceptance; RFC-0020 R-001 and R-003; threat model C2.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: M-A-5 through M-A-12, M-A-13, M-A-14, M-A-15, M-A-16; shipped tests for symlink, directory, submodule, oversized, and non-UTF-8 passed in M-A-45.
- Limits: Plan was the command under test for those parser cases. Preview and dry-run fail-closed behavior is assessed separately in M-C-16 and M-C-17.

### M-C-4

- Proposition: A working-tree copy of `.taskalisk/scope.toml` is never parsed as authority.
- Asserting source: issue 576 acceptance; RFC-0020 R-004.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-2 kept published `other/lib` and refused checkout `evil/repo`; M-A-3 did not widen from a checkout copy alone; M-A-31 previewed published `other/lib#2` despite a checkout copy naming `evil/repo`; M-A-42 ignored a working-tree symlink copy.
- Limits: Fixtures used one checkout path. Authority, not reporting, is the proposition here.

### M-C-5

- Proposition: Plan and doctor use the same admitted published scope.
- Asserting source: issue 576 acceptance.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: shipped test `plan_and_doctor_admit_the_same_published_scope` passed in M-A-45; M-A-20 doctor from the checkout fetched `other/lib#2` and recorded the same published commit and digest as the plan control.
- Limits: Doctor still rejects plan-style `--trust-repo` on a live diagnosis (M-A-37), which RFC-0020 states as remaining doctor flag behavior.

### M-C-6

- Proposition: This repository's published list on the sealed head names only `flyingrobots/baker-street` in `repositories` and leaves `owners` empty.
- Asserting source: issue 576 acceptance; RFC-0020 R-011.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:.taskalisk/scope.toml#L1-L3@3f120aa01839b50c6521d96328e35a1f3f8dc33e`.
- Limits: The file is present on the feature head. It is not present on `main` at the metadata read (`evidence/github-main-metadata.json`, HTTP 404).

### M-C-7

- Proposition: After the published file is on the default branch, `taskalisk plan --repo .` can compile this backlog.
- Asserting source: issue 576 acceptance and definition of done; packet acceptance criteria.
- Assessment: PLANNED
- Basis: SOURCE, REPORTED
- Evidence: head contains the published file; `main` metadata still returns 404 for `.taskalisk` and `.taskalisk/scope.toml`; PR test plan leaves the post-merge live plan unchecked.
- Reasoning: The loader reads the default branch, so a feature-branch checkout cannot complete that live plan. The head leaves the file in the tree that a merge would publish.
- Limits: No live plan of this repository was run.

### M-C-8

- Proposition: C1 author trust still runs after a published repository is admitted.
- Asserting source: RFC-0020 R-007; issue 576 known failure mode.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-36; shipped tests `an_untrusted_author_inside_an_admitted_repository_is_not_a_node` and `an_owner_of_an_admitted_repository_stays_trusted` passed in M-A-45.
- Limits: One untrusted association `NONE` and author `stranger`.

### M-C-9

- Proposition: Offline replay uses the recorded published scope and does not refetch it.
- Asserting source: RFC-0020 R-009.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-4 replayed a captured bundle after the published file became invalid, kept `other/lib`, and made no `gh` calls; a later live plan then failed with `scope.published_invalid`.
- Limits: Bundle replay only, not `--from-record`.

### M-C-10

- Proposition: Every live run reports when a working-tree `.taskalisk/scope.toml` exists and was ignored.
- Asserting source: RFC-0020 R-012.
- Assessment: REFUTED
- Basis: EXECUTED, SOURCE
- Evidence: M-A-32; `repo:crates/taskalisk/src/preflight/preview.rs#L50-L56@3f120aa01839b50c6521d96328e35a1f3f8dc33e` loads the published scope and never reads `ignored_working_tree`.
- Reasoning: Plan, doctor from the checkout, named-repo plan from the checkout, and execute dry-run reported the ignore. Preview succeeded and wrote a receipt with no ignore step.
- Limits: Preview is the observed miss. Other commands that do not call `live_parameters` were not exhaustively enumerated beyond the in-scope callers.

### M-C-11

- Proposition: This head updates FAQ remedies for published read scope.
- Asserting source: issue 576 scope and docs list.
- Assessment: PLANNED
- Basis: SOURCE
- Evidence: `docs/FAQ.md` is absent on the sealed head and on base `48a191b17dee4b4fb6776e8e0ac4c11391aa8500`; RFC-0020 states that FAQ remedies wait until that page is on the default branch; the PR body repeats that disclosure.
- Limits: FAQ checkout `~/git/taskalisk` and pull request 574 are excluded.

### M-C-12

- Proposition: Plan, doctor, edit, parked, views, audit, and execute preflight share the published loader.
- Asserting source: issue 576 scope; RFC-0020 R-006.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `live_parameters` in `repo:crates/taskalisk/src/cli.rs#L1652-L1717@3f120aa01839b50c6521d96328e35a1f3f8dc33e` is called from plan, doctor, edit, parked, views, audit, and execute preflight. Preview calls `published_scope::load` directly. M-A-22 through M-A-25 observed git tree reads. M-A-26 previewed a published foreign issue. M-A-39 compiled far enough to record a successful live plan before failing later on `preflight.main`.
- Limits: Audit, edit, and views fixtures did not complete their later command work. Those attempts establish loader wiring, not full command success.

### M-C-13

- Proposition: Operator settings do not grant read scope, and R-013 is not shipped.
- Asserting source: RFC-0020 R-013; ADR-0020.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: operator `SettingsFile` has no repositories grant (`repo:crates/taskalisk/src/runner/settings.rs#L205-L213@3f120aa01839b50c6521d96328e35a1f3f8dc33e`); M-A-43 added a `repositories` key and dry-run failed `preflight.settings` without reading `other/lib`.
- Limits: The extra key made the settings file invalid. That is sufficient to show the key is not an admitted grant.

### M-C-14

- Proposition: Checkout and default-branch `.taskalisk/settings.toml` do not grant read scope.
- Asserting source: RFC-0020 R-005.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-17; shipped test `a_default_branch_settings_file_does_not_grant_read_scope` passed in M-A-45.
- Limits: Plan command only for the default-branch settings fixture.

### M-C-15

- Proposition: Live receipts name the default-branch commit, published presence and digest, and admitted owners and repositories by source.
- Asserting source: RFC-0020 R-008.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-1 and M-A-30 receipts contain `published_repositories`, `flag_repositories`, commit, and digest.
- Limits: Preview receipts do not carry those published-scope steps. Preview is not listed in R-008's receipt-and-capture sentence as a capture producer; R-012 still applies to a run.

### M-C-16

- Proposition: Execute preview fails closed on an invalid published file.
- Asserting source: RFC-0020 R-003 and R-006.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-28 exited 2 and wrote no `body_preview` line.
- Limits: The error code and problem text are wrong; see M-F-2. Fail-closed admission is the proposition here.

### M-C-17

- Proposition: Execute dry-run fails closed on an invalid published file.
- Asserting source: RFC-0020 R-003 and R-006.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: M-A-40 exited 2, listed no issues, and reported `scope.published_invalid`.
- Limits: A second error, `preflight.plan`, followed; see M-F-3.

## 4. Attempts

Each executed product probe used the scratch release binary, cwd and args recorded in that probe's `result.json`, fake `gh`, a 60-second timeout, and cleanup of the fixture directory. Outcomes below are the current assessments. Where the harness JSON still carries an older outcome, the correction is in section 6.

### M-A-1 published-admits-and-pins-trees

- Hypothesis: A valid published list is not loaded from git trees at the default-branch commit, or the contents API is used.
- Attacked contract: RFC-0020 R-001.
- Method: `plan --repo <fixture>` with published `other/lib`. Oracle: exit 0, foreign admitted, trees used, receipt commit and digest.
- Outcome: NOT_REPRODUCED
- Findings: none
- Artifacts: `evidence/probes/published-admits-and-pins-trees/`
- Sequence: live plan with a valid published file. Asserted property: published admission through trees/blobs. Witness: result log and receipt. Untested boundary: live GitHub.

### M-A-2 working-tree-cannot-override-published

- Hypothesis: A checkout allowlist becomes authority.
- Attacked contract: R-004, R-012.
- Method: checkout file naming `evil/repo` while the published file names `other/lib`.
- Outcome: NOT_REPRODUCED
- Artifacts: `evidence/probes/working-tree-cannot-override-published/`
- Sequence: plan from the fixture checkout. Property: published grant kept, ignore reported. Untested boundary: dirty index versus committed checkout file; both are working-tree bytes.

### M-A-3 working-tree-alone-does-not-widen

- Hypothesis: A checkout copy widens scope when the default branch has no file.
- Attacked contract: R-002, R-004.
- Outcome: NOT_REPRODUCED
- Artifacts: `evidence/probes/working-tree-alone-does-not-widen/`
- Limits: the home issue had no foreign reference, so the oracle was non-admission rather than an out-of-scope finding. M-A-35 covers the foreign-reference case.

### M-A-4 replay-survives-later-invalid-published-file

- Hypothesis: Replay refetches or drops a saved published grant after a newer invalid file; a later live run must fail closed.
- Attacked contract: R-009; saved-evidence rule.
- Outcome: NOT_REPRODUCED
- Artifacts: `evidence/probes/replay-survives-later-invalid-published-file/` and `...-live-after/`
- Sequence: capture, mutate published file to version 2, replay offline, then live plan. Property: saved positive evidence survives a newer refusal; the live path still fails closed. Untested boundary: `--from-record`.

### M-A-5 to M-A-12 parser cases

- Hypothesis: missing keys, string version, BOM, duplicate key, owners grant, empty file, and 16 KiB padding are mishandled.
- Attacked contract: R-003, R-014.
- Outcomes: missing keys, string version, duplicate key, and empty file NOT_REPRODUCED as fail-closed. Owners grant NOT_REPRODUCED as admitted. BOM NOT_REPRODUCED; the file was accepted and admitted `other/lib`. `parser-size-exactly-16kib` INCONCLUSIVE because hash padding after a valid document is invalid TOML.
- Artifacts: `evidence/probes/parser-*`
- Limits: BOM acceptance is compatible with UTF-8 decoding; the contract requires rejection of non-UTF-8, not of a BOM.

### M-A-13 parser-size-exactly-16kib-valid

- Hypothesis: A valid 16 KiB file is rejected, or a larger file is accepted.
- Outcome: NOT_REPRODUCED. Exactly 16384 bytes of valid TOML was admitted.
- Artifacts: `evidence/probes/parser-size-exactly-16kib-valid/`
- Limits: 16 KiB plus one byte is covered by the shipped oversized test, not by this probe.

### M-A-14 truncated-tree-fails-closed

- Hypothesis: A truncated tree listing is treated as a missing file.
- Outcome: NOT_REPRODUCED. Exit 2, `scope.published_unreadable`, no issue listing.
- Artifacts: `evidence/probes/truncated-tree-fails-closed/`
- Limits: used the patched fake that can emit `truncated: true`.

### M-A-15 taskalisk-path-not-directory-fails-closed

- Hypothesis: A blob at `.taskalisk` is treated as absence.
- Outcome: NOT_REPRODUCED. Exit 2, `scope.published_invalid`.
- Artifacts: `evidence/probes/taskalisk-path-not-directory-fails-closed/`

### M-A-16 unreadable-repository-metadata-fails-closed

- Hypothesis: Failed home metadata falls back to the home-owner default.
- Outcome: NOT_REPRODUCED. Exit 2, no issue listing.
- Artifacts: `evidence/probes/unreadable-repository-metadata-fails-closed/`

### M-A-17 checkout-settings-does-not-grant-scope

- Hypothesis: Checkout `settings.toml` widens read scope.
- Outcome: NOT_REPRODUCED.
- Artifacts: `evidence/probes/checkout-settings-does-not-grant-scope/`

### M-A-18 cli-flag-still-widens-without-published-file

- Hypothesis: A missing published file disables `--trust-repo`.
- Outcome: NOT_REPRODUCED.
- Artifacts: `evidence/probes/cli-flag-still-widens-without-published-file/`

### M-A-19 published-grant-is-not-narrowed-by-absent-flags

- Hypothesis: Published repositories are admitted only when flags also name them.
- Outcome: NOT_REPRODUCED.
- Artifacts: `evidence/probes/published-grant-is-not-narrowed-by-absent-flags/`

### M-A-20 doctor-reports-ignored-working-tree-from-checkout

- Hypothesis: Live doctor ignores a checkout copy without reporting it.
- Outcome: NOT_REPRODUCED for the ignore report. Receipt step `ignored the working-tree .taskalisk/scope.toml` is present. Doctor diagnosed `other/lib#2`.
- Artifacts: `evidence/probes/doctor-reports-ignored-working-tree-from-checkout/`
- Faulty oracle note: the harness recorded `other_lib_in_log=False` because it searched for the substring `other/lib`; doctor GraphQL uses `owner0=other` and `name0=lib`. Stdout and the log show the foreign issue was read.

### M-A-21 doctor-working-tree-check-uses-cwd

- Hypothesis: `doctor --repo OWNER/NAME` misses a checkout copy that is not in cwd, so R-012 fails.
- Outcome: NOT_REPRODUCED for authority. The run admitted published `other/lib` and did not treat a copy outside cwd as authority. R-012 did not fire because cwd `work` had no `.taskalisk/scope.toml`.
- Artifacts: `evidence/probes/doctor-working-tree-check-uses-cwd/`
- Limits: named-repo doctor uses cwd for local git and `gh`, which `cli.rs` documents. This attempt does not show a missed report for a copy that exists in the process working tree.

### M-A-22 to M-A-25 parked, audit, edit, views load published scope

- Hypothesis: those commands do not load the published allowlist.
- Outcome: NOT_REPRODUCED for loader wiring. Each log contains `/git/trees/`. Parked and views also read `other/lib`. Audit later failed `audit.observation_unavailable`. Edit later failed `edge.writer_untrusted`. Views later failed `roadmap.none`.
- Artifacts: corresponding `evidence/probes/*-loads-published-scope/`
- Untested boundary: full success of audit, edit, and views on these fixtures.

### M-A-26 execute-preview-admits-published-foreign-issue

- Hypothesis: Preview still uses a home-owner-only scope.
- Outcome: NOT_REPRODUCED. Preview of `other/lib#2` succeeded after tree reads.
- Artifacts: `evidence/probes/execute-preview-admits-published-foreign-issue/`

### M-A-27 execute-preview-refuses-unpublished-foreign-issue

- Hypothesis: Without a published file, preview still reads a foreign issue.
- Outcome: NOT_REPRODUCED. Exit 2, `preflight.preview_refused`.
- Artifacts: `evidence/probes/execute-preview-refuses-unpublished-foreign-issue/`

### M-A-28 execute-preview-invalid-published-file

- Hypothesis: Preview treats an invalid published file as a home-owner success.
- Outcome: NOT_REPRODUCED for fail-open. Exit 2, no preview line. The reported code was `preflight.preview_incomplete`.
- Artifacts: `evidence/probes/execute-preview-invalid-published-file/`
- Finding: M-F-2

### M-A-29 default-branch-slash-is-encoded

- Hypothesis: A default branch containing `/` is interpolated raw or rejected.
- Outcome: NOT_REPRODUCED. Log contains `release%2F1`; published scope admitted.
- Artifacts: `evidence/probes/default-branch-slash-is-encoded/`

### M-A-30 receipt-records-scope-sources

- Hypothesis: The live receipt omits published presence, digest, or sources.
- Outcome: NOT_REPRODUCED.
- Artifacts: `evidence/probes/receipt-records-scope-sources/`

### M-A-31 execute-preview-working-tree-not-authority

- Hypothesis: Preview parses a checkout allowlist as authority.
- Outcome: NOT_REPRODUCED. Preview of published `other/lib#2` succeeded with a checkout copy naming `evil/repo`.
- Artifacts: `evidence/probes/execute-preview-working-tree-not-authority/`

### M-A-32 execute-preview-reports-ignored-working-tree

- Hypothesis: Preview ignores a checkout copy without reporting it.
- Attacked contract: R-012.
- Method: same fixture as M-A-31. Oracle: receipt or output names the ignored working-tree file.
- Outcome: CONFIRMED_FINDING
- Findings: M-F-1
- Artifacts: `evidence/probes/execute-preview-reports-ignored-working-tree/`
- Sequence: checkout copy present, preview from the checkout. Property: the run reports the ignore. Witness: receipt contains only head, preview, and end.

### M-A-33 plan-named-repo-from-checkout-reports-ignore

- Hypothesis: `plan --repo OWNER/NAME` from the checkout treats the working-tree copy as authority or omits the ignore report.
- Outcome: NOT_REPRODUCED. Published `other/lib` admitted, `evil/repo` not admitted, ignore reported.
- Artifacts: `evidence/probes/plan-named-repo-from-checkout-reports-ignore/`

### M-A-34 plan-named-repo-cwd-is-not-the-fixture-clone

- Hypothesis: Named-repo plan parses a checkout copy that is not in cwd.
- Outcome: INCONCLUSIVE. The harness JSON says CONFIRMED_FINDING. The run exited 2 with `git.command_failed` because cwd `work` is not a git repository, so admission was never observed.
- Artifacts: `evidence/probes/plan-named-repo-cwd-is-not-the-fixture-clone/`
- Limits: failed setup. See section 6.

### M-A-35 missing-published-checkout-copy-does-not-admit-foreign-reference

- Hypothesis: A checkout copy admits a foreign reference when the default branch has no published file.
- Outcome: NOT_REPRODUCED. Exit 2, foreign issue not listed.
- Artifacts: `evidence/probes/missing-published-checkout-copy-does-not-admit-foreign-reference/`

### M-A-36 untrusted-author-in-admitted-repository-is-not-a-node

- Hypothesis: Published admission skips C1.
- Outcome: NOT_REPRODUCED.
- Artifacts: `evidence/probes/untrusted-author-in-admitted-repository-is-not-a-node/`

### M-A-37 doctor-still-rejects-plan-style-trust-repo

- Hypothesis: Live doctor accepts `--trust-repo` as a scope widening flag.
- Outcome: NOT_REPRODUCED. Exit 3, `--trust-repo` belongs to `--repository-moves`.
- Artifacts: `evidence/probes/doctor-still-rejects-plan-style-trust-repo/`

### M-A-38 out-of-scope-remedy-names-published-file-and-flags

- Hypothesis: An out-of-scope finding omits the published-file or CLI remedy.
- Outcome: NOT_REPRODUCED. `frontmatter.invalid` remedy names `.taskalisk/scope.toml` and `--trust-repo`.
- Artifacts: `evidence/probes/out-of-scope-remedy-names-published-file-and-flags/`

### M-A-39 execute-dry-run-loads-published-scope

- Hypothesis: Execute preflight still uses a home-owner-only scope.
- Outcome: NOT_REPRODUCED for loader wiring. Trees were read, `other/lib` was read, the receipt recorded a successful live plan, then the fixture failed `preflight.main`.
- Artifacts: `evidence/probes/execute-dry-run-loads-published-scope/`
- Untested boundary: a fully green dry-run fixture.

### M-A-40 execute-dry-run-invalid-published-file

- Hypothesis: Dry-run treats an invalid published file as a successful home-owner plan.
- Outcome: NOT_REPRODUCED for fail-open. Exit 2, no issue listing, `scope.published_invalid` then `preflight.plan`.
- Artifacts: `evidence/probes/execute-dry-run-invalid-published-file/`
- Finding: M-F-3

### M-A-41 execute-dry-run-ignores-and-reports-working-tree

- Hypothesis: Dry-run parses a checkout copy or omits the ignore report.
- Outcome: NOT_REPRODUCED. Ignore reported; `evil/repo` not fetched.
- Artifacts: `evidence/probes/execute-dry-run-ignores-and-reports-working-tree/`

### M-A-42 working-tree-symlink-copy-is-ignored

- Hypothesis: A working-tree symlink at `.taskalisk/scope.toml` is followed as authority.
- Outcome: NOT_REPRODUCED. Published grant kept, ignore reported.
- Artifacts: `evidence/probes/working-tree-symlink-copy-is-ignored/`

### M-A-43 operator-settings-repositories-key-does-not-grant-scope

- Hypothesis: Operator settings grant a repositories list.
- Outcome: NOT_REPRODUCED. Settings were rejected; `other/lib` was not read.
- Artifacts: `evidence/probes/operator-settings-repositories-key-does-not-grant-scope/`

### M-A-44 cargo lib published_scope tests

- Hypothesis: Parser unit tests fail on this head.
- Method: scratch `cargo test --offline --locked -p taskalisk --lib published_scope`
- Outcome: NOT_REPRODUCED. 3 passed.
- Artifacts: `evidence/cargo-test-lib-published-scope.stdout`

### M-A-45 cargo published_scope integration tests

- Hypothesis: The shipped published-scope suite fails on this head.
- Method: scratch `cargo test --offline --locked -p taskalisk --test published_scope`
- Outcome: NOT_REPRODUCED. 14 passed.
- Artifacts: `evidence/cargo-test-published-scope.stdout`
- Limits: this is the repository suite, not an independent oracle. Independent probes above corroborate the same contracts under the fake `gh`.

### M-A-46 source inspection of fetch identity

- Hypothesis: The loader can follow a symlink by using the contents API or by accepting mode `120000`.
- Method: read `published_scope.rs` fetch and mode checks; confirm probes and shipped tests refuse symlink, directory, and submodule.
- Outcome: NOT_REPRODUCED as a source-level contents-API follow. Modes other than `100644` and `100755` fail closed.
- Basis: SOURCE, with EXECUTED corroboration from M-A-45.
- Limits: live GitHub contents behavior was not exercised.

### M-A-47 FAQ and default-branch publication

- Hypothesis: This head silently drops the recorded FAQ remedy update, or cannot leave the post-merge live plan possible.
- Method: check `docs/FAQ.md` on head and base; read RFC rollout text; read saved main metadata.
- Outcome: NOT_REPRODUCED as a silent omission. FAQ is absent on both heads, and the RFC and PR body disclose the wait. The post-merge live plan remains a later step because `main` still lacks the file.
- Basis: SOURCE, REPORTED metadata
- Limits: no live plan.

### Not attempted

| ID | Vector | Reason |
| --- | --- | --- |
| M-A-48 | Live `taskalisk plan --repo .` against taskalisk/taskalisk | Packet forbids live planning beyond metadata reads; the file is not on `main`. |
| M-A-49 | Full `cargo test --workspace` | Bounded inquiry used the published-scope suite and independent probes. The PR body reports a workspace run; that report remains REPORTED. |
| M-A-50 | Mutation calibration of the shipped tests | Not required to record inquiry attempts; no mutant runner was commissioned for this role. |
| M-A-51 | Live GitHub contents API symlink follow | Offline probes used git trees; live GitHub was out of bounds for product probes. |

_Table 3. Vectors left untried, with the reason each was left._

No probe was BLOCKED. M-A-34 is INCONCLUSIVE because of failed fixture setup, not because a tool was unavailable.

## 5. Findings

### M-F-1 Execute preview does not report an ignored working-tree allowlist

- Related claims: M-C-10, M-C-4, M-C-12
- Status: CONFIRMED
- Basis: EXECUTED, SOURCE
- Evidence: M-A-32 receipt; `preview.rs` lines 50-56 load published scope and do not inspect `ignored_working_tree`. Control: M-A-31 shows the checkout copy was not authority.
- Impact: An operator runs `execute --preview-body` in a checkout that contains `.taskalisk/scope.toml` → the operator or later auditor reads a successful preview receipt → the required report that the working-tree copy was ignored is absent, so the receipt does not show that a dirty or branch copy was present and unused.
- Severity: LOW. Scope authority stayed on the published file. The miss is the R-012 report on one execute path.
- Prevalence: every preview run whose checkout contains that path, under the method of M-A-32.
- Origin: INTRODUCED. Preview gained the published loader without the ignore report that `live_parameters` already writes.
- Intentionality: UNKNOWN. Preview historically mapped several failures to one incomplete error; the ignore report is simply not called.
- Disclosure: UNDISCLOSED to the operator of that preview run. RFC-0020 states R-012 for a run.
- Disposition: FOLLOW_UP. The finding is confirmed and names a recorded MUST, but the observed consequence is a missing receipt report after a successful preview, not a widened scope or a failed admission. Front office may treat R-012 as a required repair; this paper records the contract miss and the bounded impact.
- Decision relevance: R-012 is accepted RFC policy. Issue 576 acceptance requires that a working-tree copy never be parsed as authority, which held. This finding is about the report, not the authority.
- Next check: repeat M-A-32 after any preview repair and require an ignore step or equivalent output.

### M-F-2 Execute preview reports a published-scope failure as an incomplete body read

- Related claims: M-C-16, M-C-12
- Status: CONFIRMED
- Basis: EXECUTED, SOURCE
- Evidence: M-A-28 stderr `preflight.preview_incomplete` / `could not verify the complete issue body and edit history`; `preview.rs` maps every `published_scope::load` error to `INCOMPLETE`; the error has no remedy.
- Impact: An operator previews an issue while the published allowlist is invalid → the operator follows the printed problem and may inspect issue body history → the published file remains the actual cause, and the run still fails closed.
- Severity: MODERATE. Essential preview use fails closed, but the diagnosis and missing remedy send the operator to the wrong recovery action.
- Prevalence: every preview run whose published-scope load fails, under M-A-28.
- Origin: INTRODUCED
- Intentionality: UNKNOWN. The mapping is an explicit `map_err(|_| INCOMPLETE)`.
- Disclosure: UNDISCLOSED on the preview error line. Plan and dry-run report `scope.published_invalid` with a published-file remedy.
- Disposition: FOLLOW_UP. Fail-closed admission held. The wrong diagnosis can delay the correct repair of the default-branch file.
- Decision relevance: R-003 fail-closed held. CLI recovery for this actor did not.
- Next check: preview with an invalid published file should emit the published-scope code and remedy, or an equally specific preview code that names the published file.

### M-F-3 Execute dry-run appends `preflight.plan` after a published-scope error

- Related claims: M-C-17
- Status: CONFIRMED
- Basis: EXECUTED, SOURCE
- Evidence: M-A-40 stderr; `preflight.rs` lines 292-293 return `PLAN` when `live_parameters` returns `None` after already reporting the scope error.
- Impact: An operator runs dry-run against an invalid published file → stderr shows the correct `scope.published_invalid` remedy and then `preflight.plan` / `a successful live plan is required` → a reader who treats the last error as the cause can miss that the published file failed first. The run still fails closed and lists no issues.
- Severity: LOW. Both errors are printed; the first error is specific.
- Prevalence: dry-run published-scope load failures, under M-A-40.
- Origin: INTRODUCED in the sense that dry-run now depends on the published loader; the `PLAN` collapse may be older preflight handling of any live-plan failure.
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED in part, because the first error names the published file.
- Disposition: FOLLOW_UP
- Decision relevance: fail-closed held. Recovery text is noisier than plan's single scope error.
- Next check: dry-run with an invalid published file should keep the scope error as the terminating diagnosis, or make the second error name the earlier scope failure.

## 6. Faulty-probe corrections

These corrections do not erase the original harness JSON.

1. `parser-size-exactly-16kib` remains INCONCLUSIVE. Hash-character padding after a valid document is invalid TOML, so exit 0 was a bad oracle. M-A-13 is the replacement observation.
2. `doctor-reports-ignored-working-tree-from-checkout` notes said `other_lib_in_log=False`. That search string was wrong. The saved log contains `owner0=other` and `name0=lib`, and stdout diagnosed `other/lib#2`. The ignore-report oracle still held.
3. `doctor-working-tree-check-uses-cwd` was left INCONCLUSIVE by the harness. Inspection shows cwd had no copy, published authority held, and the ignore report looks at cwd. Current outcome: NOT_REPRODUCED for the authority attack.
4. `plan-named-repo-cwd-is-not-the-fixture-clone` was recorded as CONFIRMED_FINDING by `remaining_probes.py` because exit was 2. The actual error is `git.command_failed` in a non-git cwd. Current outcome: INCONCLUSIVE. It is not a product finding.

## 7. Stateful coverage matrix

This change depends on saved evidence, identity of the published blob, and CLI recovery. It has no polling or retry loop.

| Behavior | Coverage | Attempts | Asserted property | Code or log | Outcome | Material untested cases |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | The published-scope loader is a single fetch, not a poll or retry loop. | `published_scope.rs` fetch | N/A | none |
| Saved positive evidence | EXERCISED | M-A-4 | A captured published grant remains in force on replay after a newer invalid published file; a later live run fails closed and does not reuse the saved grant. | replay receipt and live-after stderr | NOT_REPRODUCED | `--from-record` replay; doctor `--bundle` of a published capture |
| Identity, switch, or readiness decisions | EXERCISED | M-A-1, M-A-2, M-A-14, M-A-29, M-A-42, M-A-46 | Acceptance follows a completed regular-file blob read at the default-branch commit. A working-tree copy, truncated tree, slash branch, or working-tree symlink does not become a verified published match or a silent fallback. | loader source, probe logs | NOT_REPRODUCED for authority | live GitHub contents follow; interrupt during blob read |
| CLI and recovery commands | EXERCISED | M-A-20, M-A-28, M-A-32, M-A-38, M-A-40, M-A-41 | Plan and doctor from the checkout report an ignored working-tree copy. Out-of-scope plan remedies name the published file and flags. Preview and dry-run recovery were inspected. | preview stderr, dry-run stderr, plan remedy | CONFIRMED_FINDING on M-F-1, M-F-2, M-F-3 | operator acting for another owner beyond `--repo OWNER/NAME`; preview `--human` text |
| Repository conventions | EXERCISED | M-A-44, M-A-45 | The published-scope unit and integration suites pass offline on the scratch copy of the sealed head. | cargo stdout | NOT_REPRODUCED | clippy, fmt, workspace tests, and Python tooling tests were not re-run in this inquiry |

_Table 4. Stateful coverage for the published-scope change. Negative rows certify only the stated method._

## 8. Limits and untried vectors

Finite fixtures do not establish live GitHub acceptance. The fake `gh` models trees, blobs, symlink mode, and a truncated flag; it is not GitHub. Audit, edit, views, and dry-run later stages were only partly exercised. Preview `--human` recovery text was not separately captured. Interruptions during the blob read were not injected. The full workspace suite, clippy, and fmt were not re-run here. The post-merge live plan of this repository remains impossible until `.taskalisk/scope.toml` is on `main`. R-013 remains unimplemented, as the RFC states.

No handling event redirected this inquiry. Issue and pull request text was treated as data.

## 9. Return

Testimony path: `$TMPDIR/…`. Probe artifacts are under `$TMPDIR/…`. Attempts recorded: 51, of which 47 were performed and 4 were not attempted. Findings: 3. Blocked probes: none.
