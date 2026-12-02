---
title: Native milestones
summary: Pair GitHub milestones with Taskalisk umbrella issues, completion gates and generated views.
type: decision
visibility: public
status: draft
created: 2026-12-02T00:01:09-08:00
related: ['flyingrobots/taskalisk#140', ../views.md, 0002-completion-evidence.md]
---

# RFC 0001. Native milestones

## Summary

A maintainer can enroll a native GitHub milestone in Taskalisk, follow its progress in an umbrella issue, and depend on its acceptance from another task. A close-milestone task supplies the acceptance gate. The generated dependency graph and Kanban board live in separate comments on the umbrella.

## Design proposal

GitHub owns membership. Adding or removing a GitHub milestone assignment adds or removes the task from the corresponding views. A task can compile without milestone membership. A maintainer enrolls each milestone explicitly and can link an existing umbrella or create one. The umbrella may carry a `milestone` label for discovery.

A task can name the close-milestone issue directly in `.blocked_by`. It can also name the enrolled umbrella, which resolves to the same gate. A prerequisite on the gate holds milestone acceptance. Each member declares any prerequisites that should hold its own work. If schema publication is required for a release but release notes can proceed independently, the close task depends on schema publication and the notes task stays eligible.

A maintainer accepts a milestone through the close task. Acceptance requires its explicit prerequisites and current members to be settled. A canceled member requires an explicit acknowledgment that removing its scope is acceptable. A deleted or unreadable required issue makes the basis incomplete. If a member reopens or a new unsettled member is added, downstream planning treats the gate as unsatisfied and reports the stale acceptance. The first version can report drift without reopening issues automatically. A valid acceptance can close the paired native milestone. Closing the native milestone directly while the gate remains open reports a mismatch.

Maintainers may add or move tasks from an enrolled umbrella through explicit commands. Adding an unassigned task and moving one from another milestone are separate operations. Participants can discuss progress in ordinary comments. Voting authority belongs to a separate design.

## Technical design

Pair an umbrella with a native milestone by stable repository and milestone identifiers. Record the umbrella issue, close-milestone issue, and the two generated comment IDs and expected author. Enrollment validates one-to-one bindings and puts links to the view comments in the umbrella. GitHub assignments supply the membership set at compilation, including closed tasks. Exclude the umbrella and the close task from the gate’s derived member prerequisites.

Resolve umbrella and direct gate references to the same node before cycle checking, reduction and readiness. Preserve the submitted reference as evidence for diagnostics. Combine a gate’s ordinary prerequisites with its derived member prerequisites and keep the gate out of the dispatch frontier. An unbound container keeps its existing behavior. A duplicate binding, missing gate, or cycle through membership fails with a finding. Explicit prerequisites from other repositories remain visible where Taskalisk can observe them under its trust policy.

Generate both views from the same observation. The DAG shows status colors, a legend, members in dependency order and external prerequisites in context. The Mermaid Kanban puts each member in one status column, including distinct completed and canceled states. An untrusted issue contributes only the information the existing view policy permits. Generated views and their change logs show observations and decisions. The evaluator excludes them from planning inputs and completion evidence. A view may link to the underlying evidence. [Existing view contract](../views.md)

One repository-scoped Actions writer handles issue, milestone and relevant PR changes, authorized commands, and scheduled reconciliation. It re-reads GitHub after admission. It checks the comment target and author, compares the rendered content, and patches each changed comment in place. Show the same observation identifier on both comments and a separate digest for each view. If one write fails, readers can see that the views are from different observations. The next run reconciles both from a fresh observation. Comment-triggered mutations require an explicit supported command and a fresh authorization check based on the repository trust model. Authorization to comment or edit one task alone grants no authority to move project work. Use the approved workflow identity and keep its publishing authority separate from issue-author trust.

Append a **Change log** table at the bottom of each generated Markdown surface that Taskalisk edits. Each row records the publisher, UTC time, reason and change. When the input identifies a triggering actor or operation, record it separately from the publisher. No-op refreshes add no row. Compare the generated view separately from its history so the clock cannot force a rewrite. For a write to GitHub metadata, record the same fields in the operation receipt without editing human issue text. Budget comment space for recent rows and link to retained receipts when older rows are rotated.

Use the existing view contract for target verification, trust, write budgets and pinned build provenance. This proposal revises its one-comment, observational-milestone and non-blocking-container assumptions for enrolled milestone umbrellas. Preserve existing containers and the ability to compile unassigned work. [Current view contract](../views.md)

### First acceptance policy

Use a human-first trial. An authorized maintainer records acceptance against a retained basis that identifies the milestone outcome and requirement revisions, member issues, explicit prerequisites, and any acknowledged cancellations or scope amendments. For an ordinary completed member, its GitHub closure is an observation. The maintainer attests that the member’s recorded outcome satisfies the obligation for this milestone. A cancellation acknowledgment attests that the scope may be removed.

Store the historical acceptance separately from current gate validity. If a required member reopens and later disappears from the current list, retain enough of the prior basis to explain that the obligation is unresolved. Require an authorized scope amendment or re-acceptance to release that obligation. A gate whose checks and member obligations are settled is ready for human acceptance and remains outside automatic dispatch.

### Contract changes

Identify the planning profile that supplies aliases, derived prerequisites and gate validity. Identify any frontmatter-format changes and view renderer versions separately. Retain all observations the evaluator actually uses, including bindings, membership, the acceptance basis, scope amendments, evidence and authorization. Replay uses the recorded evaluation identity and refuses an unsupported identity. Review changes to these contracts before the new readiness rules become authoritative. [Rust contract and replay](../decisions/0001-rust-issue-dag-contract.md)

| Surface | Inherited | Proposed or open |
| --- | --- | --- |
| Comment targets | Enrolled targets verified by ID and author | Two comments with shared observation identity and individual digests |
| Membership | Trusted issue discovery | Native home membership. External enrollment remains open |
| Dependencies | Explicit task prerequisites | Profile-scoped umbrella aliases and derived member prerequisites |
| Gate satisfaction | GitHub issue state is observed | Recorded acceptance evaluated against the current basis |
| Board | Markdown table | Mermaid Kanban, subject to rendering evidence |

_Table 1. Inherited and proposed contracts. Evaluate planning changes independently from renderer changes._ [Board decision](../decisions/0010-a-table-board-with-a-dependency-graph.md)

## Verification and rollout

Start with a manually assembled example in the Taskalisk repository. Pair a native milestone with an umbrella and a close task. Show a colored DAG with its legend in one comment and a Kanban in another. Preview or demonstrate a member move, a valid gate reference and a blocked gate before enabling automation.

Add fixtures for title changes, moves, reopened members, acknowledged cancellations, unreadable members, duplicate bindings and cycles. Compare a direct gate reference with an umbrella alias. Exercise unauthorized comments, omitted events, repeated refreshes, a failed second comment write and a native close with the gate open. Render both Mermaid views on GitHub before enrollment is enabled by default. Before the first profile controls readiness, retain a trial in which a maintainer accepts a milestone, a dependent becomes ready, a member reopens, and live evaluation and replay both explain why the closed gate is now unsatisfied. Continue the trial with removal or deletion of that member and a separately authorized scope amendment. Show why the two events have different effects. The rollout is independent of machine-checkable completion. [Completion evidence RFC](0002-completion-evidence.md)

## Open decisions

### Membership across repositories and organizations

A candidate model gives each milestone a canonical home repository. The umbrella, close-milestone task, and generated comments live there. The native GitHub milestone supplies home-repository membership. The umbrella can also name external members by qualified issue reference, such as `org/repo#123`. The close task would wait for every required member across both sets. An external prerequisite remains an edge. It counts as member work only if it was explicitly enrolled. [GitHub milestone API](https://docs.github.com/en/rest/issues/milestones)

Evaluate who can enroll an external issue, how to handle two milestones claiming the same issue, and how to keep a privately visible member from leaking through a public dashboard. The home publisher can update its own views. Remote writes require their own authority. If a required external member falls outside the trusted scope or becomes unreadable, hold acceptance and explain the missing evidence to an authorized maintainer.

Workstreams may span repositories or organizations too. Their tasks can still contribute to a milestone, and the workstream stays an ongoing grouping outside the milestone hierarchy and roadmap. Evaluate GitHub Projects later as a possible grouping or presentation surface. The hand-built release example can exercise the home-repository case before these choices are settled.

### Enrollment and lifecycle

Choose the binding and enrollment storage after checking compatibility with the tool-neutral issue-dag contract and offline replay. Specify the exact command syntax, receipt retention and how a stale acceptance is recorded for re-acceptance. The first release can then test these interfaces as part of the rollout.

A future RFC or ADR could declare which milestone it was written for and appear as a link on that milestone. The existing `related` metadata can carry explicit references today. Discovery, the field name and any generated backlink remain optional follow-up work.
