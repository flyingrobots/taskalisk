# Moriarty falsification

Case: pr-451-30c27d96-round-4-full
Head: 30c27d962b954e40db5e0e2582b7e8e84107ab73
Role: Moriarty
Manner: plain
Exposure: Sequential labeled pass in the same context. Prior findings were known.
Execution: Local probes in the case scratch directory. Network used for GitHub reads. The subject checkout was not edited. Isolation is process-local, not a sandbox.

## Attempts

M-A-1. Hypothesis: the candidate leaves `clippy::ref_option` or another denied lint. Method: `cargo clean -p taskalisk`, then `cargo clippy --workspace --all-targets --locked -- -D warnings`. Oracle: exit 0 and no diagnostic. Outcome: NOT_REPRODUCED. The command rebuilt taskalisk and exited 0. Evidence: `evidence/holmes/clippy-rebuild.txt`.

M-A-2. Hypothesis: `completed_finding` drops or alters L3 evidence. Method: live audit of a scratch clone at this head, then inspection of L3 evidence. Oracle: `closed_at` remains a timestamp or null on completed-finding sources. Outcome: NOT_REPRODUCED. Observed `closed_at` values include `2026-12-03T20:40:08Z` on `missing_trusted_closing_merge` and `2026-11-26T07:09:47Z` on `closing_record`. Evidence: `evidence/moriarty/audit-clone-from-scratch.stdout`.

M-A-3. Hypothesis: the `--repo PATH` regression no longer honors the named checkout. Method: `cargo test --locked -p taskalisk --test lifecycle_audit`. Oracle: `audit_honors_repo_path_from_another_working_directory` passes. Outcome: NOT_REPRODUCED. The test passed. Evidence: `evidence/holmes/focused-tests.txt`.

M-A-4. Hypothesis: `audit --repo PATH` audits the process working directory. Method: from a non-git directory, from another Git checkout, from the clone itself, by relative path `clone`, and by `--repo flyingrobots/taskalisk` from the clone, run the audit against the scratch clone at this head after the current default-branch commit was present. Oracle: findings name flyingrobots/taskalisk, and receipts name that home. Outcome: NOT_REPRODUCED. Each successful run emitted 43 flyingrobots/taskalisk findings with the same rule, subject, classification, and withhold projection. A missing path was refused as neither an existing checkout directory nor OWNER/NAME. `--repo .` from a non-git directory failed because that directory is not a Git repository.

M-A-5. Hypothesis: L3 fixtures no longer distinguish a missing merge from an accepted record. Method: run the L3 unit tests. Oracle: the feature-without-merge case emits L3, and the decision-with-record case emits none. Outcome: NOT_REPRODUCED. Both tests passed.

M-A-6. Hypothesis: declared schemas reject the live findings or the lifecycle plan lines. Method: `python3 tests/validate_lines.py` on clone stdout and stderr, help output, the missing-path error, and the captured and replayed plan lines. Oracle: exit 0 and no problem lines. Outcome: NOT_REPRODUCED. Each validation exited 0.

M-A-7. Hypothesis: a finding other than L2 withholds dispatch. Method: inspect `finding()` and the live clone findings. Oracle: `withhold_dispatch` is true only for L2. Outcome: NOT_REPRODUCED for the observed findings. No finding had `withhold_dispatch` true. This clone run produced no L2 finding.

M-A-8. Hypothesis: prior follow-ups disappeared at this head. Method: recheck F-3, F-4, F-5, and F-6 on the live clone output, the schema, and the human lines. Outcome: CONFIRMED_FINDING for the continued follow-ups. L1h for #383 and #386 still names #382 and #384. The schema still carries review-finding allOf clauses. Human lines still omit evidence. L4 still associates the current branch and main worktree with closed issue 25.

M-A-9. Hypothesis: the lifecycle planning profile fails to apply L2 consequences, or capture and replay disagree. Method: `plan --repo . --profile taskalisk/lifecycle-audit/1 --capture-bundle` from the scratch clone, then offline replay from the captured bundle and evaluation record. Also run the maintained replay test that withholds committed work until a trusted pull is visible. Oracle: plan schema 1.5.0; replay reproduces frontier and batch; the maintained test withholds and releases. Outcome: NOT_REPRODUCED. Live capture compiled with schema 1.5.0. Bundle and record replay matched the live frontier and batch. The maintained hold-and-release test passed. The live plan emitted no L2 finding. Issue 33 remained on the frontier and in the batch, which is consistent with open draft pull request 451 naming issue 33.

M-A-10. Hypothesis: a checkout that lacks the current default-branch commit is audited as if the comparison succeeded. Method: audit the scratch clone before that commit was present. Oracle: the documented requirement is a checkout that has the default branch's current commit; a missing object should not produce a successful comparison. Outcome: NOT_REPRODUCED as a silent success. The first audits exited 2 with `audit.observation_unavailable` and `fatal: Invalid symmetric difference expression`. Those outputs are retained as failed setup. After the default tip was fetched, the audits completed.

M-A-11. Hypothesis: the command writes GitHub or Git state beyond its receipt. Method: inspect declared effects and help. Oracle: writes are empty. Outcome: NOT_REPRODUCED for the declared effects. Help declared writes as an empty list. Live runs wrote receipts under the working directory.

## Findings

M-F-1. L1h is emitted when no closing reference names an admitted task, including merged pull requests whose closing references name issues with invalid frontmatter. Basis: SOURCE, EXECUTED. Severity MODERATE. This continues prior F-3.

M-F-2. The lifecycle finding schema carries allOf clauses that refer to review-finding fields. Basis: SOURCE, EXECUTED. Severity INFORMATIONAL. This continues prior F-4.

M-F-3. Human output prints rule, subject, and classification, and omits evidence. Basis: SOURCE, EXECUTED. Severity LOW. This continues prior F-5.

M-F-4. An open pull request whose closing references include a closed issue associates the current branch and worktree with that closed issue. Basis: SOURCE, EXECUTED. Severity LOW. This continues prior F-6.

## Stateful coverage

Polling or retry loops: INAPPLICABLE. The lifecycle audit has no polling loop.
Saved positive evidence: INAPPLICABLE. No saved readiness receipt decides the audit.
Identity, switch, or readiness decisions: EXERCISED by M-A-7 and M-A-9. Admission and L2 hold decide association and dispatch.
CLI and recovery commands: EXERCISED by M-A-3 and M-A-4. The documented audit invocation selects the named checkout.
Repository conventions: EXERCISED by M-A-1, M-A-6, and the focused tests.

## Limits

The live capture depends on current GitHub state. The first live audits lacked the current default-branch commit and are failed setup, not product findings. No mutant was run. The required clippy command already expresses the lint contract. Live L2 hold on this repository was not observed because the current branch has an open draft pull request that names issue 33; the maintained replay test covers hold and release.
