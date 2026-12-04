---
title: Preserve Taskalisk graphs across verified repository moves
status: accepted
date: 2026-12-03
source: RFC 0008
---

# ADR 0016. Preserve Taskalisk graphs across verified repository moves

Taskalisk will preserve the meaning of an existing GitHub issue graph through a verified repository rename or transfer. An explicit planning profile will interpret approved historical names using the repository’s numeric GitHub ID and its current qualified name. Plans will display current addresses. Existing issue bodies can keep their authored references.

Today, a qualified address such as `owner/repo#42` serves as both a locator and a graph reference. Moving a repository changes the locator while leaving the work graph intact. Redirects help locate a repository, but a redirect can disappear when the old name is reused. Taskalisk needs independent evidence of continuity and explicit approval to operate at the destination.

This decision governs the [Transparent Repository Moves milestone](https://github.com/flyingrobots/taskalisk/milestone/1) and [Taskalisk #204](https://github.com/flyingrobots/taskalisk/issues/204). The initial live candidates are `flyingrobots/taskalisk` and `flyingrobots/issue-dag`, moving to the `taskalisk` organization. Each move requires its own authorization and cutover evidence.

## MUST

- **Record identity before the move.** Capture provider, canonical qualified name and numeric repository ID from the GitHub adapter before moving. Existing trusted evidence may substitute if it directly establishes the identity previously associated with the historical name. A current redirect alone is insufficient.
- **Require explicit adoption.** An alias in trusted operator settings binds a provider, historical qualified name, expected repository ID and approved current qualified name. The operator separately approves the destination’s discovery and read scope. Treat alias approval as permission to interpret a name.
- **Verify live destinations directly.** On every fresh live evaluation using an alias, verify the approved destination’s canonical address and ID and check the historical name for reuse. Accept an observed redirect to the verified repository or a definitive absence of the old name. Treat ambiguous absence, including access-masked responses, as unresolved. Reject a historical name now bound to another ID, an unverified destination, a changed destination address, or insufficient observations.
- **Require direct mappings.** Reject conflicting aliases and chains before graph admission. After a subsequent move, approve each supported historical spelling directly against the latest canonical name and the same repository ID. Match repository names using the provider’s comparison rules and preserve the spelling authored by the user.
- **Canonicalize at the planning boundary.** Apply the mapping to the home repository, explicit roots, and qualified references in `.id`, `.blocked_by` and `.children`. Fetch and admit the expected issue number in the verified repository and require an issue object. Preserve the existing transferred-issue rule for an individual issue moved out of that repository.
- **Deduplicate before evaluation.** Collapse old and current references to one node before checking self-identity, cycles, readiness, rank and dispatch selection. Preserve authored strings and their source locations as provenance. A conflicted or unresolved required reference cannot make a dependent ready or produce an executable plan for the affected work.
- **Preserve evaluation order across a move.** For a fixed set of graph inputs and equivalent policy observations, require identity-mapped rank and batch order to agree, including cases where the move changes lexical ordering of qualified names. Renew the baseline under the alias-capable profile before cutover so both sides use the same tie-break rules.
- **Apply destination policy at the point of use.** Discovery and issue reads require current authorized scope. Admission applies current editor trust and review attribution rules. Linked PR checks, preflight, writes and dispatch use the verified identity and current destination authorization, execution scope and branch rules. Revalidate before a write or dispatch and refuse the operation if the path cannot consume verified identity or if the approved address, identity or relevant authority has changed since planning.
- **Version interpretation and replay inputs.** Add an explicit alias-capable planning profile under ADR 0001 and preserve legacy profiles, stored artifacts and issue-dag/2 syntax. Audit the observation bundle, evaluation record and finding schemas and version any format that cannot represent the required evidence.
- **Capture enough to reproduce success and refusal.** Retain the exact profile, approved alias set, baseline and live identity observations, canonical issue observations, scope and trust inputs used by the evaluation, reference provenance and unresolved observations. Replay consumes the captured inputs offline and reproduces the recorded graph or findings. Missing required evidence and unsupported profiles fail explicitly. Replay confers no live authority.
- **Settle claims before cutover.** Pause dispatch and drain or explicitly settle claims for affected work before resuming. An alias changes reference resolution only. Claim ownership, leases and in-flight side effects continue to use their existing contracts.

## SHOULD

- Make `taskalisk doctor` the read-only discovery and baseline workflow. Start with the home repository and authorized roots, traverse admitted reference fields including closed cross-repo prerequisites and container membership, and report out-of-scope names without following them. Local Git remotes can supply candidate names.
- Show the historical and observed addresses, expected and observed repository IDs where available, affected issue fields and a specific finding for unchanged, verified move, missing prior identity, unavailable destination, ambiguous observation or old-name reuse. A proposed alias should be ready for an operator to review.
- Display canonical addresses in plans and retain authored spellings and resolution evidence in diagnostics and captures. Correlate baseline and post-move graphs by provider, repository ID and issue number.
- Publish comparison receipts with the baseline and candidate capture IDs, alias approvals, graph equivalence verdict and any separate destination policy findings. Report a policy refusal even when the structural comparison passes.

## COULD

- Add a shared approval source once its reviewers, trust roots, update history and revocation model are defined. Trusted operator settings are the initial authority.
- Expose a stable public issue identity field when a comparison consumer needs it and the output contract can version it. Canonical addresses and captured provenance cover the first rollout.
- Offer a separately authorized issue-body rewrite for consumers that require canonical stored strings. Use a preview and existing edit preconditions.
- Introduce identity-preserving claim migration under a separate decision with an atomic handoff, stale-worker fencing and recovery evidence.

## DONT

- Follow redirects as implicit authorization or accept identity from issue text, a local Git remote, mutable labels or an unapproved configuration source.
- Fetch out-of-scope issue bodies merely because a reference names them. Inherit permissions, reviewer trust, branch protections or execution authority from the source repository.
- Fall through to ordinary name resolution when an approved alias fails. A recycled name may designate an unrelated issue with the same number.
- Rewrite issue bodies on discovery, adoption or planning. Silently reinterpret a legacy capture under the alias-capable profile.
- Use graph equivalence, successful replay or alias removal as permission to resume dispatch.

## Delivery and release gates

| Stage | Evidence required to advance |
| --- | --- |
| 1. Detect | Read-only fixtures cover unchanged names, verified moves, missing baselines, unavailable destinations, old-name reuse and ambiguous absence. Include a repository discoverable only through a closed cross-repo prerequisite and verify that out-of-scope references cause no issue-body fetch. |
| 2. Plan | Paired fixtures preserve identity-mapped nodes, dependency and container edges, cycle findings, readiness, rank, frontier and ordered batches. Include mixed spellings, reordered lexical names, conflicting and chained aliases, a recycled name with a matching issue number, an individually moved issue, a PR in place of an issue and an out-of-scope destination. |
| 3. Replay and enforce | Replay reproduces admitted and refused outcomes offline, including missing-evidence refusal and legacy-profile compatibility. Prove that a destination policy or identity change between planning and preflight blocks writes and dispatch, and that stale claims cannot resume through an alias. |
| 4. Rehearse and cut over | Run a nonproduction move end to end. For each authorized live move, capture the baseline, pause dispatch, settle claims, adopt the alias, compare the graph, replay the capture and pass read-only preflight under current destination policy before resuming dispatch. |

Each stage depends on the evidence it consumes. If a live comparison, replay or preflight fails, keep affected dispatch paused, preserve the evidence and repeat the gate after correcting the cause. Removing an alias restores ordinary reference resolution for that spelling and may leave historical references unresolved. Check the resulting graph before any dispatch resumes.

A cutover is complete when the original issue bodies compile to the equivalent identity-mapped work graph, the result replays offline, and fresh destination preflight permits dispatch.

## Alternatives considered

| Approach | Disposition |
| --- | --- |
| Rewrite all issue bodies | Keep as an explicit migration for consumers that need stored canonical strings. The rollout would otherwise require coordinated writes across repositories, including closed prerequisites. |
| Follow redirects automatically | Use redirects as observations. Identity continuity and destination authorization require independent evidence. |
| Adopt provider IDs in issue-dag/2 | Retain provider IDs in evaluation and capture. Changing portable reference syntax and consumer contracts is beyond this decision. |

[0016-transparent-repository-moves-cool-ideas.md](0016-transparent-repository-moves-cool-ideas.md) contains follow-on experiments.
