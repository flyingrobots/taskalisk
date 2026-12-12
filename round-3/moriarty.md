# Moriarty falsification

Case: pr-451-30c27d96-round-3
Head: 30c27d962b954e40db5e0e2582b7e8e84107ab73
Role: Moriarty
Manner: plain
Exposure: Sequential labeled pass in the same context. Prior findings were known.
Execution: Local probes in the case scratch directory. Network used for GitHub reads. The subject checkout was not edited. Isolation is process-local, not a sandbox.

## Attempts

M-A-1. Hypothesis: the clippy repair leaves `clippy::ref_option` or another denied lint. Method: `cargo clean -p taskalisk`, then `cargo clippy --workspace --all-targets --locked -- -D warnings`. Oracle: exit 0 and no diagnostic. Outcome: NOT_REPRODUCED. The command rebuilt taskalisk and exited 0. Evidence: `evidence/holmes/clippy-rebuild.txt`.

M-A-2. Hypothesis: changing `closed_at` to `Option<&String>` drops or alters L3 evidence. Method: live audit of a scratch clone at this head, then inspection of L3 evidence. Oracle: `closed_at` remains a timestamp or null on completed-finding sources. Outcome: NOT_REPRODUCED. Observed `closed_at` values include `2026-12-03T20:40:08Z` on `missing_trusted_closing_merge` and `2026-11-26T07:09:47Z` on `closing_record`. Evidence: `evidence/moriarty/audit-clone-from-scratch.stdout`.

M-A-3. Hypothesis: the receipt-read rewrite breaks the `--repo PATH` regression. Method: `cargo test --locked -p taskalisk --test lifecycle_audit audit_honors_repo_path_from_another_working_directory`. Oracle: the test passes. Outcome: NOT_REPRODUCED. The test passed. Evidence: `evidence/holmes/lifecycle-audit.txt`.

M-A-4. Hypothesis: `audit --repo PATH` again audits the process working directory. Method: from a non-git directory, from another Git checkout whose origin is flyingrobots/issue-dag, and by relative path `clone`, run `audit --repo` naming the scratch clone. Oracle: findings name flyingrobots/taskalisk, and receipts name that home. Outcome: NOT_REPRODUCED. Each run emitted 43 flyingrobots/taskalisk findings. Receipts recorded that home. `--repo .` from the non-git directory failed because that directory is not a Git repository, which is the correct result for `.`. A missing path was refused as neither an existing checkout directory nor OWNER/NAME.

M-A-5. Hypothesis: L3 fixtures no longer distinguish a missing merge from an accepted record. Method: run the L3 unit tests. Oracle: the feature-without-merge case emits L3, and the decision-with-record case emits none. Outcome: NOT_REPRODUCED. Both tests passed.

M-A-6. Hypothesis: declared schemas reject the live findings after the type change. Method: `python3 tests/validate_lines.py` on clone stdout and stderr. Oracle: exit 0 and no problem lines. Outcome: NOT_REPRODUCED. Both validations exited 0.

M-A-7. Hypothesis: only L2 withholds dispatch, and the type change alters that. Method: inspect `finding()` and the live clone findings. Oracle: `withhold_dispatch` is true only for L2. Outcome: NOT_REPRODUCED for the observed findings. No finding had `withhold_dispatch` true. This clone run produced no L2 finding.

M-A-8. Hypothesis: prior follow-ups disappeared with this repair. Method: recheck F-3, F-5, and F-6 on the live clone output. Outcome: CONFIRMED_FINDING for the continued follow-ups. L1h for #383 and #386 still names #382 and #384. Human lines still omit evidence. L4 still associates the current branch and main worktree with closed issue 25.

## Findings

M-F-1. L1h is emitted when no closing reference names an admitted task, including merged pull requests whose closing references name issues with invalid frontmatter. Basis: SOURCE, EXECUTED. Severity MODERATE. This continues prior F-3.

M-F-2. Human output prints rule, subject, and classification, and omits evidence. Basis: SOURCE, EXECUTED. Severity LOW. This continues prior F-5.

M-F-3. An open pull request whose closing references include a closed issue associates the current branch and worktree with that closed issue. Basis: SOURCE, EXECUTED. Severity LOW. This continues prior F-6.

## Limits

Live plan capture was not rerun. The worktree audit that lacks the current default-branch commit was not required for this delta; the scratch clone contained that commit. No mutant was run. The required clippy command already expresses the repaired lint contract.
