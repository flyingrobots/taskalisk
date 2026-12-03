---
title: Taskalisk lifecycle audit
summary: Observe whether issues, pull requests, branches, and worktrees satisfy the accepted lifecycle rules.
type: proposal
status: draft
visibility: public
created: 2026-12-02
related:
  - flyingrobots/taskalisk#33
---

# RFC 0006 · Lifecycle audit

## Summary

Maintainers need a read-only explanation of missing issue links, work in progress without a pull request, missing completion evidence, and leftover worktrees or branches. The [accepted lifecycle decision](../decisions/0001-rust-issue-dag-contract.md#1-four-lifecycle-rules-enforced-by-detection--decided) names four rules. This draft makes their observations and consequences explicit. The manual audit cited by the decision gives two examples of merged pull requests with no task link and two examples of leftover worktrees. The published ADR is the basis for this proposal.

## Design proposal

| Rule | Evidence | Consequence |
| --- | --- | --- |
| L1 | A current pull request doing task work has a trusted association to a Taskalisk task. | Report an absent or uncertain association. |
| L1h | A merged pull request had a task association, observed through GitHub's closing references or retained evidence. | Report the historical gap. GitHub PRs #16 and #17 provide public examples. |
| L2 | A recognized open task branch contains commits beyond the configured base and has no trusted open pull request. | Withhold that task from dispatch under the lifecycle-aware planning profile. An open draft PR plus `.deferred` shows the parked state. A ready-for-review PR also supplies the open association. |
| L3 | A closed task has evidence appropriate to its task type, or an authorized abandonment. | Report completion evidence or abandonment evidence as unavailable when required facts cannot be established. |
| L4 | A branch or worktree belongs to a closed task and has been left behind after the work was pushed or merged. | Report `removable` when the local work is accounted for and removal has no ordinary Git precondition outstanding. Otherwise report `needs attention`. |

_Table 1. Lifecycle findings, their evidence, and their planning consequences._

`audit` reports findings and evidence. It performs no GitHub or Git writes. Under the proposed lifecycle-aware profile, `plan` applies L2 as a dispatch constraint. Dependency-ready frontier membership still follows graph prerequisites. The other lifecycle findings are advisory and can appear alongside dispatch decisions. When a branch has commits beyond the base and the required open-PR inventory is unavailable, the planner keeps the task in the frontier if its dependencies permit, withholds it from dispatch, and reports the unavailable observation. A confirmed L2 violation requires an available inventory.

## Technical design

Use canonical issue references for associations. Match open pull requests through the existing trusted admission rules. Use `LocalRepository` for the inventory and exact-tip ancestry observations. Record the compared refs, tips, counts, closure reason, attribution and observation failures when they affect the result. Retain closing references and mention whether a relationship came from a commit-keyword close, a pull request's closing references, or another verified source. The checkout path is local display data. A preserved observation must explain a finding without requiring the original checkout.

[ADR 0001, Decision 5](../decisions/0001-rust-issue-dag-contract.md#5-three-identities-and-an-evaluation-record--decided) assigns lifecycle consequences to the planning profile. The existing default profile and its replay records keep their current behavior. The proposed lifecycle-aware profile records the new observations and their effect on dispatch. Making that profile the default requires a separate rollout decision after capture and replay verification. Any required observation that cannot be obtained stays unavailable in diagnostics and replay. A local or remote object of uncertain provenance cannot justify a cleanup classification. For a closed task, a branch or worktree can be marked `removable` only when its tip is reachable from an authorized remote ref or there is proof its work was merged. A linked worktree also needs to be clean, unlocked, and attached to the recognized task branch. Report dirty, locked, detached, missing, unreadable, or ambiguous worktrees as `needs attention`. Always protect the main worktree. A leftover branch can be marked `removable` when the worktree inventory confirms no worktree has it checked out. A checked-out branch or unavailable worktree inventory requires attention.

## Verification and rollout

Give each rule a passing and failing fixture. Recreate the two merged PRs without closing references using trusted synthetic observations and verify the same finding on the public PR records. Exercise a merged clean worktree, an unpushed worktree, a dirty worktree, and a missing ancestry observation. Include an accounted-for branch with no checkout and the same branch checked out in a linked worktree. A local branch that is ahead of the configured base must enter the frontier if its prerequisites permit it and be excluded from dispatch until a trusted PR is present. Exercise a parked draft PR and a PR ready for review. Capture and replay the effective input set before enabling the lifecycle-aware profile in ordinary planning.

### Observations for the first fixtures

Git and GitHub already expose the individual inputs for several fixtures. A read-only check on 2026-12-02 used `git rev-list --left-right --count BASE...HEAD` and GitHub's `closingIssuesReferences`. The counts below are base-only and branch-only commits. `7c78f9d` was the observed `origin/main` tip.

| Case | Recorded observations | Expected assertion |
| --- | --- | --- |
| Historical PRs [#16](https://github.com/flyingrobots/taskalisk/pull/16) and [#17](https://github.com/flyingrobots/taskalisk/pull/17) | Both merged. GitHub returns an empty closing-reference list for each. | L1h can identify the missing closing relationship. Any other kind of task association needs its own evidence. |
| Open draft PR [#175](https://github.com/flyingrobots/taskalisk/pull/175) | Head `7349727`, counts `135 / 1`, closing reference to #6. | An admitted open draft PR supplies the association for L2. A separate Taskalisk deferral still requires its own observation. |
| Open PR ready for review [#183](https://github.com/flyingrobots/taskalisk/pull/183) | Head `066fe94`, counts `0 / 5`, closing reference to #5. The same head compared to the checkout's older local `main` at `9c45e22` gives `0 / 226`. | An admitted open PR supplies the association after it leaves draft. Replay must use the captured base commit and head commit to preserve the counts. |
| Missing branch revision | Comparing the same base to a deliberately nonexistent revision failed. | Represent the ancestry read as unavailable. Reserve zero branch-only commits for a successful comparison. |

_Table 2. Live observations for historical association and dispatch fixtures. The fixture assertions describe proposed evaluation behavior._

For a negative L2 fixture, retain the branch and verified ancestry observations from #175 and substitute an available open-PR inventory with its associated PR absent. The expected result is an L2 dispatch hold. A second fixture should make the inventory unavailable and verify that the task stays in the frontier, is withheld from dispatch, and reports the missing observation. Capture and replay both fixtures and compare the dispatch decisions and explanations. These fixtures require no changes to GitHub.

## Rules for separate review

- L1 and L1h need a stable scope for retrospective PRs. The draft starts with a bounded inventory and records its time range. The meaning of a non-closing issue association needs an explicit rule.
- L3 needs a table of accepted evidence by task type, including a maintainer decision, a research artifact, a code change, abandonment, and an issue closed by a commit keyword. The public ADR states the requirement and leaves those witnesses unspecified.
- L4 needs a rule for squash-merged work whose former commit tips are no longer reachable and whose original patch equivalence cannot be replayed. Until that rule has evidence, such worktrees need attention.
