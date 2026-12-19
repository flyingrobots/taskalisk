# 0006. Generated writes are exempt from propose-then-apply

Status: Accepted. Decided by the owner on 2026-11-28, after round 1 of counsel. Supersedes decision 20 of 0003. Agent-written.

## Context

[The Taskalisk skill](../SKILL.md) requires that an agent proposes every issue write and applies it only after the owner approves. The rule protects writes that carry judgement, such as an edge edit. A view that needed approval on every update would be stale between approvals, which is the failure the views exist to prevent.

A generated view is the output of an approved transformation over validated inputs: the frontmatter, GitHub state, and admitted pull request observations. The owner approves the transformation and its target once. A reviewer can and should inspect the output when the renderer changes.

## Decision

The configured publisher may update the designated generated comment of an enrolled container in the home repository, using validated view inputs and an approved renderer, without a proposal for each update.

The exemption covers nothing else. These stay propose-then-apply:

1. Enrolling a container, which creates its comment and adds the link to its body.
2. Any edit to frontmatter or to human text.
3. Any other comment.
4. Membership changes, closing, and pinning.
5. A change of renderer version, which needs an explicit run (decision 0007).

## Consequences

- Views stay current without a person in the loop.
- The boundary is the control, so it must be tested: the publisher writes only comments it is enrolled for.
- The exemption is in force. `AGENTS.md` records that the configured publisher `taskalisk views publish` may update the designated generated comment of an enrolled container without a proposal for each update. Enrolment, frontmatter and human-text edits, other comments, membership, closing, pinning, and a renderer-version change stay propose-then-apply.
