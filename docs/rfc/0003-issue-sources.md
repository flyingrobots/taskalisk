---
title: Issue sources
summary: Define a provider-neutral planning boundary for GitHub and additional issue sources.
type: decision
visibility: public
status: draft
created: 2026-12-02T00:01:09-08:00
related: [../decisions/0001-rust-issue-dag-contract.md, 0001-native-milestones.md]
---

# RFC 0003. Issue sources

## Summary

Taskalisk already reads through a Rust port with a separate GitHub adapter. Make that boundary usable by a second source so people can compile the same kind of plan for work tracked outside GitHub.

## Design proposal

A plan selects one issue source. The source supplies the issues, stable references, state, and provenance required to plan. Planning rules for dependencies, cycles, readiness, and ranking remain shared. An installation can compose compatible adapters for issue storage, trust evidence, review observations, milestones and writes. Each installation declares which adapter is authoritative for each capability.

Keep the GitHub experience and its existing frontmatter references compatible. Start by proving the boundary with a small second read-only source. A file or database fixture can expose hidden assumptions before a production adapter for Linear or Jira is selected.

## Technical design

Use the existing `Forge` read port, the separate `ForgeWrite` port and the recorded-observation adapter as starting points. The live CLI currently constructs `GhForge`. The interfaces still carry GitHub-shaped references, repository permissions, CODEOWNERS, and pull-request observations. Inventory each field as a core planning input, provider-specific trust evidence, or an optional capability before changing the contract. [Read port](../../crates/issue-dag-core/src/forge.rs) · [Write port](../../crates/issue-dag-core/src/edit.rs) · [Live CLI](../../crates/taskalisk/src/cli.rs)

Resolve references through the selected source to a stable issue identity. Preserve GitHub `owner/repo#123` behavior and introduce provider qualifiers only through a compatible, versioned contract. A provider policy must map trustworthy actor and evidence observations into the same planning admission rules. A provider that cannot observe required evidence yields an incomplete observation. An unsupported optional capability yields an explicit finding. Both outcomes stay distinct from an observed empty result.

Keep GitHub milestone publication in its adapter. One service can supply several capabilities. An issue source such as Linear could be paired with GitHub for review observations only if the configuration defines a verifiable association between issues and pull requests. If two adapters claim the same authority, refuse ambiguous configuration. Evaluate a versioned out-of-process extension interface for user-built adapters. The initial fixture can use the existing Rust interface while the wire format and isolation model are studied. Separate read credentials from write credentials, and keep trusted completion evidence distinct from an adapter’s unverified claims. A different source can eventually offer equivalent membership or publishing capabilities where they are supported. The initial read-only experiment excludes cross-provider dependencies, synchronization and writes.

## Verification and rollout

Start with a deterministic local file fixture feeding the shared planner. Compare its dependency edges, cycle findings, frontier and rank with the equivalent GitHub fixture under an explicit identity mapping and equivalent policy assumptions. Compare those observations while allowing provider IDs and receipts to differ. Exercise identical display IDs from different namespaces, a missing observation, and a provider with no review or milestone capability. Capture and replay the second source offline and verify the existing GitHub compatibility fixtures. Exercise duplicate authority and an issue-to-review link that cannot be verified. Test adapter version incompatibility when a protocol exists.

## Research findings

The reported demand gives Linear a reason to be the first hosted
experiment. The 2025 Pragmatic Engineer survey reported strong Jira and
Linear representation among project-management tool mentions, with
Linear more competitive at smaller companies. JetBrains' 2021 survey
also reported Jira, GitHub Issues, and GitLab Issues usage. The surveys
used different samples and questions. Azure DevOps mentions cover a
suite that includes Boards. These observations guide which interfaces
to test. [Pragmatic Engineer survey](https://newsletter.pragmaticengineer.com/p/the-pragmatic-engineer-2025-survey-part-2) · [JetBrains survey](https://blog.jetbrains.com/space/2021/07/16/best-collaboration-tools/)

### Provider evidence

| Source | Identity and state | Edit history and trust evidence | Review relationships | Read and optional write |
| --- | --- | --- | --- | --- |
| GitHub Issues | Repository and issue number resolve the current issue address. REST exposes issue state and close reason. | The adapter reads the body and `userContentEdits` together. Taskalisk evaluates actors through its existing owner, allowlist, collaborator permission, and optional CODEOWNERS rules. | Forge reads the home repository's open pull requests and their closing issue references. The planner decides which associations it trusts. | Issue and pull request reads, collaborator permissions, and optional contents access follow the current adapter. Issue writes require a separate grant. [GitHub issue API](https://docs.github.com/en/rest/issues/issues) · [GitHub GraphQL types](https://docs.github.com/en/graphql/reference/issues#issue) · [GitHub adapter](../../crates/issue-dag-gh/src/read.rs) |
| Linear | Resolve a display identifier to its returned issue ID within the configured workspace. Workflow state is a separate object. Verify ID persistence and completion or cancellation mapping after team moves. | The UI exposes description history, and issue webhooks carry actors and changed fields. Complete initial history, visibility of every description edit, and actor authority at the relevant revision remain unverified through the read API. | The GitHub integration links pull requests. Whether the API exposes an association we can independently verify remains open. | Start with OAuth `read`. The separate `issues:create` scope also allows issue updates. Webhook administration requires additional authorization. [GraphQL](https://linear.app/developers/graphql) · [Description history](https://linear.app/docs/creating-issues#revertrestore-issue-description) · [Webhooks](https://linear.app/developers/webhooks) · [GitHub links](https://linear.app/docs/github) · [OAuth scopes](https://linear.app/developers/oauth-2-0-authentication) |
| Jira Cloud | Resolve the issue ID or key in a configured Jira Cloud site. Record the ID and keep the project key for display. Jira workflows configure state and transitions. | The changelog returns pages of changes under project and issue visibility rules. Check that the configured planning field is tracked for the entire required interval and that the relevant actors can be admitted. | Remote links are issue-side claims. The code host has to confirm the associated review and its subject. | OAuth `read:jira-work` includes changelog reads subject to access rules. Optional issue updates need `write:jira-work` and project permission. [Issues and changelogs](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issues/) · [Remote links](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-remote-links/) |
| GitLab Issues | Instance plus project ID and issue IID identifies the issue within its project. The API exposes open and closed issue state. Record how moves resolve before reusing the address. | Resource state events carry actors for transitions. They omit initial state and do not establish which actors edited the description. Complete body revision provenance remains unverified. | `closed_by` lists merge requests that close an issue on merge. Review authority and merge-request state must come from the configured GitLab instance. | A scoped read token can use `read_api`; optional changes require an appropriate write grant and project role. [Issues and closing merge requests](https://docs.gitlab.com/api/issues/) · [State events](https://docs.gitlab.com/api/resource_state_events/) · [Token scopes](https://docs.gitlab.com/security/tokens/access_token_scopes/) |
| Azure Boards | Use the configured Azure DevOps organization and the work-item ID. Record project and process state, with an explicit mapping for closed outcomes. | The work item update API gives revision deltas and revisers. Verify description field coverage, history access, and whether the actor can be admitted under the project policy. | Work-item links can refer to Azure Repos or GitHub reviews. Require a typed link with a review identity that the code host confirms. | Work item reads use `vso.work`; a separate `vso.work_write` grant permits updates. Review reads require the code host's grant. [Revision updates](https://learn.microsoft.com/en-us/rest/api/azure/devops/wit/updates/list?view=azure-devops-rest-7.1) · [Work item writes](https://learn.microsoft.com/en-us/rest/api/azure/devops/wit/work-items/update?view=azure-devops-rest-7.1) · [Link types](https://learn.microsoft.com/en-us/azure/devops/boards/queries/link-type-reference?view=azure-devops) |
| Local file | The test file supplies a native ID, project, display ID, state, and dependency IDs. An explicit mapping produces the addresses the current planner reads. | The fixture has one configured custodian. Each projected body gets that observed actor or an explicit unavailable result. This is controlled test provenance. | The fixture declares an observed empty review list. The experiment refuses an unverified cross-source link. | The process reads synthetic fixtures with no provider credentials. This source offers no write capability. [Fixture](../../crates/issue-dag-gh/tests/fixtures/second-source/local.json) |

### Shared planner experiment

The test drives `GhForge` through the offline GitHub CLI fixture and
projects a separate local JSON file into `RecordedForge`. Both use
`issue-dag-planning/2`, the same trust assumptions, and an explicit
mapping from local immutable IDs to planner addresses. The reference
grammar still requires `owner/repository#number`. The two native entries
displayed as `1` are `lc-1` in `client` and `ln-1` in `inventory`.
They resolve independently to `o/a#1` and `o/b#1`.
[GitHub fixture](../../crates/issue-dag-gh/tests/fixtures/second-source/github.json) · [File fixture](../../crates/issue-dag-gh/tests/fixtures/second-source/local.json)

| Case | Observed result |
| --- | --- |
| Equivalent graphs | Both sources produce the same node addresses, prerequisite edges, satisfied edges, ready set, and complete ranking. The ranked frontier is `o/a#1`, `o/b#1`, `o/a#3`. |
| Dependency cycle | Adding the corresponding edge in both inputs yields the same `profile.G4` findings and no graph to dispatch. |
| Required history unavailable | Both runs return an incomplete outcome with the source's own error detail. |
| Review capability absent | An omitted review slot is missing evidence under the current profile. The fixture can proceed when it explicitly observes an empty list. Optional milestone publication sits outside this planner port. |
| Conflicting authority or unverified review link | The test-only projection refuses either before invoking the planner. The production interface has no capability registry or cross-source link verifier yet. |
| Offline replay | The normal evaluation-record writer retains the normalized bundle. Replaying it reproduces its exact outcome JSON. The existing record cannot explain why a native source ID received its alias or which external adapter supplied an observation. |

Run the six cases with
`cargo test --locked -p issue-dag-gh --test second_source`.
The alias map and the authority checks belong to the experiment. They
demonstrate where normalization can occur before planning, and where the
current record and trust policy lack inputs needed by a hosted source.
[Shared planner test](../../crates/issue-dag-gh/tests/second_source.rs) · [Evaluation record](../../crates/issue-dag-bundle/src/evaluation.rs)

### Recommended read-only boundary

Use one configured authority for each capability and declare each
required observation under the active policy. The issue source already
controls the revision of the issue body. Pair it with a history adapter
only if the two share a verifiable revision identity.

| Capability | Authority and credential boundary |
| --- | --- |
| Issue identity, state, body and revision history | The configured issue-source binding supplies stable identity, revision and evidence. It gets a token scoped to read the selected tracker and namespace. |
| Admission evidence | The provider supplies actor IDs and permission or role observations under that binding. Taskalisk evaluates those observations under the selected policy. The matching of another provider's actors needs an explicit mapping with provenance. |
| Reviews and issue associations | The code host supplies review state and actor evidence to a separately scoped reader. Taskalisk accepts a cross-source association only when a configured authority can attest the exact issue and review IDs. A text URL or matching display key alone supplies no such authority. |
| Membership and publication | Require a declared membership read capability for views that need it and an independent writer grant for each target. The first hosted probe needs neither grant. |

Reject duplicate authority at binding validation with the conflicting
capability and source IDs. Record an observed empty result when an
authoritative reader verified absence. Record unavailable required
evidence when it could not make the observation. Declare unsupported
optional capabilities explicitly so they cannot turn into a guessed
empty value.

Use a provider-kind, configured authority namespace, and stable native
ID to distinguish issue and actor identities before resolving display
aliases. K6 currently breaks score ties by canonical reference text.
Changing alias order can change rank, so a new public identity contract
needs an explicit tie-breaking rule. Keep existing GitHub references
valid. Before production planning, define which identity rules belong
to the format and which belong to a planning profile and its binding.

For admission, require a consistent body revision and complete actor
history for whatever data drives planning. Establish what happens when
permissions are incomplete, an account vanishes, or provider-side
history starts after the issue was created. Expand retained inputs to
include source and capability authority, the identity mapping, relevant
versioned policy and provenance, and the exact observations it used.
Replay must reproduce the decision with those inputs and report a
missing or unsupported basis explicitly. The test retained projected
observations only and reproduced their evaluation under the existing
identities.

### First external experiment

Build a bounded, read-only Rust probe for one Linear workspace. Capture
one issue through creation, description changes, state change, and team
move. Include a description change during the first three minutes and
one afterward. Linear documents coalescing early property changes in the
visible activity log. The probe needs to establish whether the history
API retains the evidence the planner requires. [Linear issue documentation](https://linear.app/docs/creating-issues)

Verify stable identity, pagination, editor identities, revision
association, and workflow outcomes. Use a historical issue and a reader
without access to one team to test whether the API can distinguish
incomplete evidence from an observed empty list. If the API cannot
justify required evidence, record the gap and use Jira Cloud as the next
history probe. The output is a retained observation and a conclusion
about admission. Production plans, dispatch, publishing, and
synchronization need their own accepted decisions.

A built-in Rust adapter lets that probe reuse the typed planner ports
and run through the same fixtures with a small integration surface.
It requires a Taskalisk build for every adapter. A versioned subprocess
interface would allow independently built adapter families and other
languages. Before choosing it, specify negotiated capabilities, bounded
request and response framing, typed diagnostics, source ownership,
per-adapter credential grants, and an isolation and lifecycle contract.
A subprocess boundary by itself gives the child no credential or
filesystem isolation. The current experiment can seed a conformance
suite for either implementation.

## Open decisions

Choose the first production source after the hosted evidence probe. Compare built-in Rust adapters with a stable subprocess protocol before committing to third-party packaging. Define discovery, compatibility negotiation, privileges, and which capabilities can be composed without compromising issue identity or auditability. Determine whether any new reference syntax belongs in the issue-dag format, its planning profile, or adapter configuration. Document the minimum evidence an adapter must provide before planning can be enabled.
