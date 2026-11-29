# 0005. The publisher uses the workflow token, with no trust entry

Status: Accepted. Decided by the owner on 2026-11-28, after round 1 of counsel ([ledger](decisions-ledger.md)). Supersedes decision 16 of [0003](0003-milestone-and-roadmap-upkeep.md). Agent-written.

## Context

The threat model's C1 policy checks every editor of an issue body, and trusts a bot only through an explicit `--trust` entry. Under body publishing, the sync job would edit bodies, so its identity would need such an entry. The default identity, `github-actions[bot]`, is shared by the repository's workflows, so trusting it would trust more than the sync job. ADR 0003 therefore leaned towards a dedicated GitHub App.

Counsel showed in round 1 that the App was overstated. It needs no server, but its key is a stored, long-lived secret, and its edits may start new workflow runs, where edits made with `GITHUB_TOKEN` do not.

[0004](0004-views-live-in-a-generated-comment.md) removed the question. Comments are not compiler input. A publisher that writes only its own comment never appears in a body's edit history.

## Decision

The publisher authenticates with the workflow's `GITHUB_TOKEN`. No identity is added to the trust allowlist for it, and the trust gate does not change.

1. The workflow's permissions are `contents: read`, `issues: write` and `pull-requests: read`.
2. No GitHub App is registered, and no key is stored.
3. The publisher writes only the designated generated comments of enrolled containers.

## Consequences

- The token expires with the job, and there is no credential to rotate.
- The publisher's writes do not start new workflow runs, so the sync job cannot trigger itself.
- The publisher cannot write to another repository. Cross-repository publishing would reopen this decision.
- If views ever move back into issue bodies, this decision is void, and a trust decision is needed first.

## Clarification

"Comments are not compiler input" in *Context* is too broad. [0001](0001-rust-issue-dag-contract.md) allows a trusted completion comment for some task types under the `/3` profile. The rule this decision relies on is narrower: the designated generated view comments are excluded from planning and from completion evidence. The owner ratified this wording on 2026-11-28 with the round 3 rulings ([decision rulings](decision-rulings.md), section 5).
