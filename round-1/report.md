# Current findings

Reviewed head: 59365153f2288db58f6f7738949ff830b1fc9b82
Decision: CHANGES_REQUIRED
Scope: full review of the lifecycle audit command, plan schema 1.5.0, skill claims, and doctor/help updates.

## Required repairs

### F-1 HIGH REQUIRED_REPAIR

`audit --repo PATH` ignores the supplied path and audits the working directory.

`execute` calls `audit::live` with the process working directory. `live` resolves the GitHub repository and opens Git from that directory. The skill row names `audit --repo PATH`.

From a scratch Git checkout whose origin is flyingrobots/issue-dag, `audit --repo` naming the taskalisk worktree returned L1h findings for flyingrobots/issue-dag. The receipt recorded the requested path. From a directory that is not a Git checkout, the same command failed because the working directory is not a Git repository. A missing path produced the same working-directory error.

Repair: honor `--repo PATH` for the lifecycle audit, using the same checkout rules as live plan, and add a test that runs `audit --repo PATH` from another working directory.

### F-2 MODERATE REQUIRED_REPAIR

L1h and L3 finding emission lack passing and failing finding fixtures.

L2 has hold and release fixtures. L4 has removable and needs-attention classifier fixtures. L1 has a local finding fixture. L1h tests parse closing references and do not assert an emitted L1h finding. L3 tests completion evidence outcomes and do not assert emitted L3 findings. Recorded acceptance asks that each invariant have a passing and a failing fixture.

Repair: add passing and failing finding fixtures for each lifecycle invariant, including an L1h case with empty closing references and a case with a trusted task association, and L3 cases for missing completion evidence and accepted completion evidence.

## Follow-ups

### F-3 MODERATE FOLLOW_UP

L1h is emitted when no closing reference names an admitted task, including merged pull requests whose closing references name issues with invalid frontmatter. Live L1h for pull requests 383 and 386 includes closing references to issues 382 and 384. Invalid frontmatter is reported separately.

### F-4 INFORMATIONAL FOLLOW_UP

The lifecycle finding schema carries allOf clauses that refer to review-finding fields. Current lifecycle findings still validate.

### F-5 LOW FOLLOW_UP

Human output prints rule, subject, and classification, and omits evidence. The JSON finding still carries evidence.

### F-6 LOW FOLLOW_UP

An open pull request whose closing references include a closed issue associates the current branch and worktree with that closed issue. The live audit associated feature/33-lifecycle-audit and its worktree with closed issue 25.

## Checks

Focused lifecycle tests passed. Live audit from the worktree with `--repo .` reported L1 through L4. Only L2 withheld dispatch. Lifecycle plan capture and offline replay agreed on frontier, batch, and L2 for this capture. Observed lines validated against declared schemas. CI success on this head is reported evidence.

## Path to READY

Honor `--repo PATH` for the lifecycle audit, and add passing and failing finding fixtures for each lifecycle invariant.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
