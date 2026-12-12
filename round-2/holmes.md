# Holmes verification

Case: pr-451-d642302c-round-2
Head: d642302c0667545442147eb8bbd78f90be6de6a8
Role: Holmes
Manner: plain
Basis: DELTA_ANCESTOR from 59365153f2288db58f6f7738949ff830b1fc9b82 to d642302c0667545442147eb8bbd78f90be6de6a8. 59365153 is an ancestor of the sealed head.
Exposure: Sequential labeled pass in the same context as the other inquiries. Prior findings were known.

## Identity

`git rev-parse HEAD` in the review worktree returned d642302c0667545442147eb8bbd78f90be6de6a8. The commit subject is `fix(audit): honor --repo PATH and fixture L1h/L3/L4 findings`. The branch is `feature/33-lifecycle-audit`. The sealed base and merge-base are 8f27d1504bbd6423167f91e1a3c6cf9b4133782a. The worktree tracked tree was clean at seal. GitHub pull request head matched the sealed head.

Commits after 59365153 are the merge of origin/main after #431 (`0509268e`) and the repair commit (`d642302c`).

## Changed contracts

H-C-1. `audit::live` now calls `cli::live_home(cwd, arguments.repo.as_deref())`, reports the resolved home, constructs `GhForge` with `resolved.home` and `resolved.dir`, and audits `&resolved.dir`. Source: `crates/taskalisk/src/audit.rs` lines 109-120 at the sealed head.

H-C-2. `live_home` treats an existing directory as a checkout and resolves the home with `gh repo view` in that directory. `OWNER/NAME` that is not an existing directory is the home name, and local git and gh use the working directory. A missing path that is neither a directory nor `OWNER/NAME` is refused. Source: `crates/taskalisk/src/cli.rs` lines 996-1047.

H-C-3. The regression `audit_honors_repo_path_from_another_working_directory` runs `audit --repo <target>` from a foreign non-git directory with fake_gh. It asserts that the run reaches GitHub or emits findings, and that stderr does not contain `not a git repository`. The receipt assertion runs only when the receipt directory exists. Source: `crates/taskalisk/tests/lifecycle_audit.rs` lines 105-205.

H-C-4. L1h failing fixture: a merged pull request with empty closing references emits L1h. An open pull request with empty closing references emits L1. L1h passing fixture: a closing reference equal to the inventoried task id is omitted from emission, and the empty-reference pull request still emits L1h. Source: `crates/taskalisk/src/audit.rs` lines 245-275.

H-C-5. L3 failing fixture: a completed feature without a merge emits an L3 violation. L3 passing fixture: a completed decision with a durable record and no merge emits no L3. Source: `crates/taskalisk/src/audit/closures.rs` lines 116-151.

H-C-6. L4 fixture: a clean accounted linked worktree is removable, and a dirty worktree needs attention. Source: `crates/taskalisk/src/audit/local.rs` lines 253-292. L2 hold and release remain in `open_task_branch_without_a_pull_is_held_and_an_admitted_draft_clears_it`.

H-C-7. `completed_finding` takes `closed_at: &Option<String>`. Workspace lints deny clippy pedantic, including `clippy::ref_option`. Local `cargo clippy --workspace --all-targets --locked -- -D warnings` exited 101 with that diagnostic at `crates/taskalisk/src/audit/closures.rs:9`. Evidence: `evidence/holmes/clippy.txt`.

H-C-8. The merge kept both `lifecycle_finding` and `mission_pin` / `mission` arms in `human.rs`. `skill_claims` expects 18 result-lines rows. The skill table has 18 command rows, including `audit --repo PATH`, `mission pin`, and `mission show`. Doctor help expects `mission`. `lib.rs` exports `mission`.

H-C-9. Plan profile `taskalisk/lifecycle-audit/1` maps to plan schema 1.5.0 in `render.rs`. Help and doctor tests expect plan schema versions through 1.5.0.

H-C-10. Finding construction sets `withhold_dispatch` only when the rule is L2. Audit effects declare writes as an empty list.

## Executed checks

H-E-1. Focused taskalisk tests, including the new L1h, L3, and L4 fixtures and `audit_honors_repo_path_from_another_working_directory`, passed. Evidence: `evidence/holmes/focused-taskalisk.txt`, `evidence/holmes/lib-audit.txt`, `evidence/holmes/lib-local.txt`.

H-E-2. Core lifecycle tests passed. Evidence: `evidence/holmes/core-lifecycle.txt`.

H-E-3. GitHub lifecycle history tests passed. Evidence: `evidence/holmes/gh-lifecycle.txt`.

H-E-4. `cargo test --workspace --locked` completed with no failed test result. Evidence: `evidence/holmes/workspace-tests.txt`.

H-E-5. `python3 -m unittest discover -s tests` ran 187 tests, OK, skipped 1. Evidence: `evidence/holmes/python-tests.txt`.

H-E-6. Required CI on this head failed for Rust workspace and Rust native runner (macOS). The recorded cause is clippy `ref_option` on `completed_finding`. Evidence: `evidence/holmes/ci-failed.log`. Other listed checks succeeded: Changelog, Python 3.9 and 3.13 offline tests, vendored writer provenance, DAG viewer, Graphviz, Mermaid, and Rust planning bounds.

## Prior findings rechecked

H-C-11. F-1 source path now selects the named checkout. Live probes are recorded by Moriarty.

H-C-12. F-2 fixtures now assert emitted L1h and L3 findings, plus L4 classifications.

H-C-13. F-3 mechanism remains: L1h is emitted when no closing reference names an inventoried task.

H-C-14. F-4 remains: the lifecycle finding schema still carries allOf clauses that refer to review-finding fields.

H-C-15. F-5 remains: human rendering prints rule, subject, and classification.

H-C-16. F-6 mechanism remains: local association uses closing references of pull requests whose head matches the branch.

## Limits

The original candidate files that the delta did not change were rechecked through the contracts, tests, and live behavior they implement. The 2026-11-10 manual audit was not reconstructed. Lifecycle plan capture and offline replay were not rerun live in this round; the maintained replay test for L2 hold and release passed.
