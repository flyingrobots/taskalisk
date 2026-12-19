# HOLMES — baker-street-pr-579-r1

Testimony of the Holmes inquiry. Plain voice. No case decision, Repair Menu, or decision check.

## Case header

| Field | Value |
| --- | --- |
| Case ID | baker-street-pr-579-r1 |
| Timestamp | 2026-12-19T01:26:13-08:00 |
| Phase | initial inquiry |
| Role | Holmes |
| Target | GitHub pull request taskalisk/taskalisk#579, head `3f120aa01839b50c6521d96328e35a1f3f8dc33e` |
| Requested decision | Whether pull request 579 at the sealed head is READY to merge as the implementation of issue 576. This paper does not issue that decision. |
| Audiences | Maintainer deciding merge; operator running a live command from a clone; security-policy reader of C2 and C6; reader of README, skill doctrine, RFC-0020, ADR-0020, and output documentation |
| Tier | standard |
| Review series | github:taskalisk/taskalisk/pull/579 |
| Round | 1 |
| Prior case | NONE |
| Review basis | FULL |
| Plain | true |
| Write directory | `$TMPDIR/…` |
| Author overlap | The front office authored pull request 579. The pull request author is flyingrobots. This overlap is disclosed. Front-office conclusions were not used as evidence. |
| Separation | Sibling testimony and front-office notes were not read. |

### Acceptance criteria examined

Issue taskalisk/taskalisk#576 is data. Its recorded outcome is that a live compile admits the repositories named by the home repository's published default-branch `.taskalisk/scope.toml`. Recorded acceptance: load only from GitHub at the home default-branch commit SHA; a missing file keeps the home owner plus CLI flags; an invalid published file fails closed; a working-tree copy is never parsed as authority; plan and doctor use the same admitted scope; this repository's published list names only `flyingrobots/baker-street`; `taskalisk plan --repo .` compiles this backlog after the file is published.

Recorded issue scope: shared read-scope loader; plan, doctor, edit, parked, views, audit, and execute preflight; receipt and capture fields; fail-closed parser tests; threat model C2 and C6; skill doctrine; README, FAQ, and findings remedies; `.taskalisk/scope.toml` listing only `flyingrobots/baker-street`.

Recorded out of scope: changing C1, C3, C17, or C18; putting commands, host paths, tokens, or the App key in a repository file; CODEOWNERS protection taskalisk/taskalisk#411.

Accepted RFC-0020 and ADR-0020 at the merge base are the policy this implementation is judged against, together with the binding threat model. A security control without a test is not implemented. The post-merge live plan cannot run until the published file is on the default branch; this paper records whether the head leaves that step possible and does not treat an unmerged default branch as a completed live plan.

### Scope and exclusions

In scope: the 26 changed files at the sealed head and the contracts, callers, and tests they touch; published default-branch loading, parsing, union, fail-closed cases, receipt and capture, replay without refetch; admission by plan, doctor, edit, parked, views, audit, and execute preflight; C1 independence; C2 and C6, skill doctrine, README, findings remedies, RFC-0020, ADR-0020, output documentation; `.taskalisk/scope.toml` on this head; FAQ remedies assessed against files present at this head and on main.

Excluded: FAQ checkout `~/git/taskalisk` and pull request 574; pull request 543 except as a recorded textual overlap this review does not resolve; merging; healing or editing the subject branch; changing C1, C3, C17, or C18 as product work; CODEOWNERS for #411; front-office diagnosis outside the target.

### Capabilities, controls, and setup

The subject worktree `~/git/taskalisk-wt-576-published-scope` was inspected read-only. At the start and end of this inquiry, HEAD was `3f120aa01839b50c6521d96328e35a1f3f8dc33e` and `git status --porcelain` was empty. The worktree was not modified.

Tracked files were exported with `git archive` into `$TMPDIR/…` and the red commit into `scratch/red`. A later `git clone --no-hardlinks` of the sealed worktree into `scratch/repo-head` supplied a Git directory for tests that call `git ls-files`. Builds used `CARGO_TARGET_DIR` under scratch. Product probes used the repository fake `gh` and stayed offline. Credentials were not inspected. No post, commit, push, or merge was performed.

Network: GitHub metadata reads only, with `HOME=~`. Product probes did not use live GitHub planning. Isolation: scratch copy, not a sandbox. Runtime: rustc 1.100.1, cargo 1.100.1, Python 3.13.15.

Setup limitation: the first `cargo test --workspace --locked --offline` ran in the archive export, which has no `.git`. `no_tracked_file_has_conflict_markers` failed with `git ls-files failed`. That run is a failed setup, not a product result. The workspace suite was re-run in the scratch clone and passed.

## Reading and execution basis

Read: packet `$TMPDIR/…` (SHA-256 `478956ae03cdf0b86806be0962707c58b7447aa91524fbd702d4b4618d45be06`, 50154 bytes); sealed evidence listed below; subject worktree files at the sealed head; merge-base copies of RFC-0020, ADR-0020, `docs/threat-model.md`, and `skills/taskalisk/SKILL.md` saved under `holmes/evidence/base-contracts/`.

Already known, and not used as evidence: workspace memory described RFC-0020 as accepted future behaviour and not yet implemented. That note is stale relative to this head. Current worktree and sealed evidence control.

Not read: `$TMPDIR/…`, `moriarty`, `checker`, other role packets, front-office notes.

## Evidence manifest

Repository: taskalisk/taskalisk. Base and merge-base: `48a191b17dee4b4fb6776e8e0ac4c11391aa8500`. Head: `3f120aa01839b50c6521d96328e35a1f3f8dc33e`. Tree: `6f7d7029d9b8741a85e801d164e665dc148f94b3`. Branch: `feat/576-published-read-scope`. Dirty/untracked at seal and at inquiry: NONE. Commits on the branch: `65958d700097ea9e1e01569e4d43cc96ae479a25` (tests only; `crates/taskalisk/src/published_scope.rs` absent) and `3f120aa01839b50c6521d96328e35a1f3f8dc33e` (loader and docs). Diff: 26 files, +1160/−61.

| ID | Locator | Saved path | Digest | Bytes |
| --- | --- | --- | --- | --- |
| E-seal | `$TMPDIR/…` | same | sha256 `545f74a0bb53f03de5cd03d5c2e43c6cccaee377bf35d604cf9fe91eb6c2c6ac` | 3050 |
| E-diff | `$TMPDIR/…` | same | sha256 `dab173e971d01af472d3809140d297a19471a8fe074af0f5f0b6fb52f3f78c45` | 83759 |
| E-body | PR 579 body snapshot | `$TMPDIR/…` | sha256 `c1f3d5edf95f3db54109c5244f22329a9f452263442fcc6ae489d56a7fba9638` | 1473 |
| E-pr | PR 579 JSON | `$TMPDIR/…` | sha256 `b573e1846db81a134b451203074ee445f022e11f056672890b698f6dbf18e1aa` | 3260 |
| E-576 | issue 576 JSON | `$TMPDIR/…` | sha256 `f29a8025a82a093d9a5bc2d770a4b4e811296ff04117470bde9f469edcb47d9a` | 3557 |
| E-575 | issue 575 JSON | `$TMPDIR/…` | sha256 `9bf767e50ab609cf636e74e4490068cad526656ab2426fb906e5a1d4b540d22f` | 154 |
| E-meta | repo metadata | `$TMPDIR/…` | sha256 `4c5b9fd8345480176d2247253dd002100b7e55c2e98266b796c50900126c7ab0` | 76 |
| E-rfc-base | merge-base RFC-0020 | `holmes/evidence/base-contracts/rfc-0020-merge-base.md` | sha256 `8c77ee9fe0f23513caa2ada884f888d0c1a56d33d3849d641651d22a62d210c4` | 19949 |
| E-adr-base | merge-base ADR-0020 | `holmes/evidence/base-contracts/adr-0020-merge-base.md` | sha256 `c6d5b9ccad013ee07a7ab1220a24c492d5d75e5ce76863d21b4bf4ffcc0fb3c0` | 3955 |
| E-tm-base | merge-base threat model | `holmes/evidence/base-contracts/threat-model-merge-base.md` | sha256 `e60863cee713e4ff2b69e15aef4384f48fc1d3fc3c6e277b3a5bbd1c745b9e86` | 41441 |
| E-probes | probe summary | `holmes/evidence/probes/probe-results.json` | sha256 `4d34fe68b3025a281c87377843e63f9de78973c32812608957fe35bd0ee64fa5` | 17943 |

All 26 sealed `changed_blobs` matched `HEAD:path` in the subject worktree and the archive export. Head `.taskalisk/scope.toml` blob `7ef4343741910b04040064b445d7316d659bdb9b`. Head loader blob `30a439f9b2d7b31852a911554d3667f55fc69e25`. `skills/taskalisk/references/threat-model.md` is a symlink (`120000`, blob `e342fe32cd52e4e5c719fd2697e8a4e31b47fd17`) to `../../../docs/threat-model.md`. Head `docs/threat-model.md` blob `837f4d2b61888ded55cbc0936537b145ac907d9b`. `docs/FAQ.md` is absent at merge-base and at head (`git cat-file` fatal). GitHub contents of `.taskalisk/scope.toml` on `main` returned HTTP 404 (`holmes/evidence/setup/main-scope-toml.err`, sha256 `d2c8985c89b29a842ac4946d13bdbc297709f44f20bb968faf9682664b211db6`).

Probe binary: `$TMPDIR/…`, sha256 `41dd04c2db0786aa3c0c68c598ff49d885e864c62125ea341c05b50ae80c2360`, copied from the debug build of the archive export after `published_scope` tests.

## Claims

### H-C-1

- Proposition: The subject worktree is at HEAD `3f120aa01839b50c6521d96328e35a1f3f8dc33e` and is clean.
- Asserting source: case header sealed basis; inquiry instruction.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `git rev-parse HEAD` and empty porcelain at start and at 2026-12-19T01:26:13-08:00.
- Reasoning: Both checks matched the seal.
- Limits: Cleanliness is the porcelain observation at those times.

### H-C-2

- Proposition: The sealed diff and the 26 sealed changed-file blobs are the bytes of the sealed head.
- Asserting source: seal-identity.json; packet sealed_basis.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: E-diff digest and byte count match the seal; every sealed blob matched `HEAD:path`.
- Reasoning: Identity of the reviewed tree is established.
- Limits: Digests identify bytes; they do not judge behaviour.

### H-C-3

- Proposition: A live compile of the sealed head admits the repositories named by a valid published default-branch `.taskalisk/scope.toml`.
- Asserting source: issue 576 outcome; PR 579 summary; merge-base RFC-0020 R-001.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `crates/taskalisk/src/published_scope.rs` `load`/`fetch` at blob `30a439f9…`; `cli.rs` `live_parameters` unions published owners and repositories; maintained test `a_published_repository_list_lets_a_default_plan_follow_the_named_repository` passed; probe golden plan status 0, `source.trust.repos` contained `other/lib` (`holmes/evidence/probes/golden-plan-receipt.jsonl`).
- Reasoning: The fixture published list widened a default plan and the foreign issue was followed.
- Limits: Offline fake `gh` only. Live GitHub admission of `flyingrobots/baker-street` was not executed.

### H-C-4

- Proposition: A live compile loads `.taskalisk/scope.toml` only from GitHub at the home default-branch commit SHA, as a regular-file blob.
- Asserting source: issue 576 acceptance; merge-base RFC-0020 R-001 and fetch rule.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `fetch` reads `repos/{home}`, `commits/{branch}`, `git/trees`, and `git/blobs/{sha}`; it requires blob modes `100644` or `100755`; golden plan log requested trees `b*40`, nested `c*40`, blob `e*40`, and did not call the contents API; symlink, directory, and submodule tests passed.
- Reasoning: Authority is the GitHub blob at the commit's tree, not the working tree and not `git show`. The RFC permits the contents API only under a regular-file condition; git trees/blobs avoid contents-API symlink following.
- Limits: Fake `gh` blob handler returns `published_scope` text for any requested blob SHA (H-A-9). The product still requested the tree entry SHA.

### H-C-5

- Proposition: A missing published file keeps the home owner plus CLI flags.
- Asserting source: issue 576 acceptance; merge-base R-002.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: absence is a missing `.taskalisk` or `scope.toml` tree entry after successful reads; test `a_missing_published_file_keeps_the_home_owner_and_cli_flags` passed; probe missing-scope plan exited 2 with `source.trust.owners` `["acme"]` and empty repos, and `--trust-repo other/lib` is the maintained widening path.
- Reasoning: Missing file does not admit the foreign repository; flags still widen.
- Limits: R-002 also mentions an additive operator grant. That grant is MAY and is not shipped (H-C-21).

### H-C-6

- Proposition: An invalid, oversized, non-UTF-8, symlink, directory, or submodule published path fails closed before issues are listed.
- Asserting source: issue 576 acceptance; merge-base R-001, R-003, R-014; PR 579 summary.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: parser `SIZE_LIMIT` 16 KiB, UTF-8, version 1, `deny_unknown_fields`, L1 and `owner/repo` grammar; maintained tests for invalid version, symlink, directory, submodule, oversized, non-UTF-8, and grammar rejects passed and asserted no `issues?state=open` on the invalid-file case; probes of truncated tree and git/trees 404 exited 2 with `scope.published_unreadable` and did not list issues.
- Reasoning: Invalid and unreadable published paths stop the run before discovery.
- Limits: Truncated-tree and 404 cases are probe mutations of fake `gh`, not maintained tests. Fake `gh` does not model every GitHub error.

### H-C-7

- Proposition: A working-tree copy of `.taskalisk/scope.toml` is never parsed as authority.
- Asserting source: issue 576 acceptance; merge-base R-004.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `working_tree_copy` uses `symlink_metadata` and only sets `ignored_working_tree`; `load` never reads the checkout file bytes; tests `a_working_tree_copy_is_not_authority_and_is_reported_when_ignored` and `a_checkout_scope_alone_does_not_widen_the_default` passed; preview of `other/lib#2` succeeded while the checkout file named `evil/repo`.
- Reasoning: Checkout contents did not become the admitted list.
- Limits: Observed on plan, doctor-from-checkout, and preview fixtures.

### H-C-8

- Proposition: Plan and doctor use the same admitted published scope.
- Asserting source: issue 576 acceptance; merge-base R-006.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: both call `live_parameters`; doctor uses `Arguments::default()` and process `cwd`; test `plan_and_doctor_admit_the_same_published_scope` passed; probe plan `--repo` checkout and doctor `--repo acme/app` both exited 0 and both read `other/lib`.
- Reasoning: On the exercised fixtures, both admitted the published repository.
- Limits: Doctor still rejects plan-style `--trust-owner` / `--trust-repo` flags, as merge-base and head RFC state. Same admitted scope here means the published list plus home owner, not plan CLI flags.

### H-C-9

- Proposition: This repository's published list at the sealed head names only `flyingrobots/baker-street` in `repositories` and leaves `owners` empty.
- Asserting source: issue 576 acceptance; merge-base R-011.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: repo:`.taskalisk/scope.toml#L1-L3@3f120aa01839b50c6521d96328e35a1f3f8dc33e` is `version = 1`, `repositories = ["flyingrobots/baker-street"]`, `owners = []`. SHA-256 of those bytes `ecbe730e3eed4029d247aa53b0849e05d4e9f2b638db8c47b6f861f3d95cfb7d`, 69 bytes.
- Reasoning: The file matches R-011.
- Limits: The file is on the feature head, not on `main` (H-C-10).

### H-C-10

- Proposition: After this file is published on the default branch, `taskalisk plan --repo .` can compile this backlog; the head leaves that step possible; the step is not completed at this head.
- Asserting source: issue 576 acceptance and definition of done; PR 579 unchecked test-plan item; packet acceptance.
- Assessment: SUPPORTED for possibility and incompleteness; live compile UNRESOLVED
- Basis: SOURCE, EXECUTED, INFERENCE
- Evidence: head contains the published file; loader reads GitHub default branch, not the feature branch; `gh api` contents of that path on `main` returned 404; default branch is `main`.
- Reasoning: Merging this head can place the file on `main`. Until then, a binary built from this head still reads `main` and cannot complete the live definition-of-done plan. That live plan was not run.
- Limits: 404 is the GitHub contents response at inquiry time. No live `taskalisk plan --repo .` was executed.

### H-C-11

- Proposition: Admitting a published repository does not skip C1; an untrusted author inside that repository is not a node.
- Asserting source: issue 576 risk and test plan; merge-base R-007.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: test `an_untrusted_author_inside_an_admitted_repository_is_not_a_node` passed.
- Reasoning: The foreign issue remained untrusted and opaque.
- Limits: One fixture association `NONE`.

### H-C-12

- Proposition: An `OWNER` of an admitted repository stays trusted under current C1.
- Asserting source: issue 576; merge-base R-007.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: test `an_owner_of_an_admitted_repository_stays_trusted` passed; golden probe planned `other/lib#2` as a trusted node.
- Reasoning: Admission made the foreign OWNER association count.
- Limits: Fixture author association OWNER.

### H-C-13

- Proposition: Offline replay uses the recorded scope and does not refetch the published file.
- Asserting source: issue 576 test plan; merge-base R-009.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: bundle reader allows optional `parameters.published_scope`; replay plans from recorded `read_scope`; test `replay_uses_the_recorded_scope_and_does_not_refetch_it` passed and required an empty fake-`gh` log.
- Reasoning: Replay admitted `other/lib` with no GitHub call.
- Limits: One captured bundle from the fixture.

### H-C-14

- Proposition: A live receipt and capture record the default-branch name and commit, published-file presence and digest of the bytes parsed, and admitted owners and repositories by source.
- Asserting source: merge-base R-008; head RFC goals.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: golden receipt step detail contained `default_branch` `main`, commit `a*40`, `present` true, digest `sha256:6baba20efd7cd3e55ceb1af965e5a7cf0601e493de3bc2f635aec942f8591a5a` equal to SHA-256 of the fixture scope bytes, and sources; captured bundle `parameters.published_scope` matched. Doctor-from-checkout receipt recorded the same digest. Maintained tests assert commit and the substring `published`, not the digest.
- Reasoning: The executed plan and doctor receipts carried the R-008 fields.
- Limits: Maintained tests under-assert the digest. Absence case digest was not separately probed.

### H-C-15

- Proposition: Plan, doctor, edit, parked, views, audit, and execute preflight use the same admitted published scope.
- Asserting source: issue 576 scope; merge-base R-006.
- Assessment: SUPPORTED for wiring and the probed commands; execute `--dry-run` UNRESOLVED
- Basis: SOURCE, EXECUTED
- Evidence: `live_parameters` callers: plan, edit, parked, views, audit, doctor, `preflight.rs`. Preview calls `published_scope::load` separately. Probes: parked status 0 and read `other/lib`; audit and views and edit loaded git trees and `other/lib` before later fixture or writer failures; preview of `other/lib#2` status 0.
- Reasoning: The listed live commands except unprobed execute dry-run used the published list on these fixtures.
- Limits: Execute `--dry-run` was not run because it needs operator settings. Audit failed later on fake `gh` `userContentEdits` integer handling. Views failed later with `roadmap.none`. Edit failed later with `edge.writer_untrusted`. Those later failures do not undo the observed scope load.

### H-C-16

- Proposition: Maintained tests cover published-scope admission for edit, parked, views, audit, and execute preflight.
- Asserting source: repository rule that a security control without a test is not implemented; issue 576 test plan.
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: `crates/taskalisk/tests/published_scope.rs` exercises plan and doctor only. No other test file references `published_scope` admission.
- Reasoning: The shared-command control is wired and probed, and it lacks maintained tests for five of the R-006 commands.
- Limits: Absence of tests is not proof that those commands currently admit the wrong scope. H-C-15 records the probe results.

### H-C-17

- Proposition: Threat-model C2 and C6 at the sealed head state the published default-branch allowlist and that a repository `settings.toml` cannot grant read scope.
- Asserting source: issue 576 docs; merge-base RFC rollout step 4.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: repo:`docs/threat-model.md#L151-L165@3f120aa0…` and `#L272-L280@3f120aa0…`; skill threat-model path resolves to that file.
- Reasoning: Merge-base C2 named only home owner plus flags. Head C2 names the published regular-file allowlist. Head C6 states the published file may supply C2 and that operator settings do not currently grant read scope.
- Limits: C6 remains marked planned (#13, #14).

### H-C-18

- Proposition: Skill doctrine 9 names the published default-branch allowlist.
- Asserting source: issue 576 docs.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: repo:`skills/taskalisk/SKILL.md#L266-L272@3f120aa0…`.
- Reasoning: Doctrine 9 now includes the published file plus flags.
- Limits: Doctrine text is a summary; C2 remains the binding policy through the symlinked threat model.

### H-C-19

- Proposition: FAQ remedies stay unchanged because `docs/FAQ.md` is not on this head or on `main`.
- Asserting source: PR 579 summary; issue 576 docs list; packet FAQ scope item.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `git cat-file` reports `docs/FAQ.md` absent at merge-base and head; `git ls-tree` of head found no FAQ path.
- Reasoning: There is no FAQ file in the examined trees to update. The excluded FAQ checkout was not inspected.
- Limits: A FAQ living only in the excluded checkout or PR 574 was not examined.

### H-C-20

- Proposition: A default-branch or checkout `settings.toml` does not grant read scope, and operator settings do not grant read scope.
- Asserting source: PR 579 summary; merge-base R-005 and R-013 last sentence; head C6.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: loader never reads `settings.toml`; test `a_default_branch_settings_file_does_not_grant_read_scope` passed; `SettingsFile` has no read-scope field.
- Reasoning: Settings files are outside the published allowlist parser.
- Limits: Checkout `.taskalisk/settings.toml` refusal for execute was not re-probed in this case.

### H-C-21

- Proposition: R-013 operator-local additive grant is accepted future behaviour and is not shipped.
- Asserting source: merge-base RFC R-013 MAY; merge-base ADR future C2 sources; head RFC.
- Assessment: PLANNED
- Basis: SOURCE
- Evidence: merge-base R-013 MAY and “Current shipped operator settings do not grant read scope”; head implementation has no operator read-scope grant.
- Reasoning: MAY permits non-implementation. Head and PR state the grant is not shipped.
- Limits: Merge-base ADR lists the operator grant among future C2 sources after implementation. R-013 remains MAY.

### H-C-22

- Proposition: The red commit `65958d70` tests fail on the pre-loader tree.
- Asserting source: PR 579 summary.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `holmes/evidence/red-published-scope/`; exit 101; 12 tests, 3 passed, 9 failed. Passing tests were missing-file, checkout-alone, and default-branch settings, which already matched pre-loader behaviour. Golden admission failed because the published list was ignored.
- Reasoning: Diagnostic RED was observed on the archived red commit.
- Limits: This reproduces the red commit now. It does not prove the author's original observation time.

### H-C-23

- Proposition: The author test-plan commands pass on the sealed head: published_scope tests, workspace tests, clippy `-D warnings`, fmt check, and Python unittest.
- Asserting source: PR 579 test plan (REPORTED checkboxes).
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: published_scope 14 passed, exit 0; workspace clone run exit 0, 93 ok suite lines, 0 failed tests; clippy exit 0; fmt exit 0; Python 188 tests OK, 1 skipped.
- Reasoning: Independent offline runs matched the checked commands.
- Limits: Author execution remains REPORTED. Archive workspace run is excluded as failed setup.

### H-C-24

- Proposition: Published owner and repository names outside the `--trust-owner` / `--trust-repo` grammar are rejected.
- Asserting source: merge-base R-014.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `parse` uses `is_name` and `Repo::parse`; unit tests and `published_names_outside_the_owner_repo_grammar_are_rejected` passed.
- Reasoning: URL, `*`, three-segment, bare repo, and owner-with-slash forms failed closed.
- Limits: Maintained grammar cases are the five strings in that test.

### H-C-25

- Proposition: A run reports when a working-tree `.taskalisk/scope.toml` exists and was ignored.
- Asserting source: merge-base R-012.
- Assessment: SUPPORTED for plan `--repo` checkout and doctor run from the checkout; REFUTED for doctor `--repo OWNER/NAME` from a different cwd and for execute preview
- Basis: SOURCE, EXECUTED
- Evidence: `live_parameters` emits the ignore step; plan test passed; doctor from checkout receipt contained `ignored the working-tree .taskalisk/scope.toml`. Doctor `--repo acme/app` from `work`, with the copy in `repo`, exited 0 and the receipt did not mention ignore. Preview from the checkout with a copy present exited 0 and neither stdout nor stderr mentioned ignore.
- Reasoning: R-012 holds on the plan and doctor-from-checkout paths that `live_parameters` sees. It does not hold on the two other exercised runs.
- Limits: Named `--repo` uses cwd for local git/`gh` on plan as well; plan named-from-other-cwd was not probed.

### H-C-26

- Proposition: An out-of-scope finding names the reference and the published-file or CLI grant that would admit it.
- Asserting source: merge-base R-010; findings README remedy text at head.
- Assessment: REFUTED
- Basis: EXECUTED, SOURCE
- Evidence: missing-scope plan finding line is `frontmatter.violation` with subject `acme/app#1`, no `concerns`, and no grant text; `prerequisite.unknown` names `other/lib#2`; plan stderr `frontmatter.invalid` remedy names `.taskalisk/scope.toml` and the flags. Doctor missing-scope finding is `profile.D3` with `concerns` `other/lib#2` and no grant text; doctor stderr was empty. Findings README `profile.D3` “To fix” names the published file and flags. Plan `finding()` renderer omits `concerns`.
- Reasoning: The finding records themselves do not name the grant. Doctor names the reference. Plan's 1.x finding line names neither the grant nor the reference.
- Limits: One missing-file fixture. See H-F-1.

### H-C-27

- Proposition: Execute preview uses the published scope, fails closed on an invalid published file, and refuses a foreign task when the file is missing.
- Asserting source: head output docs; R-006 execute preflight; R-003.
- Assessment: SUPPORTED for admission and fail-closed exit; error identity on invalid scope is incomplete
- Basis: SOURCE, EXECUTED
- Evidence: preview loaded published scope; admitted foreign preview status 0; missing file foreign preview `preflight.preview_refused` exit 2; invalid file preview `preflight.preview_incomplete` exit 2.
- Reasoning: Preview does not admit a foreign task without a valid published list, and an invalid list does not succeed. The invalid-file error is not `scope.published_invalid`.
- Limits: Preview is not execute `--dry-run`. See H-F-2.

### H-C-28

- Proposition: The sealed head implements the fail-closed parser controls that `published_scope` tests cover.
- Asserting source: issue 576 fail-closed parser tests; repository test rule.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: 14 published_scope tests passed on head; three parser unit tests passed in the workspace run.
- Reasoning: The tested parser and plan fail-closed cases held.
- Limits: Coverage of R-006 commands is H-C-16.

### H-C-29

- Proposition: A live `taskalisk plan --repo .` of this repository succeeds at the sealed head against GitHub `main`.
- Asserting source: issue 576 definition of done; PR unchecked item.
- Assessment: UNRESOLVED
- Basis: NONE for live compile; SOURCE that `main` lacks the file
- Evidence: contents 404 on `main`; live plan not attempted by packet limit.
- Reasoning: The definition-of-done live plan remains outstanding.
- Limits: Packet forbids live GitHub planning.

### H-C-30

- Proposition: Head RFC-0020 still states that performance cost is one default-branch commit lookup and one contents read per live run.
- Asserting source: head RFC-0020 impact section.
- Assessment: REFUTED as a description of the implemented fetch
- Basis: SOURCE, EXECUTED
- Evidence: head RFC line “Performance cost is one default-branch commit lookup and one contents read per live run.” Golden plan log shows `repos/acme/app`, `commits/main`, two `git/trees` reads, and one `git/blobs` read.
- Reasoning: The implemented fetch is several GitHub API calls, not one contents read.
- Limits: Call count is from the fixture log. This is documentation drift, not a scope-authority defect.

## Findings

### H-F-1

- Related claims/contracts: H-C-26; merge-base R-010; issue 576 findings remedies
- Status: CONFIRMED
- Basis: EXECUTED, SOURCE
- Evidence: `holmes/evidence/probes/missing-scope-stdout.jsonl`, `missing-scope-stderr.jsonl`, `doctor-missing-scope-stdout.jsonl`; `crates/taskalisk/src/render.rs` `finding()`; `docs/topics/findings/README.md` `profile.D3`
- Impact: A live plan or doctor run meets an out-of-scope reference → operator or agent reading the finding line → the finding does not name the published-file or CLI grant that R-010 requires. Plan stderr separately names the grant. Doctor stderr on the probed missing-scope run was empty.
- Severity: MODERATE. The first-run diagnosis path that issue 576 exists to repair still leaves the doctor finding without the grant remedy. Plan's error remedy reduces, and does not remove, the gap.
- Prevalence: Every probed missing-scope plan and doctor run on the fixture.
- Origin: INTRODUCED as a missed R-010 obligation; the 1.x plan renderer omission of `concerns` is PRE_EXISTING.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED to the operator of the finding line; DISCLOSED in the findings README and in the plan `frontmatter.invalid` remedy
- Disposition: REQUIRED_REPAIR
- Decision relevance: R-010 is a MUST in the merge-base RFC against which this implementation is judged. Issue 576 lists findings remedies.
- Next check: After a repair, re-run missing-scope plan and doctor and assert that the out-of-scope finding names the reference and the published-file or CLI grant.

### H-F-2

- Related claims/contracts: H-C-25, H-C-27; R-003, R-012; execute preview
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `crates/taskalisk/src/preflight/preview.rs` maps any `published_scope::load` error to `INCOMPLETE`; preview does not call `live_parameters` and does not report an ignored working-tree copy. Probe `preview_invalid_scope` stderr `preflight.preview_incomplete`. Probe `preview_admitted` succeeded with a checkout copy present and did not mention ignore.
- Impact: Execute preview meets an invalid published file or a checkout copy → operator reviewing a body → invalid scope is reported as an incomplete body read rather than `scope.published_invalid`, and an ignored checkout copy is not reported. Admission still used the published list; invalid scope still exited 2.
- Severity: MODERATE. Fail-closed exit holds. The declared error identity and R-012 report do not.
- Prevalence: Every preview run with those inputs, on the exercised fixtures.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED in preview output; output docs say preview reads the published default-branch scope
- Disposition: REQUIRED_REPAIR
- Decision relevance: R-012 is MUST for a run. Preview is an execute read of the published scope. Issue scope includes execute preflight.
- Next check: Preview with invalid published file should emit the scope error code; preview with a checkout copy should report that the copy was ignored.

### H-F-3

- Related claims/contracts: H-C-25; R-012; doctor `--repo OWNER/NAME`
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `doctor.rs` `diagnose_live` passes process `cwd` to `live_parameters`. Probe doctor `--repo acme/app` from `work` with a checkout copy in `repo` admitted the published list and did not report ignore.
- Impact: Doctor is invoked as `--repo OWNER/NAME` from a directory that is not the home checkout → operator → a working-tree copy in the home checkout is ignored as authority and is not reported. Skill doctrine tells the operator to pass `--repo OWNER/REPO` when the current repository differs.
- Severity: LOW. Authority remains GitHub. The missing report is the R-012 obligation on that invocation.
- Prevalence: Observed once on the fixture. Named `--repo` is a documented doctor form.
- Origin: INTRODUCED. Doctor already used `cwd` for live reads; the new ignore report inherited that directory.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED
- Disposition: FOLLOW_UP
- Decision relevance: R-012 MUST. Impact is reporting, not scope widening. Plan `--repo` checkout path reports ignore.
- Next check: Doctor `--repo OWNER/NAME` with a home checkout copy present, cwd outside that checkout.

### H-F-4

- Related claims/contracts: H-C-15, H-C-16; R-006; repository rule that a security control without a test is not implemented
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: no maintained test covers published-scope admission for edit, parked, views, audit, or execute. Probes showed those commands except execute dry-run loading the published trees and foreign repository.
- Impact: A later change to one caller's scope assembly → operator of that command → admission can diverge from plan without a maintained test failing. Current probed wiring matched plan on the fixture.
- Severity: MODERATE. The acceptance bar treats an untested security control as not implemented. Current probes did not show wrong admission.
- Prevalence: Five R-006 commands lack maintained admission tests.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED in the PR test plan, which lists published_scope and workspace commands without naming those callers
- Disposition: REQUIRED_REPAIR
- Decision relevance: Issue 576 scope names those commands. The repository rule requires a test for a security control.
- Next check: Maintained offline tests that each named command admits the published repository and fails closed on an invalid published file.

### H-F-5

- Related claims/contracts: H-C-30; head RFC-0020 impact
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: head RFC performance sentence; golden plan gh log
- Impact: A reader of RFC-0020 uses the performance sentence → documentation reader → the page understates the GitHub calls the loader makes. No scope-authority consequence identified.
- Severity: INFORMATIONAL
- Prevalence: The sentence is on the head RFC page.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED relative to the implemented fetch
- Disposition: FOLLOW_UP
- Decision relevance: Does not by itself change admission behaviour. Recorded so the RFC is not taken as the fetch inventory.
- Next check: Align the RFC performance sentence with the git trees/blobs fetch, if that page is kept as implemented documentation.

## Attempts

### H-A-1

- Hypothesis: Head published_scope tests pass offline.
- Attacked contract: issue 576 acceptance tests
- Method: `cargo test -p taskalisk --test published_scope --locked --offline` in archive export; cwd `scratch/head`; exit 0; 14 passed. Artifacts: `holmes/evidence/head-published-scope/`
- Outcome: NOT_REPRODUCED as a failure; tests passed
- Finding IDs: none
- Limits: fake `gh`; unix cfg

### H-A-2

- Hypothesis: Red-commit published_scope tests fail because the loader is absent.
- Attacked contract: red-before-fix claim
- Method: same cargo test in `scratch/red`; exit 101; 9 failed, 3 passed. Artifacts: `holmes/evidence/red-published-scope/`
- Outcome: CONFIRMED_FINDING is not used; this is diagnostic RED for the later loader. Record as EXECUTED historical reproduction of failure on that commit.
- Finding IDs: none
- Limits: Current re-execution, not the author's original terminal.

### H-A-3

- Hypothesis: Workspace tests pass on the sealed head.
- Attacked contract: author test plan; repository suite
- Method: first run in archive export failed `no_tracked_file_has_conflict_markers` because `git ls-files` had no repository. Re-run in `scratch/repo-head` clone: exit 0.
- Outcome: BLOCKED then NOT_REPRODUCED as a product failure
- Finding IDs: none
- Artifacts: `holmes/evidence/head-workspace-test/`, `holmes/evidence/head-workspace-test-git/`
- Limits: offline; ignored live tests remain ignored

### H-A-4

- Hypothesis: Clippy, fmt, and Python tests pass.
- Attacked contract: author test plan
- Method: clippy `-D warnings`, `cargo fmt --all --check`, `python3.13 -m unittest discover -s tests` in the clone. All exit 0.
- Outcome: NOT_REPRODUCED as a failure
- Artifacts: `holmes/evidence/head-clippy/`, `head-fmt/`, `head-python-unittest/`

### H-A-5

- Hypothesis: Receipt digest equals SHA-256 of parsed published bytes; fetch uses git trees/blobs.
- Attacked contract: R-001, R-008
- Method: golden plan probe with capture. Oracle: digest of fixture SCOPE bytes; log paths.
- Outcome: NOT_REPRODUCED as a defect. Digest and git API paths matched.
- Artifacts: `holmes/evidence/probes/golden-plan-*`

### H-A-6

- Hypothesis: Plan and doctor admit the same published scope; doctor from checkout reports an ignored copy.
- Attacked contract: R-006, R-012
- Method: plan `--repo` checkout; doctor from checkout with evil copy; doctor `--repo acme/app` from `work` with evil copy in `repo`.
- Outcome: CONFIRMED_FINDING H-F-3 for the named-cwd ignore report. Plan/doctor admission agreed.
- Artifacts: `holmes/evidence/probes/doctor-*`

### H-A-7

- Hypothesis: Edit, parked, views, and audit load the published scope.
- Attacked contract: R-006
- Method: each command on the published-scope fixture; inspect gh log for trees and `other/lib`.
- Outcome: NOT_REPRODUCED as a wiring miss. Later command-specific failures occurred after the scope load.
- Limits: execute `--dry-run` NOT_ATTEMPTED. Audit fake `gh` incomplete for lifecycle history.

### H-A-8

- Hypothesis: Preview uses published scope, fails closed, and reports an ignored checkout copy.
- Attacked contract: R-003, R-006, R-012
- Method: preview `other/lib#2` with published list and checkout copy; missing list; invalid list.
- Outcome: CONFIRMED_FINDING H-F-2
- Artifacts: `holmes/evidence/probes/preview-*`

### H-A-9

- Hypothesis: Fake `gh` blob handler binds the requested SHA.
- Attacked contract: test oracle for R-001
- Method: mutated fake `gh` nested tree blob SHA to `1*40`; product requested that SHA; fake still returned published text; plan ok.
- Outcome: CONFIRMED oracle weakness. Not a product finding.
- Artifacts: `holmes/evidence/probes/blob-sha-oracle-log.txt`, `fake_gh_wrong_blob_sha.py`

### H-A-10

- Hypothesis: Truncated tree and git/trees 404 fail closed.
- Attacked contract: R-003
- Method: mutated fake `gh`. Both exited 2 with `scope.published_unreadable` and did not list issues.
- Outcome: NOT_REPRODUCED as a fail-open
- Artifacts: `holmes/evidence/probes/truncated-*`, `tree-404-*`

### H-A-11

- Hypothesis: Out-of-scope findings name the reference and the grant.
- Attacked contract: R-010
- Method: missing published file; plan and doctor.
- Outcome: CONFIRMED_FINDING H-F-1

### H-A-12

- Hypothesis: Live `taskalisk plan --repo .` of this repository compiles from `main`.
- Attacked contract: issue 576 definition of done
- Method: not run. Packet forbids live GitHub planning. Contents metadata read showed 404 on `main`.
- Outcome: NOT_ATTEMPTED
- Limits: recorded possibility only (H-C-10)

### H-A-13

- Hypothesis: Execute `--dry-run` uses the published scope.
- Attacked contract: R-006
- Method: not run; needs operator settings outside the checkout.
- Outcome: NOT_ATTEMPTED
- Limits: source shows `preflight.rs` calls `live_parameters`

## Coverage matrix

Stateful code review applies to identity and readiness of the published-scope read, CLI wiring, and repository conventions.

| Row | Status | Attempts | Asserted property | Evidence | Outcome | Untested |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | Loader is a single fetch sequence, not a poll/retry loop | `published_scope.rs` | N/A | none |
| Saved positive evidence | EXERCISED | H-A-5, H-C-13 | Replay uses recorded scope and does not refetch; a newer live refusal is a new run | replay test; bundle fields | recorded scope used | live revocation between capture and a later live run |
| Identity, switch, or readiness | EXERCISED | H-A-5, H-A-10 | Incomplete or unreadable published read fails closed and is not treated as a missing file | truncated and 404 probes; invalid-file test | fail closed | live GitHub permission errors |
| CLI and recovery commands | EXERCISED | H-A-1, H-A-6, H-A-7, H-A-8, H-A-11 | Parser-to-result wiring; plan/doctor agreement; shared callers | tests and probes | admission held on probes; R-010 and preview/doctor report gaps | execute `--dry-run`; live clone plan |
| Repository conventions | EXERCISED | H-A-3, H-A-4 | Workspace tests, clippy, fmt, Python tests | clone suite | pass after git-clone setup | native GitHub review of this PR was not re-fetched as a verdict |

Material untested cases: live GitHub plan of this repository; execute `--dry-run`; maintained tests for five R-006 commands.

## Probe dispositions

These are investigative records, not a Repair Menu.

| Probe | Disposition | Rationale |
| --- | --- | --- |
| Golden digest and git API log | ARCHIVE | Supports H-C-4 and H-C-14; maintained tests under-assert digest |
| Missing-scope plan/doctor findings | MINIMIZE_THEN_PROMOTE proposed | R-010 witness |
| Doctor named-cwd ignore | MINIMIZE_THEN_PROMOTE proposed | R-012 witness |
| Preview invalid and ignore | MINIMIZE_THEN_PROMOTE proposed | H-F-2 witness |
| Shared-command logs | MINIMIZE_THEN_PROMOTE proposed | R-006 maintained tests |
| Truncated tree and tree 404 | MINIMIZE_THEN_PROMOTE proposed | fail-closed paths not in maintained tests |
| Fake `gh` blob SHA ignore | ARCHIVE | oracle weakness; product requested the tree SHA |
| Archive workspace failure | ARCHIVE | failed setup |

Mutation calibration of maintained tests was not performed.

## Limits

- Scratch copies are not a sandbox.
- Fake `gh` is weaker than live GitHub, including blob SHA binding.
- Live planning against production GitHub was not performed.
- Execute `--dry-run` was not performed.
- FAQ files outside this head and `main` were excluded.
- First workspace run on a non-git archive is not a product result.
- This paper does not decide merge readiness.

## Counts

Claims: 30. Findings: 5.
