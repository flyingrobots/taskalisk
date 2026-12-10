---
id: ADR-0018
title: Require verified delivery for a cross-repository consumer
summary: Proposed rulings for release identity, evidence, per-target availability, and migration.
type: decision
visibility: public
stage: draft
disposition: null
created: 2026-12-09T17:20:19-08:00
rfc: RFC-0019
supersedes: []
plan: null
related:
  - flyingrobots/taskalisk#230
---

# ADR 0018. Require verified delivery for a cross-repository consumer

**Owner ruling pending.** The proposed invariant is that completion shows a producer finished, and availability shows a consumer may depend on the result. A cross-repository edge needs both. For an explicitly approved coordination dependency the completion record itself is the deliverable. [RFC 0019](../rfc/0019-release-availability.md) specifies the evidence and fixtures.

| # | Proposed ruling | Reason |
| --- | --- | --- |
| 1 | Add a third kind, `release`. Require format, self ID, kind, producer children, explicit prerequisites, intended channel and named distribution targets. Keep prerequisites and containment distinct. | A publication can require work, group its changes and supply downstream consumers. Existing containers only group issues. |
| 2 | Verify the producer's completion and inclusion in a trusted immutable revision, then verify availability for the consumer's target. A forge release must be published and authoritative for that delivery. Verify registry or deployment evidence where that is what the consumer uses. | Closing an issue, setting a frontmatter assertion, publishing a tag, or uploading bytes for another target does not establish delivery to this consumer. |
| 3 | Capture stable repository, release and issue identities, version, resolved tag and revision, child inclusion evidence, target digests and provenance, channel, prerelease and revocation state, policy and observation time. Replay this versioned evidence offline. | A later registry lookup can change the answer to a historical question. |
| 4 | Name a planned release by its stable issue identity. Bind an exact version and revision when observed. | Scheduling can precede a semver choice and a mutable display name must not alter identity. |
| 5 | Declare delivery per edge. Use verified distributions for libraries and CLIs, versioned digests for schemas, verified approved commits for Git pins, and environment-specific observations for deployments. Permit an explicit policy-approved completion-only coordination edge. Hold undeclared mechanisms. | The correct evidence depends on what the consumer will actually use. |
| 6 | Hold an unmediated material dependency. Report the producer, consumer and missing release. The planner may propose a release. | Guessing which release will carry a change can admit a consumer against the wrong version. |
| 7 | Request `issue-dag/5`, subject to canonical allocation. Preserve versions 2–4. Ship mixed-version readers first, inventory old edges, review classified mappings and holds, migrate and verify before resuming dispatch. Retain existing trust, identities, resource semantics and cross-repository PR discovery. | Silently changing historical edge semantics can freeze a backlog or admit work ahead of its dependencies. |
| 8 | Permit read-only suggestions for a release, an accepted prerelease, or a semver level supported by compatibility evidence. Count distinct newly unblocked consumers. | The operator can see the cost of delaying publication without delegating release authority to a planner. |
| 9 | Record the consumer and producer issue references that scheduled the release in its reviewed body under “Scheduled by”. Views may project them in generated comments. Neither location can supply delivery evidence. | Readers can distinguish the historical reason for scheduling from a projection that the next run may regenerate. |
| 10 | When an observation is missing, stale, contradictory, withdrawn or unavailable, hold every consumer requiring it and emit its reason. Preserve a fatal error for graph or trust failures that preclude a valid plan. | A source outage proves neither availability nor absence. Consumers with independently verified deliveries can still proceed. |

_Table 1. The ten rulings proposed for flyingrobots/taskalisk#230._

## Adoption

The owner may accept, amend or decline the proposal in its pull request. Only the owner ratifies and merges this decision. Once ratified, request upstream allocation and the format conformance tests, reconcile the follow-ups listed in RFC 0019, and retain the pre-migration planner until all readers support the new contract. Settlement requires the two-platform positive and negative fixtures, network-free replay, and an audited migration of every existing cross-repository edge in the adopting scope.

Use the PR ruling to set the disposition and cite the exact reviewed revision. Until then the current [frontmatter model](../frontmatter-model.md) governs dispatch.
