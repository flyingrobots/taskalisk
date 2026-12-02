---
title: From feature proposal to a Taskalisk milestone
summary: Propose a skill that turns a reviewed feature design into a milestone, an issue DAG, and verifiable acceptance requirements.
type: decision
visibility: public
status: draft
created: 2026-12-02T00:20:07-08:00
related: [0001-native-milestones.md, 0002-completion-evidence.md]
---

# RFC 0004. From feature proposal to a Taskalisk milestone

## Summary

A feature-design skill would guide a maintainer from an idea to a reviewed RFC and approved delivery plan. During the interview it would capture domain vocabulary, decisions and candidate tasks. After review it would record durable decisions, turn the agreed work into a Taskalisk DAG, and group related issues under a milestone where appropriate.

## Design proposal

Treat the RFC as the review point for the feature’s behavior and technical proposal. Keep a draft task list during grilling because a preliminary split can expose hidden prerequisites and help reviewers see the cost of the design. Publish implementation issues after the RFC has been reviewed and the maintainer approves the issue plan. A narrowly scoped research issue can come earlier when it is needed to answer a question that blocks review.

| Stage | Work | Output |
| --- | --- | --- |
| Model the domain | Read the glossary and existing design, work through concrete cases, and settle vocabulary with the maintainer | Proposed glossary changes and representative examples |
| Explore and draft | Grill the maintainer on unresolved choices and capture decisions and candidate tasks as they emerge | Draft RFC with a design proposal, technical design and verification plan |
| Review the proposal | Resolve review feedback, including scope, trade-offs and open questions | Reviewed RFC with its accepted scope and remaining work |
| Record decisions | Write an ADR for each consequential, durable decision that needs its own rationale or supersedes a prior decision | ADRs linked to the RFC and glossary |
| Plan delivery | Reuse existing issues where possible, split work into independently verifiable outcomes, and compile a provisional DAG | Exact issue drafts, prerequisites, estimates and milestone membership |
| Publish the plan | Obtain approval of the exact tracker changes, apply them through Taskalisk and compile the live graph | Tracked tasks, a verified frontier, and a linked milestone when the work needs one |

_Table 1. Feature design and delivery stages. Candidate tasks inform review before committing tracker changes._

Keep candidate tasks in one backlog section of the draft RFC, grouped by proposed milestone. If discussion is already happening on an enrolled umbrella, use one brainstorming comment and link it from the RFC. Each entry can record an expected outcome, the requirement that prompted it and any proposed prerequisites. For candidates, milestone association is context. Only a promoted issue gets native milestone assignment and enters progress counts.

Candidate tasks carry no issue-dag frontmatter or live dependency edges. A draft DAG can model proposed ordering for review. After approval, promote selected candidates to tasks by reusing or filing issues and recording their accepted dependencies. Unselected candidates can remain in the RFC for later discussion.

Small changes can use an existing issue or a short decision record when there is no design to review separately. An accepted RFC can also yield tasks directly when there is no durable decision that warrants an ADR.

## Technical design

Compose the existing domain-modeling, grilling and Taskalisk workflows in one skill. Carry forward a short decision log keyed to RFC sections so late changes can identify their affected issue drafts. Link the approved issue bodies to the applicable RFC and ADRs. Use the glossary for agreed terms, the RFC for the proposal and its review, and ADRs for durable decisions. The published graph records ordering in Taskalisk frontmatter. Native milestone grouping can use the capability proposed in RFC 0001 when available. Use the current container convention in the meantime. [Native milestones](0001-native-milestones.md)

During issue planning, make each required acceptance and Definition of Done item explicit. Identify whether it needs machine evidence or an authorized human attestation. For machine evidence, check whether an approved verifier can observe the resource, evaluate the assertion, and provide evidence for the task’s relevant revision or environment. Record unknown support as a question in the plan.

For example, an acceptance requirement might say that a row with key `XYZ` exists after applying a migration in a test database. If an approved verifier already checks the condition against the right test environment, the task can use it directly. Otherwise, propose a task such as **Add a read-only fixture database assertion**. Make automated acceptance depend on that capability when the check is required. If feature implementation can proceed independently, allow it to run in parallel and put the prerequisite on the verification or completion task. If human verification is acceptable, record that choice explicitly in the RFC and issue.

Keep proof infrastructure separate from feature code when it is reusable. A verifier should receive a structured assertion, scoped access and a known target. It must distinguish an absent row from an unavailable database. Issue prose cannot supply executable checks or credentials. The skill can plan evidence dependencies before Taskalisk can enforce them automatically. [Completion evidence](0002-completion-evidence.md)

## Verification and rollout

Trial the skill design on the native milestone example. Trace two terms to the glossary, one accepted decision to an ADR, and two implementation tasks to their RFC requirements. Verify that a change in review updates the candidate backlog and provisional graph while live task counts and readiness stay fixed. Compile the resulting draft DAG with Taskalisk before seeking write approval.

Test one acceptance item with an existing verifier, one that needs a capability task, and one requiring human judgment. Verify that the capability task holds only the work that requires its evidence. Record where the trial needed judgment and use that to refine the skill before publishing it.

## Open decisions

Decide where the skill should live and how it should turn an RFC review outcome into an approved publication plan. Determine how draft work is stored between sessions and how the skill discovers which verification capabilities are already available. Leave the verifier protocol and automatic issue closure to RFC 0002.
