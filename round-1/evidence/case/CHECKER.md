# Decision check

Case: taskalisk-pr-451-59365153-r1
Head: 59365153f2288db58f6f7738949ff830b1fc9b82
Reviewer basis: SEQUENTIAL_SELF_CHECK
Prior exposure: the same agent wrote the sequential Watson, Holmes, and Moriarty passes, the Watson recall, and the draft case.
Author overlap: the reviewer did not author the pull request.
Plain voice: yes
Fresh checker: unavailable

## Materials examined

Draft case prepared from case.json, edition 46050c4d07c861ae73b06dbbe64ea27b4fc0a711807513c6c0444ea41311800f. Original testimony: WATSON_FIRST.md, HOLMES.md, MORIARTY.md, WATSON_REPAIRS.md. Underlying evidence reopened for this check: cli.rs lines 948-953 and 1020-1045, audit.rs lines 109-170, local.rs lines 39-63 and 205-250, closures.rs, lifecycle_audit.rs tests, lifecycle_history.rs tests, lifecycle_audit.rs CLI tests, lifecycle finding schema, human.rs lines 99-104, SKILL.md line 371, output README lifecycle section, issue #33 acceptance text as data, probe outputs for `--repo`, live audit, human output, and replay.

## Decision obligations

### O-1 documented audit path
Result: FAILS
Evidence: execute calls `crate::audit::live(run, arguments, cwd)`. `live` resolves the GitHub repository and opens Git from that directory. From a scratch Git checkout whose origin is flyingrobots/issue-dag, `audit --repo` naming the taskalisk worktree returned nine L1h findings for flyingrobots/issue-dag. The receipt argv named the taskalisk worktree, and resolved question.repo was the relative path to that worktree. From a non-checkout directory, the same command failed because the working directory is not a Git repository. A missing path produced the same working-directory error.
Decision relevance: the documented command `audit --repo PATH` does not select PATH.

### O-2 lifecycle findings and dispatch consequence
Result: HOLDS for the examined live run from the worktree with `--repo .`, with the coverage limits below.
Evidence: live audit from the worktree reported L1, L1h, L2, L3, and L4. Only the L2 finding for flyingrobots/taskalisk#230 had withhold_dispatch true. Lifecycle plan schema 1.5.0 kept #230 on the frontier and out of the batch. Offline replay from the captured bundle and from the record matched frontier, batch, and L2.
Limits: one repository state. The 2026-11-10 manual audit was not reconstructed as a historical snapshot.

### O-3 only L2 withholds dispatch
Result: HOLDS for source and the live findings observed.
Evidence: finding() sets withhold_dispatch from rule == "L2". Live findings other than L2 had withhold_dispatch false.

### O-4 command never deletes, closes, or opens anything
Result: HOLDS for declared effects and the help claim test.
Evidence: audit effects declare writes as an empty list. The help test asserts that declaration. Source inspection of the audit path found no GitHub or Git mutation calls.
Limits: this is not a full syscall trace.

### O-5 each invariant has a passing and a failing fixture
Result: FAILS
Evidence: L2 has hold and release fixtures in local.rs and the replay test. L4 has removable and needs-attention classifier fixtures. L1 has a local finding fixture when the branch is unassociated. L1h tests parse empty closing references and do not assert an emitted L1h finding. L3 tests completion_evidence outcomes and do not assert emitted L3 findings. Issue #33 acceptance, used as recorded criteria, asks that each invariant have a passing and a failing fixture.

### O-6 declared schemas
Result: HOLDS for the observed lines.
Evidence: live audit, live plan, and replay lines validated. Help declared the lifecycle finding schema. The lifecycle finding schema requires the fields the command emits.

### O-7 CI green on this head
Result: HOLDS as reported evidence.
Evidence: check runs for this head completed with SUCCESS, including the Rust workspace and changelog checks. The full workspace suite was not rerun in this case.

## Material reassurances

### R-1 audit --repo . from the target checkout
Result: HOLDS
Evidence: live audit from the worktree with `--repo .` produced lifecycle findings for flyingrobots/taskalisk. Named `--repo flyingrobots/taskalisk` from the same worktree also audited flyingrobots/taskalisk, because the working directory was that checkout.

### R-2 L1h historical examples
Result: HOLDS for the current live run.
Evidence: L1h included pull requests 16 and 17 with empty closing references.

### R-3 skill claim test
Result: HOLDS for the claim it actually checks.
Evidence: skill_claim_audit_lines calls the help test. It does not run `audit --repo PATH`.

## Required repairs

### F-1
Result: HOLDS as REQUIRED_REPAIR
Adverse-consequence check: CONFIRMED. The impact chain names a violation of the documented `--repo PATH` command and a wrong-repository report, which is a loss of integrity of the audit result. Severity HIGH is supported by that integrity failure.
Proposed repair W-R-1 and W-R-2: resolve the audit checkout with the same `--repo` rules used by live plan, and add a test that runs `audit --repo PATH` from another working directory. These repairs address the finding. They remain PROPOSED. They do not invent a guarantee beyond the documented path.

### F-2
Result: HOLDS as REQUIRED_REPAIR
Adverse-consequence check: CONFIRMED. The impact chain names a violation of the recorded acceptance that each invariant has a passing and a failing fixture. Severity MODERATE is supported as a bounded test gap.
Proposed repair W-R-3: add passing and failing finding fixtures for each lifecycle invariant, including L1h and L3 emission. This repair addresses the finding. It remains PROPOSED.

## Probe dispositions

### P-1 / W-P-1
Result: HOLDS as MINIMIZE_THEN_PROMOTE, still PROPOSED.
The wrong-repository result is the regression a maintained test should catch. The extracted test is not yet written, so it is not validated. This does not block CHANGES_REQUIRED.

### P-2 / W-P-2
Result: HOLDS as MINIMIZE_THEN_PROMOTE, still PROPOSED.
The documented path should work when the working directory is not the checkout. Same validation limit as P-1.

### P-3 / W-P-3
Result: HOLDS as ARCHIVE.
The live capture is case evidence. The maintained replay test already covers hold and release on a fixture.

### P-4 / W-P-4
Result: HOLDS as ARCHIVE.
The live run depends on current GitHub state.

### P-5 / W-P-5
Result: HOLDS as ARCHIVE.
Validation of case output is evidence.

## Follow-up findings

F-3 HOLDS as FOLLOW_UP. Live L1h for pull requests 383 and 386 includes closing references to issues 382 and 384. Invalid frontmatter is reported separately. This does not add a required repair beyond F-1 and F-2.

F-4 HOLDS as FOLLOW_UP. The lifecycle finding schema allOf clauses refer to review-finding fields. Current lifecycle findings still validate.

F-5 HOLDS as FOLLOW_UP. Human output prints rule, subject, and classification, and omits evidence. JSON remains the action record.

F-6 HOLDS as FOLLOW_UP. The current branch and worktree are associated with closed issue 25 through GitHub closing references on the open pull request. The report follows the observed closing references.

## Decision

Draft decision: CHANGES_REQUIRED.
An open HIGH finding prevents READY. The defect is repairable, and `audit --repo .` from the target checkout still produces a report, so the decision is not BLOCKED. Decision-critical evidence for F-1 and F-2 is present. Path to READY: F-1 and F-2.

Recommendation: issue as drafted.

Coverage limits that remain visible: sequential labeled passes, not fresh investigator contexts. Fresh blind code pass was not performed because this is the first examination of this head and no material code revision was reviewed after earlier findings. Full workspace tests were not rerun here. Merge of #431 and a later refresh from main are outside this decision.

No seeded cross-examination was assigned.
