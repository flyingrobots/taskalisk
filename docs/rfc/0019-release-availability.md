---
id: RFC-0019
title: Verified delivery across repository boundaries
summary: A consumer can start once the producer finishes and the named delivery can be verified at the consumer's target.
type: explanation
visibility: public
status: draft
stage: draft
created: 2026-12-09T17:20:19-08:00
related:
  - flyingrobots/taskalisk#230
  - flyingrobots/taskalisk#231
  - flyingrobots/taskalisk#232
---

# RFC 0019. Verified delivery across repository boundaries

## Summary

Merging a CLI change finishes the producer's work. A consumer that installs the CLI still needs the binary for its platform. Require the planner to identify the delivery the consumer uses and verify its availability before admitting the consumer. The [proposed decision](../decisions/0018-release-availability.md) records the choices for owner ratification.

## Design proposal

Suppose a macOS consumer and a Linux consumer both need the same CLI change. Both name the same release issue. The macOS package has been published and its digest verified. The Linux upload failed. The next plan can admit the macOS consumer while holding the Linux consumer. A newer release carrying unrelated changes cannot satisfy either edge merely by having a higher version.

The format proposal is a third issue kind, `release`. A release has an identity before it has a version. Its issue reference identifies a particular delivery throughout its life. Required frontmatter comprises the format, its own issue ID, kind, nonempty producer children, explicit prerequisites (possibly empty), intended channel, and declared targets with stable distribution identities. The verified version, tag and revision become observation fields when assigned. Before publication a version or tag in the declaration is only a requested constraint. Adding a release to a milestone contributes membership, with no induced precedence between siblings. Views must recognize this before any such membership is written.

Under the new format a consumer names the release in its prerequisites and binds that edge to the relevant producer children, delivery mechanism, targets and acceptable channel. This lets it distinguish two packages from the same release. The referenced children must belong to that release. The release action may be planned once its children finish and its explicit prerequisites hold. Membership alone never proves inclusion. A coordination edge instead names its producer directly and explicitly declares that it consumes only the producer's decision or completion. An operator-approved policy must permit that exception for those participants.

## Technical design

| Declared mechanism | Consumer-specific evidence |
| --- | --- |
| Package or distributed executable | Trusted registry or distribution endpoint exposes the exact version and required target. Immutable content digest and trusted build provenance tie those bytes to the verified release revision. A published forge release can supply the distribution when its assets are the declared endpoint. |
| Schema | Versioned schema bytes from the declared location, matching digest and provenance for the source revision. |
| Git pin | Approved immutable commit from the expected repository. Its reachable history contains the child's verified merge revision. A floating ref cannot supply the pin. |
| Deployment | Trusted deployment authority reports the required environment running the immutable build from the verified revision, with a successful rollout and no superseding rollback. |
| Coordination | Trusted producer completion and an approved completion-only declaration. No artifact is consumed. |

_Table 1. Availability follows the consumer's delivery mechanism._

For every material delivery the planner checks trusted producer completion and verifies inclusion at the immutable release revision. For merged work it records the linked merged PR, merge SHA and ancestry result. An abandoned child, missing inclusion evidence or recorded revert leaves that child's obligation unsatisfied. A permitted non-PR completion needs type-specific evidence under the selected completion policy. Ambiguous inclusion requires review. A tag alone gives no proof of distribution. Closing a release issue by hand gives no proof of either inclusion or availability.

Capture a versioned observation with provider instance, stable repository and release-issue IDs, display references, immutable provider release ID when applicable, resolved version, tag and full revision, channel and prerelease flags, each child's completion and inclusion evidence, each target's identity, algorithm and digest, provenance reference, observed revocation or withdrawal, source, observation time and policy version. Record absence, access errors and incomplete pagination explicitly. Any freshness limit is part of the policy and evaluated at the bundle's recorded observation time. Capture bounded, redacted evidence needed to reproduce that judgment, including resolution results and trusted authority identities. Replay checks the bundle's integrity and recomputes the result offline. A replay reproduces the historical verdict. A live dispatch requires a fresh observation and rejects revoked, withdrawn, stale, mutable or mismatched delivery.

A missing release, mechanism or target yields a held consumer with a finding naming the edge and the missing declaration. Partial external evidence holds affected consumers and identifies the source and last observation time. An incomplete or invalid graph, identity or trust decision still fails the whole compile under existing rules. Never substitute a guessed provider or query an unapproved endpoint from an issue body. Demand reporting may suggest a release grouped by producer and target, or a prerelease for consumers that explicitly accept it. Rank suggestions by the distinct consumers they would actually unblock. Suggest a semver level only when a documented compatibility policy and evidence of changing public contracts support it. Otherwise report insufficient evidence. The report has no write effects.

## Alternatives and rollout

Issue closure alone works for coordination but starts installing consumers too early. Requiring every target to ship before admitting any consumer would penalize platforms with a complete delivery. Requiring a forge release for every mechanism would provide little evidence for a registry installation or a production deployment.

Request `issue-dag/5` as the next format from the [canonical version table](https://github.com/flyingrobots/issue-dag/blob/4d2caeb4b880afa53a58c3d54e169b1c9875958b/versions.md). The format maintainers allocate the number. If they allocate another, update this proposal and all reader fixtures before authoring any issue in that format. Existing versions retain their specified semantics. First ship mixed-version readers, validators, templates, milestone views, and replay support across the deployment. Exercise representative cross-repository observations with an advisory plan. Inventory every old cross-repository edge, including those to closed producers. Propose in one reviewable batch its release and target mapping, coordination exception or unresolved hold. Compare both plans and obtain owner approval before applying the migration. Mark migrated consumers with the new format only after all readers are ready. Freeze dispatch for a transitioning scope while writes and validation are incomplete. Resume on verified readback. Do not downgrade issues to shed a hold. Retain old-format readers for existing data.

The new planning profile must preserve current trust gates, trusted closure discovery, immutable repository identity, PR discovery in discovered repositories, resource holds and meter capacities, and cycle detection across release prerequisites and child dependencies. An offline replay test must run with all network access disabled.

## Verification and follow-up

Use the two-platform example as an acceptance fixture. Change one fact at a time: producer still open, wrong child revision, mismatched hash, published draft, disallowed prerelease, tag moved, registry entry withdrawn, deployment rolled back, fresh versus expired observation, missing target, or revoked trust. Only consumers affected by that fact may change readiness. A package plus an allowed coordination-only edge to the same producer should give distinct results. Compare historical replay output to the original plan after removing access to all external sources.

After owner ratification, file the format specification and conformance corpus in flyingrobots/issue-dag. Coordinate the format allocation there. Then sequence reader/parser, closure and view support; capture with provenance for forge releases, registries, pins and deployments; deterministic offline replay; per-edge satisfaction and holds (#231); release template and authoring guidance (#232); mixed-format inventory and migration; and read-only demand and version suggestions. Each is independently reviewable. Filing or editing follow-up issues requires the normal approval procedure.

## Open decision

The owner decides whether to adopt these mechanism-specific evidence requirements and the mixed-format migration. Adoption does not publish a release or enable the new planner.
