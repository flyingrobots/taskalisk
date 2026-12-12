# Moriarty inquiry

Case: taskalisk-pr-451-59365153-r1
Head: 59365153f2288db58f6f7738949ff830b1fc9b82
Phase: sequential labeled pass after Holmes testimony was frozen
Plain voice: yes

## Execution basis

Probes ran the debug binary built from this worktree. Network was used for GitHub reads. Writes stayed in the case scratch directory, the case evidence directory, and the command's ignored `.parley` receipts. Isolation was process-local, not a sandbox. The subject branch was not edited.

Binary: worktree `target/debug/taskalisk`.

## Attempts

### M-A-1
Hypothesis: `audit --repo PATH` audits PATH when the working directory is not a Git checkout.
Attacked contract: documented `audit --repo PATH`.
Method: from the case scratch directory, run `audit --repo` with the worktree path.
Oracle: findings for flyingrobots/taskalisk, or a refusal that names the unused path.
Outcome: CONFIRMED_FINDING
Finding IDs: M-F-1
Artifacts: evidence/moriarty/audit-repo-from-scratch.stdout, evidence/moriarty/audit-repo-from-scratch.stderr, evidence/moriarty/audit-repo-from-scratch-rerun.stdout, evidence/moriarty/audit-repo-from-scratch-rerun.stderr
Result: exit 2, `gh.command_failed`, `gh repo view` reported that the working directory is not a Git repository.
Limits: this shows the path was not used. It does not by itself show a wrong-repository report.

### M-A-2
Hypothesis: from another Git checkout, `audit --repo PATH` audits PATH.
Attacked contract: documented `audit --repo PATH`.
Method: initialize a scratch Git repository whose origin is flyingrobots/issue-dag, then run `audit --repo` with the taskalisk worktree path.
Oracle: findings whose repository is flyingrobots/taskalisk.
Outcome: CONFIRMED_FINDING
Finding IDs: M-F-1
Artifacts: evidence/moriarty/audit-repo-from-other-git.stdout, evidence/moriarty/audit-repo-from-other-git.receipt.jsonl
Result: exit 1, nine L1h findings, repository flyingrobots/issue-dag. The receipt argv names the taskalisk worktree, and resolved question.repo is the relative path to that worktree.
Limits: one other repository and one machine.

### M-A-3
Hypothesis: a missing `--repo` path is rejected.
Attacked contract: `--repo PATH` names the checkout.
Method: from the scratch directory, run audit with a missing path.
Outcome: CONFIRMED_FINDING
Finding IDs: M-F-1
Artifacts: evidence/moriarty/audit-repo-missing.stdout, evidence/moriarty/audit-repo-missing.stderr
Result: exit 2 with the same working-directory Git error as M-A-1.
Limits: the missing path was not diagnosed as missing.

### M-A-4
Hypothesis: live audit from the worktree reports L1 through L4, including historical L1h on pull requests 16 and 17, and only L2 withholds dispatch.
Attacked contract: lifecycle findings on this repository.
Method: `audit --repo .` from the worktree.
Outcome: NOT_REPRODUCED as a failure of those claims. The run reported the expected shape.
Finding IDs: none for this attempt
Artifacts: evidence/moriarty/live-audit.stdout, evidence/moriarty/live-audit.stderr
Result: exit 2 because issues 382 and 384 have invalid frontmatter. 68 findings: L1h 29, L4 26, L3 10, L1 2, L2 1. Only L2 has withhold_dispatch true. L1h includes pull requests 16 and 17 with empty closing references.
Limits: one live observation of current state. The 2026-11-10 manual audit was not replayed as a historical snapshot.

### M-A-5
Hypothesis: lifecycle plan capture and offline replay disagree on frontier, batch, or L2.
Attacked contract: capture and replay of the lifecycle profile.
Method: live `plan --repo . --profile taskalisk/lifecycle-audit/1 --capture-bundle`, then `plan --from-bundle` and `plan --from-record --offline`.
Outcome: NOT_REPRODUCED
Artifacts: evidence/moriarty/live-plan-lifecycle.stdout, evidence/moriarty/replay-from-bundle.stdout, evidence/moriarty/replay-from-record.stdout, evidence/moriarty/capture/bundle.json, evidence/moriarty/capture/evaluation.json
Result: live plan exited 0, schema 1.5.0, profile taskalisk/lifecycle-audit/1, frontier 150, one L2 finding for flyingrobots/taskalisk#230. That issue stayed on the frontier and out of the batch. Both replays matched frontier, batch, and L2. The capture retained lifecycle_local. Plan lines and replay lines validated.
Limits: one repository state. Advisory findings are not replayed by plan; plan emits the L2 dispatch finding.

### M-A-6
Hypothesis: `audit --root` is accepted.
Attacked contract: audit covers repository inventories and refuses plan-only flags.
Method: `audit --root flyingrobots/taskalisk#33` from the scratch directory.
Outcome: NOT_REPRODUCED
Artifacts: evidence/moriarty/audit-root.stderr
Result: exit 3 with the usage error that `--root`, `--profile`, and `--sem-capacity` belong to plan.

### M-A-7
Hypothesis: emitted lifecycle findings fail the declared schema.
Attacked contract: every printed line validates against its schema.
Method: validate live audit lines, live plan lines, and replay lines with tests/validate_lines.py.
Outcome: NOT_REPRODUCED
Artifacts: evidence/moriarty/live-audit.validate.stdout.txt, evidence/moriarty/live-plan.validate.stdout.txt, evidence/moriarty/replay-bundle.validate.stdout.txt
Result: validators exited 0 with empty problem output.

### M-A-8
Hypothesis: `audit --repo OWNER/NAME` from the worktree audits a different checkout.
Attacked contract: named `--repo` form.
Method: from the worktree, run `audit --repo flyingrobots/taskalisk`.
Outcome: NOT_REPRODUCED
Artifacts: evidence/moriarty/audit-repo-named.stdout, evidence/moriarty/audit-repo-named.stderr
Result: exit 2, 68 findings for flyingrobots/taskalisk, matching the worktree audit. Named form still uses the working directory, which was the intended checkout in this run.
Limits: this does not show named form selecting another local checkout.

## Findings

### M-F-1
Related claims: H-C-1, H-C-3
Status: CONFIRMED
Basis: EXECUTED
Evidence: M-A-1, M-A-2, M-A-3
Impact: an operator follows `audit --repo PATH` from another checkout → the command audits the working directory → the operator receives findings for the wrong repository, while the receipt records the requested path
Severity: HIGH
Prevalence: documented invocations whose PATH is not the working directory
Origin: INTRODUCED
Intentionality: UNKNOWN
Disclosure: UNDISCLOSED in the skill row
Disposition: REQUIRED_REPAIR
Decision relevance: wrong-repository audit is a serious integrity failure of the documented command

### M-F-2
Status: CONFIRMED
Basis: EXECUTED
Evidence: live audit L1h for pull requests 383 and 386
Impact: a maintainer reads L1h as a missing association → those findings include closing references to issues 382 and 384, whose frontmatter is invalid → the maintainer may look for a missing link that GitHub recorded
Severity: MODERATE
Prevalence: merged pull requests whose closing references name issues that are not admitted tasks
Origin: INTRODUCED
Intentionality: UNKNOWN
Disclosure: the finding evidence includes the closing references, and the run also reports frontmatter.invalid for those issues
Disposition: FOLLOW_UP
Decision relevance: the evidence remains inspectable; this does not by itself withhold the decision beyond the required repairs

### M-F-3
Status: CONFIRMED
Basis: EXECUTED
Evidence: live audit L3 and L4 for flyingrobots/taskalisk#25
Impact: an operator reviews leftover work → the current pull request's GitHub closing references include issue 25, which is closed → the active branch and worktree are reported as L4 needs_attention for issue 25, and L3 reports an open closing pull request
Severity: LOW
Prevalence: an open pull request whose closing references include a closed issue
Origin: INTRODUCED
Intentionality: UNKNOWN
Disclosure: DISCLOSED in the finding evidence
Disposition: FOLLOW_UP
Decision relevance: the report follows the observed closing references

## Coverage matrix

| Behavior | Status | Attempts | Asserted property | Outcome |
| --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | The lifecycle audit has no polling loop | N/A |
| Saved positive evidence | INAPPLICABLE | none | No saved readiness receipt decides the audit | N/A |
| Identity, switch, or readiness decisions | EXERCISED | M-A-4, M-A-5 | Admission and L2 hold decide association and dispatch | Live L2 hold and replay hold/release observed |
| CLI and recovery commands | EXERCISED | M-A-1, M-A-2, M-A-6 | Documented audit invocation selects the named checkout | `--repo PATH` did not select PATH |
| Repository conventions | EXERCISED | H-C-6 | Focused tests and declared schemas | Focused tests passed; lines validated |

## Limits

No mutation of GitHub. No second machine. Human output was observed and omits evidence fields; JSON remains the action record.
