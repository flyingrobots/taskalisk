# Moriarty falsification

Case: pr-451-d642302c-round-2
Head: d642302c0667545442147eb8bbd78f90be6de6a8
Role: Moriarty
Manner: plain
Exposure: Sequential labeled pass. Prior findings were known. Probes used the debug binary built from the sealed worktree.

## Attempts

M-A-1. Hypothesis: `audit --repo PATH` still audits the process working directory.
Method: from a non-git scratch directory, run `audit --repo` naming the review worktree, and separately naming a scratch clone of the sealed head that contains the current default-branch commit and a GitHub origin.
Oracle: findings and the receipt home must belong to the named checkout's repository, and the run must not fail because the working directory is not a Git repository.
Result: the worktree probe opened the named worktree and then failed because local branch comparison needed default tip `ad327de27db6c023ab9ffcbc74dc0fe8f34b4a71`, which was absent from that object store. The clone probe from the non-git directory exited 2, emitted 42 findings for `flyingrobots/taskalisk` (L1h 29, L1 1, L3 11, L4 1), and recorded `the home repository is flyingrobots/taskalisk`. Stderr reported invalid frontmatter on issues 382 and 384. The same finding set appeared for `--repo .` inside the clone, for the named path from another Git checkout, and for relative `--repo clone-with-main`.
Outcome: NOT_REPRODUCED for the prior wrong-directory defect. Evidence: `evidence/moriarty/audit-clone-from-scratch.*`, `audit-clone-dot.*`, `audit-clone-from-other-git.*`, `audit-clone-relative.*`.

M-A-2. Hypothesis: a missing `--repo` path is still diagnosed as a working-directory Git failure.
Method: `audit --repo` naming a path that does not exist, from the non-git scratch directory.
Oracle: the error names the missing path as neither an existing checkout directory nor `OWNER/NAME`.
Result: that diagnosis was returned.
Outcome: NOT_REPRODUCED. Evidence: `evidence/moriarty/audit-repo-missing.*`.

M-A-3. Hypothesis: `--repo .` from a non-git directory audits some other checkout.
Method: `audit --repo .` from the non-git scratch directory.
Oracle: `.` names the working directory.
Result: the command failed because the working directory is not a Git repository.
Outcome: NOT_REPRODUCED. Evidence: `evidence/moriarty/audit-repo-dot-from-scratch.*`.

M-A-4. Hypothesis: named `--repo flyingrobots/taskalisk` from another Git checkout reports a different repository.
Method: from the other Git checkout, run `audit --repo flyingrobots/taskalisk`.
Oracle: named form sets the home repository; local git and gh use the working directory.
Result: 41 findings for `flyingrobots/taskalisk`, exit 2 for invalid frontmatter on issues 382 and 384. The receipt recorded the named-form reason.
Outcome: NOT_REPRODUCED as a wrong-home report. Evidence: `evidence/moriarty/audit-named-from-other-git.*`.

M-A-5. Hypothesis: live findings withhold dispatch for a rule other than L2, or omit the historical L1h examples.
Method: inspect clone findings from M-A-1.
Oracle: only L2 sets `withhold_dispatch`; L1h includes pull requests 16 and 17.
Result: no finding had `withhold_dispatch` true. This clone run produced no L2 finding. L1h included 16 and 17 with empty closing references. L1h for 383 and 386 named issues 382 and 384. L4 reported the clone's main worktree as needs_attention for closed issue 25.
Outcome: CONFIRMED_FINDING for the continuing F-3 and F-6 observations. No new dispatch defect was observed. Evidence: `evidence/moriarty/audit-clone-from-scratch.stdout`.

M-A-6. Hypothesis: emitted lifecycle lines fail the declared schema.
Method: `python3 tests/validate_lines.py` on the clone audit stdout.
Oracle: the validator prints nothing and the lines match `taskalisk.lifecycle_finding` 1.0.0.
Result: validation produced no problem lines.
Outcome: NOT_REPRODUCED. Evidence: `evidence/front/validate-clone-from-scratch.stdout`.

M-A-7. Hypothesis: human output from another directory still audits the working directory, or now includes evidence.
Method: `audit --repo <clone> --human` from the non-git scratch directory.
Oracle: human lines name the clone's findings; the renderer prints rule, subject, and classification.
Result: human lines began `L1h flyingrobots/taskalisk#16: violation` and omitted evidence. Exit 2.
Outcome: CONFIRMED_FINDING for the continuing F-5 observation. Evidence: `evidence/moriarty/audit-clone-human.*`.

M-A-8. Hypothesis: the repair leaves required clippy clean.
Method: `cargo clippy --workspace --all-targets --locked -- -D warnings` in the sealed worktree.
Oracle: the required lint command exits 0.
Result: exit 101, `clippy::ref_option` on `completed_finding`.
Outcome: CONFIRMED_FINDING. Evidence: `evidence/holmes/clippy.txt`.

M-A-9. Help probes: `audit --help`, `plan --help`, and root help succeeded. `audit --root` exited as a usage error.
Outcome: NOT_REPRODUCED as a help regression. Evidence: `evidence/moriarty/audit-help.*`, `plan-help.*`, `root-help.*`, `audit-root.*`.

## Limits

Live GitHub state can change. The worktree audit that lacked the current default-branch commit is an unmet documented precondition, not a wrong-directory result. The first clone attempt failed because the clone origin was a local path; that setup failure is archived and is not a product finding. Isolation was process-local scratch space, not a sandbox.
