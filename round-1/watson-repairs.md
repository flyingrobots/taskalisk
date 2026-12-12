# Watson recall

Case: taskalisk-pr-451-59365153-r1
Head: 59365153f2288db58f6f7738949ff830b1fc9b82
Phase: recall after frozen first deposition, Holmes testimony, Moriarty testimony, and provisional findings
Plain voice: yes
Context: same agent, new-context recall is not claimed as a fresh reader

## Repair menu

### W-R-1
Finding IDs: F-1
Type: CODE
Concrete edit: resolve the audit checkout with the same `--repo` rules used by live plan, and pass that directory to `audit::live`. Reject a path that is neither an existing checkout nor a supported named repository, using the existing `--repo` error.
Audience: operators and agents that follow `audit --repo PATH`
Rationale: the documented command names a path, and the executed command audits the working directory.
Effort: small, assuming live_home can be reused without changing plan behavior
Disposition: REQUIRED_REPAIR
Scope: THIS_CHANGE
Dependencies: none
Acceptance check: from another Git checkout, `audit --repo PATH` reports the named checkout; from a non-checkout directory, the same command reports the named checkout; a missing path is refused as a `--repo` error
Validation: PROPOSED

### W-R-2
Finding IDs: F-1
Type: TEST
Concrete edit: add a test that runs `audit --repo PATH` from a different working directory and asserts the audited repository and local Git state come from PATH.
Audience: maintainers
Rationale: the current claim test checks help output only.
Effort: small
Disposition: REQUIRED_REPAIR
Scope: THIS_CHANGE
Dependencies: W-R-1
Acceptance check: the test fails on the current head and passes after the path is honored
Validation: PROPOSED

### W-R-3
Finding IDs: F-2
Type: TEST
Concrete edit: add passing and failing finding fixtures for L1, L1h, L2, L3, and L4, including an L1h case with empty closing references and a case with a trusted task association, and L3 cases for missing completion evidence and accepted completion evidence.
Audience: maintainers
Rationale: recorded acceptance asks for a passing and a failing fixture for each invariant.
Effort: medium
Disposition: REQUIRED_REPAIR
Scope: THIS_CHANGE
Dependencies: none
Acceptance check: each invariant has a fixture that emits the finding and a fixture that does not
Validation: PROPOSED

### W-R-4
Finding IDs: F-3
Type: CODE
Concrete edit: report L1h only when the merged pull request lacks a closing reference to a task, and keep invalid frontmatter on the existing error path.
Audience: maintainers reading L1h
Rationale: pull requests 383 and 386 carry closing references, so calling them missing associations is misleading.
Effort: small
Disposition: FOLLOW_UP
Scope: FOLLOW_UP
Dependencies: none
Acceptance check: a merged pull request that closes an issue with invalid frontmatter is not reported as a missing association
Validation: PROPOSED

### W-R-5
Finding IDs: F-4
Type: DOC
Concrete edit: remove the lifecycle finding schema allOf clauses that refer to review-finding fields.
Audience: schema consumers
Rationale: those clauses do not describe lifecycle findings.
Effort: small
Disposition: FOLLOW_UP
Scope: FOLLOW_UP
Dependencies: none
Acceptance check: the schema still accepts current lifecycle findings and no longer mentions review adjudication fields
Validation: PROPOSED

## Probe triage

### W-P-1
Originating attempt: M-A-2
Intended contract: `audit --repo PATH` audits PATH
Disposition: MINIMIZE_THEN_PROMOTE
Rationale: the wrong-repository result is the regression the missing test should catch
Proposed suite: crates/taskalisk/tests/lifecycle_audit.rs
Linked repairs: W-R-2
Validation: PROPOSED
Remaining work: extract a fixture that does not depend on live GitHub if the command can be driven with the fake forge; otherwise keep a bounded CLI test

### W-P-2
Originating attempt: M-A-1
Intended contract: `audit --repo PATH` audits PATH from a non-checkout directory
Disposition: MINIMIZE_THEN_PROMOTE
Rationale: the documented path should work when the working directory is not the checkout
Proposed suite: crates/taskalisk/tests/lifecycle_audit.rs
Linked repairs: W-R-2
Validation: PROPOSED

### W-P-3
Originating attempt: M-A-5
Intended contract: lifecycle capture and replay preserve frontier, batch, and L2
Disposition: ARCHIVE
Rationale: the live capture is case evidence; the maintained replay test already covers hold and release on a fixture
Validation: the case replay matched; the maintained test was not mutated

### W-P-4
Originating attempt: M-A-4
Intended contract: live audit reports lifecycle findings
Disposition: ARCHIVE
Rationale: the live run depends on current GitHub state and is investigative evidence

### W-P-5
Originating attempt: M-A-7
Intended contract: emitted lines validate
Disposition: ARCHIVE
Rationale: validation of case output is evidence, not a new maintained suite

## Audiences

Operators need the path repair before they can trust `audit --repo PATH` from another directory. Maintainers need the fixture repair before the recorded acceptance is met. Schema consumers can read current findings; the leftover schema clauses are a follow-up. Nothing-to-do is not supported while F-1 and F-2 remain open.
