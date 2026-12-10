---
id: RFC-0019
title: Verified delivery across repository boundaries
summary: A consumer can start once the producer finishes and every delivery target it requires is verified for that consumer edge.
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

Merging a CLI change finishes the producer's work. A consumer that installs the CLI still needs the binary for its platform. Require the planner to identify the delivery each consumer edge uses and verify its availability for that edge before admitting the consumer. The [decision record](../decisions/0018-release-availability.md) states the rulings as binding rules.

Merged, released, available and consumable are four different facts. Completion shows that a producer finished. Availability shows that a consumer may depend on the result.

## Owner ruling

On 2026-12-10 the owner approved the ten proposed rulings with amendments, in the ruling comment on flyingrobots/taskalisk#449. This revision applies the amendments and returns the documents for final ratification. It changes the earlier draft as follows.

- **Availability belongs to an edge, not to a release.** Release completion and edge satisfaction are independent. A pure predicate over captured facts decides each consumer edge, and all of a consumer's required targets must satisfy it. The earlier draft spoke of a release being available.
- **Closure never satisfies a readable release edge.** An old-format edge whose target the planner can read as a `release`-kind issue holds the consumer with a finding. An old-format edge to a closed target the planner cannot read keeps closure semantics, by the owner's decision of 2026-12-10. The earlier draft kept closure semantics for old-format edges without that exception.
- **A bound delivery identity is immutable.** A replacement release is an explicit successor. The earlier draft said only that the issue reference identifies a delivery.
- **Ancestry is necessary evidence, not proof of semantic inclusion.** The earlier draft treated a reachable merge revision as inclusion. Each delivery policy now names the inclusion evidence it requires: historical inclusion, recorded as such, or semantic evidence. Ambiguous inclusion holds the consumer.
- **Dispatch revalidates.** Replay reproduces the compile-time result. Dispatch revalidates time-sensitive requirements and binds to the exact artifacts it evaluated. Dispatch needs an observation captured for it after compile. The earlier draft checked eligibility once, when the plan was compiled.
- **Coordination needs operator authorization.** The permission comes from outside frontmatter, and it never covers an unpublished material artifact.
- **Roles stay separate.** Taskalisk plans and evaluates. A separate authority verifies and authorizes egress. Distribution systems yield observations.
- **Three reports become separate proposals.** Release leverage, counterfactual planning and release pressure are in the [ADR 0018 cool ideas](../decisions/0018-release-availability-cool-ideas.md).

## Design proposal

Suppose a macOS consumer and a Linux consumer both need the same CLI change. Both name the same release issue. The macOS package has been published and its digest verified. The Linux upload failed. The next plan admits the macOS consumer and holds the Linux consumer. The release issue may be open or closed; neither state changes either result. A newer release carrying unrelated changes cannot satisfy either edge merely by having a higher version.

The format proposal is a third issue kind, `release`. A release has an identity before it has a version: its stable issue identity. Required frontmatter comprises the format, its own issue ID, kind, nonempty producer children, explicit prerequisites (possibly empty), intended channel, and declared targets with stable distribution identities. Before publication a version or tag in the declaration is only a requested constraint, and it can be negotiated. When an exact publication identity, source revision and artifact digests are observed and relied upon, they are bound to the release and never change. Later observations append to the history. A revocation or withdrawal is a new observation. A replacement release is a new release issue that names the old one as its predecessor. It never reassigns the old release.

Four facts about a release stay distinct. Its prerequisites are the work that must finish before it can be cut. Its membership is the producer children it groups. Its publication state is what the distribution systems report. Its availability is decided separately for each consumer edge. Adding a release to a milestone contributes membership, with no induced precedence between siblings. Views must recognize this before any such membership is written.

Under the new format a consumer names the release in its prerequisites and binds that edge to the relevant producer children, delivery mechanism, required targets and acceptable channel. This lets it distinguish two packages from the same release. The referenced children must belong to that release. The release action may be planned once its children finish and its explicit prerequisites hold. Membership alone never proves inclusion.

A coordination edge instead names its producer directly and declares that it consumes only the producer's decision or completion. Trusted operator settings must authorize that exception for those participants. The frontmatter can request it but never grants it. A coordination edge never authorizes consumption of an unpublished material artifact: if the consumer will install, fetch, pin or deploy something, the edge is material.

### Roles

Taskalisk decides which work and releases are needed, and recomputes dependency satisfaction and the frontier. It does not build, publish or deploy. A separate authority governs verification and authorized egress; in this ecosystem that is Axio. Distribution systems, such as GitHub Releases, package registries, deployments and schema hosts, yield consumer-specific availability observations. The observation contract can carry evidence produced by Axio. Neither issue-dag nor Taskalisk requires Axio, and the contract works with any third-party repository and distribution authority.

## Technical design

| Declared mechanism | Consumer-specific evidence |
| --- | --- |
| Package or distributed executable | Trusted registry or distribution endpoint exposes the exact version and required target. Immutable content digest and trusted build provenance tie those bytes to the bound release revision. A published forge release can supply the distribution when its assets are the declared endpoint. |
| Schema | Versioned schema bytes from the declared location, matching digest and provenance for the source revision. |
| Git pin | Approved immutable commit from the expected repository. Its history must contain the child's verified merge revision, and the inclusion evidence the policy requires must hold at that commit. A floating ref cannot supply the pin. |
| Deployment | Trusted deployment authority reports the required environment running the immutable build from the bound revision, with a successful rollout and no superseding rollback. |
| Coordination | Trusted producer completion and an operator-authorized completion-only declaration. No artifact is consumed. |

_Table 1. Availability follows the consumer's delivery mechanism._

### Satisfaction

Each consumer edge is decided by a deterministic, pure predicate over captured facts, conceptually `satisfies(requirement: &DeliveryRequirement, observation: &ReleaseObservation, policy: &DeliveryPolicy) -> Satisfaction`. The requirement comes from the consumer's edge: producer children, mechanism, required targets and channel. The observation is the captured evidence for the bound release. The policy comes from trusted operator settings. The predicate reads no network, clock or issue state beyond these inputs. A consumer that requires several targets is satisfied only when every required target is. Other targets have no effect on it. The release issue's open or closed state is not an input.

### Inclusion

For every material delivery the predicate checks trusted producer completion and inclusion at the bound release revision. For merged work the observation records the linked merged PR, the merge SHA and the ancestry result. Ancestry shows historical inclusion: the merge commit is in the revision's history. It does not show that the intended behavior survives, because a later change can remove, overwrite or invalidate it. The delivery policy names the inclusion evidence it requires. A policy may accept historical inclusion: ancestry plus the absence of a recorded revert, full or partial. The result then records it as historical inclusion. Or a policy may require semantic evidence, such as acceptance tests run against the exact release revision. The result records which kind of inclusion was verified. Because ancestry is necessary, a release built only from cherry-picked or backported commits cannot satisfy the edge. This fails safe: the consumer is held. An abandoned child, missing inclusion evidence or a recorded revert leaves that child's obligation unsatisfied. A permitted non-PR completion needs type-specific evidence under the selected completion policy. Each policy decides ambiguity by its own test. Under a historical policy, inclusion is ambiguous when a full or partial revert of the producer's change is recorded, or when the evidence conflicts. A later change to the same behavior is not examined, and the result says historical inclusion, which never claims the behavior survives. Under a semantic policy, inclusion is ambiguous when the required acceptance-test results are missing, conflicting, or bound to a different revision. Ambiguous inclusion holds the consumer under either policy and is never reported as verified semantic inclusion. A recorded full or partial revert leaves the child's obligation unsatisfied under every policy, whatever other evidence is present, so a partial revert holds the consumer under both policies. A tag alone gives no proof of distribution. Closing a release issue gives no proof of inclusion or availability.

### Observations, replay and dispatch

Capture a versioned observation with provider instance, stable repository and release-issue IDs, display references, immutable provider release ID when applicable, resolved version, tag and full revision, channel and prerelease flags, each child's completion and inclusion evidence, each target's identity, algorithm and digest, provenance reference, observed revocation or withdrawal, source, observation time and policy version. Record absence, access errors and incomplete pagination explicitly. Each evidence item records its source time: when the source last affirmed the fact. Any freshness limit is part of the policy. Freshness is the observation's recorded time minus each item's source time. The predicate reads both times from the observation and has no clock input. Capture the bounded, redacted evidence needed to reproduce the result, including resolution results and trusted authority identities. Observations are append-only history.

Replay and dispatch answer different questions. Replay checks the bundle's integrity and recomputes, offline, whether the consumer was eligible when the plan was compiled. A replay result is never permission to dispatch. Dispatch asks whether the consumer is still eligible under current evidence and policy. At the dispatch boundary, revalidate every requirement whose satisfaction can change after capture: freshness limits, revocation, withdrawal, channel changes and deployment rollback. Dispatch requires an observation captured for that dispatch, after compile. A dispatch observation serves one dispatch only. Evidence it carries forward keeps its original source time, so recapturing an observation does not make old evidence fresh. Re-evaluating the compile-time bundle is not revalidation. Reject revoked, withdrawn, stale, mutable or mismatched delivery. Bind the authorized dispatch to the exact artifact identities it evaluated. A revocation observed after compile blocks future dispatch. It does not change the recorded compile-time result, and replay of that bundle still reproduces it.

### Holds and suggestions

A missing release, mechanism or target yields a held consumer with a finding naming the edge and the missing declaration, and a suggested corrective action. Partial external evidence holds only the affected consumers and identifies the source and last observation time. An incomplete or invalid graph, identity or trust decision still fails the whole compile under existing rules. Never substitute a guessed provider or query an unapproved endpoint from an issue body. Demand reporting may suggest a release grouped by producer and target, or a prerelease for consumers that explicitly accept it. Rank suggestions by the distinct consumers they would actually unblock. Suggest a semver level only when a documented compatibility policy and evidence of changing public contracts support it. Otherwise report insufficient evidence. The report has no write effects.

## Alternatives and rollout

Issue closure alone works for coordination but starts installing consumers too early. Requiring every target to ship before admitting any consumer would penalize platforms with a complete delivery. Requiring a forge release for every mechanism would provide little evidence for a registry installation or a production deployment. Treating availability as a state of the release node would admit or hold every consumer together, whatever targets they need.

Request `issue-dag/5` as the next format from the [canonical version table](https://github.com/flyingrobots/issue-dag/blob/4d2caeb4b880afa53a58c3d54e169b1c9875958b/versions.md). The format maintainers allocate the number. If they allocate another, update this proposal and all reader fixtures before authoring any issue in that format. Existing versions keep their specified semantics: an `issue-dag/2` edge to a closed issue in another repository stays satisfied by closure. One exception holds: an edge in format 2, 3 or 4 whose target the planner can read as a `release`-kind issue, in the same repository or another, is never satisfied by closure. The consumer is held with a finding naming the edge. The hold belongs to the new mixed-version planning profile, specified upstream in flyingrobots/issue-dag, and the reader rollout is complete only when that profile includes it. Profiles 2 to 4 are unchanged. Re-authoring an existing issue as `release` kind fails safe: old-format edges to it become held.

The owner decided on 2026-12-10, relayed by the coordinator in the pull request, how the hold treats a target the planner cannot read: not admitted (an untrusted author or editor) or without frontmatter. An old-format edge to such a closed target keeps the closure rule of its format, as today. The migration inventory lists these edges for review. No existing edge changes meaning, because no old-format edge can name a `release`-kind issue today, and threat model C3 and planning profile 2 stay intact. The residual risk is that a closed `release` issue the planner cannot read still satisfies an old-format edge by closure. A release issue that was readable can become unreadable without any trusted person touching its frontmatter: a bot or a collaborator that is not trusted edits its body, an editor's account is deleted, or a past editor loses write permission (the admission rules of the threat model and of planning profile 2). Release-automation bots that edit release issues make this likely. The migration inventory lists only the edges that exist when it runs; it misses targets that become unreadable later, targets still open when it runs, and edges written after it. Whether a `release`-kind issue may later be re-authored as another kind or lose its frontmatter, which would shed the hold, is an open owner question.

Readers ship before writers, with no exception. First ship mixed-version support to every planner, validator, template check, view and replay path in the deployment that reads issues of the repositories involved. Exercise representative cross-repository observations with an advisory plan. Only then may any issue, template or migration declare the new format. Inventory every old cross-repository edge, including those to closed producers, and every incoming same-repository edge to an issue proposed for conversion to `release` kind, since the hold changes that consumer's readiness too; unrelated same-repository edges need no migration. Propose in one reviewable batch its release and target mapping, coordination exception or unresolved hold. Compare both plans and obtain owner approval before applying the migration. Freeze dispatch for a transitioning scope while writes and validation are incomplete. Resume on verified readback. Do not downgrade issues to shed a hold. Keep old-format readers for existing data.

The new planning profile must preserve current trust gates, trusted closure discovery, immutable repository identity, PR discovery in discovered repositories, resource holds and meter capacities, and cycle detection across release prerequisites and child dependencies. An offline replay test must run with all network access disabled.

## Verification and follow-up

Use the two-platform example as an acceptance fixture. Change one fact at a time: producer still open, wrong child revision, mismatched hash, published draft, disallowed prerelease, tag moved, registry entry withdrawn, deployment rolled back, fresh versus expired observation, missing target, or revoked trust. Only consumers affected by that fact may change readiness. A package plus an authorized coordination-only edge to the same producer should give distinct results. Compare historical replay output to the original plan after removing access to all external sources.

Add a fixture for each amendment:

- An open release issue with one satisfied consumer, and a closed release issue with one held consumer.
- A consumer that requires two targets is held when either fails. A consumer that requires one is unaffected by the other.
- A changed version, revision or digest for a bound release is refused. A successor release satisfies only edges that name it.
- An `issue-dag/2`, `/3` or `/4` consumer whose edge names a closed `release`-kind issue, in the same repository and in another, is held with a finding naming the edge.
- An old-format consumer whose edge names a closed issue the planner cannot read (not admitted, or without frontmatter) is satisfied by closure, as today, and the migration inventory lists the edge.
- A release built only from a cherry-picked commit holds the consumer.
- A recorded partial revert of the producer's change holds the consumer under a historical policy, and under a semantic policy even when passing acceptance-test results bound to the exact release revision are present.
- A merge commit that is an ancestor of the release revision, with its behavior removed by a later change, does not count as verified semantic inclusion under a policy that requires acceptance tests.
- Freshness at compile and dispatch. The policy limit is 24 hours. Source time is when the source last affirmed the fact. The deployment evidence has source time T0. The compile observation, recorded at T0+20h, is fresh, and the consumer is eligible. In the refusal case, the dispatch observation, recorded at T0+30h, carries the same evidence with source time T0, so it is expired and dispatch refuses. In the positive case, the source affirms the deployment again at T0+29h, and the dispatch observation recorded at T0+30h is fresh, so dispatch proceeds. Replay of the compile-time bundle says eligible in both cases. A withdrawal recorded after compile refuses like the expired case.
- Delayed first use, if the owner answers yes to the clock part of question 3. The policy limit is 24 hours. Evidence is sourced at T0 and the dispatch observation is captured at T0+23h, which passes. The dispatcher starts the consumer at T0+25h: it finds the evidence past the limit at the moment of use, discards the observation and recaptures instead of dispatching.
- A coordination-only declaration without operator authorization holds the consumer. With authorization it never satisfies an edge that consumes an unpublished artifact.

After owner ratification, file the format specification and conformance corpus in flyingrobots/issue-dag, and coordinate the format allocation there. Then file the follow-up tasks. This is a suggested order: only readers before writers binds, and each task records its actual prerequisites as edges. Reader, parser, validator, closure and view support for the new format, including the new mixed-version planning profile with the old-format release hold and its fixtures for formats 2, 3 and 4 (the reader rollout is complete only when this hold ships); capture with provenance for forge releases, registries, pins and deployments; deterministic offline replay; per-target edge satisfaction and holds (#231); semantic inclusion evidence, after #231; dispatch-boundary revalidation; operator authorization of coordination edges; the release template and authoring guidance (#232), which writes the new format and so follows the reader rollout; mixed-format inventory and migration, whose inventory lists old-format edges to closed targets the planner cannot read; and read-only demand and version suggestions. Each is independently reviewable. Filing or editing a follow-up issue requires the normal approval procedure. The COULD items of the ruling are separate proposals in the [ADR 0018 cool ideas](../decisions/0018-release-availability-cool-ideas.md).

## Open decision

The owner decided on 2026-12-10 that an old-format edge to a closed target the planner cannot read keeps closure semantics and is listed in the migration inventory. The owner still decides the questions listed in the pull request: confirming the readable release-edge hold, the inclusion policies, dispatch freshness and whether the dispatcher may bound the capture-to-dispatch gap with a clock, whether a coordination edge may name a release, whether a `release`-kind issue may be re-authored as another kind or lose its frontmatter, whether the profile keeps holding an edge whose target was once captured as a readable `release` issue, the drafted issue bodies, and ratification of ADR 0018. Ratification does not publish a release or enable the new planner.
