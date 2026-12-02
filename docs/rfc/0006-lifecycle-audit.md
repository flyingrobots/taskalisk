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

`audit` reports findings and evidence. It performs no GitHub or Git writes. `plan` applies L2 as a dispatch constraint. Dependency-ready frontier membership still follows graph prerequisites. The other lifecycle findings are advisory and can appear alongside dispatch decisions.

## Technical design

Use canonical issue references for associations. Match open pull requests through the existing trusted admission rules. Use `LocalRepository` for the inventory and exact-tip ancestry observations. Record the compared refs, tips, counts, closure reason, attribution and observation failures when they affect the result. Retain closing references and mention whether a relationship came from a commit-keyword close, a pull request's closing references, or another verified source. The checkout path is local display data. A preserved observation must explain a finding without requiring the original checkout.

The default planner and its existing replay records keep their current behavior. An explicit lifecycle-aware profile records the new observations and their effect on dispatch. Any required observation that cannot be obtained stays unavailable in diagnostics and replay. A local or remote object of uncertain provenance cannot justify a cleanup classification. For a closed task, `removable` requires a clean, unlocked linked worktree and proof that its tip is reachable from an authorized remote ref or that its work was merged. Report dirty, locked, detached, missing, unreadable, or ambiguous worktrees as `needs attention`. Always protect the main worktree.

## Verification and rollout

Give each rule a passing and failing fixture. Recreate the two merged PRs without closing references using trusted synthetic observations and verify the same finding on the public PR records. Exercise a merged clean worktree, an unpushed worktree, a dirty worktree, and a missing ancestry observation. A local branch that is ahead of the configured base must enter the frontier if its prerequisites permit it and be excluded from dispatch until a trusted PR is present. Exercise a parked draft PR and a PR ready for review. Capture and replay the effective input set before enabling the lifecycle-aware profile in ordinary planning.

## Rules for separate review

- L1 and L1h need a stable scope for retrospective PRs. The draft starts with a bounded inventory and records its time range. The meaning of a non-closing issue association needs an explicit rule.
- L3 needs a table of accepted evidence by task type, including a maintainer decision, a research artifact, a code change, abandonment, and an issue closed by a commit keyword. The public ADR states the requirement and leaves those witnesses unspecified.
- L4 needs a rule for squash-merged work whose former commit tips are no longer reachable and whose original patch equivalence cannot be replayed. Until that rule has evidence, such worktrees need attention.
