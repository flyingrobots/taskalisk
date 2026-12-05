---
title: Taskalisk capability contracts and dependency witnesses
summary: Derive dependencies by matching what tasks require and provide, and give every compiled edge a witness that says why it exists.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#230
  - flyingrobots/taskalisk#231
  - flyingrobots/taskalisk#240
  - flyingrobots/taskalisk#263
---

# RFC 0010 · Capability contracts and dependency witnesses

**Editor's Edition — ENHANCE; approve as revised.** Adopt typed capability resolution and edge witnesses, but distinguish a promised provider from verified availability. Preserve explicit obligations even when an edge is transitively redundant. No implicit cross-repository delivery and no inference masquerading as a fact.

## Summary

An explicit `.blocked_by` tells TASKS what must precede a task, not necessarily why. Capability contracts state what a task requires and what it promises to establish. Resolving approved typed contracts can be deterministic; discovering the right contracts in arbitrary prose cannot. RFC 0011 supplies proposed requirements, #230/#231 model delivery, and #263 determines whether an obligation is actually satisfied. The resulting graph is only as complete as its declared contracts and observation scope.

## Design proposal

### Capability identity and scope

A capability has a stable, namespace-owned identity, a versioned semantic contract and a required delivery/satisfaction policy. Names are not inferred from file paths or issue titles. Namespaces are registered in approved repository/operator policy and bound to verified stable repository identity, with explicit delegation; arbitrary issue authors cannot claim a foreign namespace. Repository moves preserve identity only through the approved alias procedure. Versions and compatibility rules are explicit: exact identity/version match is the initial rule, with compatibility ranges only under a later typed policy. Multiple representations of the same capability must be normalized before matching, not by ad hoc string heuristics.

Illustrative syntax (not valid existing issue-dag; spelling and version are owned by `flyingrobots/issue-dag`):

```yaml
# producer example/echo#123
.requires:
  - capability: echo.receipts.v3
    version: '3'
.provides:
  - capability: echo.receipts.replay
    version: '1'
    obligation: O-replay

# consumer example/jim#456
.requires:
  - capability: echo.receipts.replay
    version: '1'
    delivery: example/echo#150  # named release gate
```

The provider declaration is a promise backed by a planned obligation. It becomes a usable fact only when the approved verification and delivery predicates are established on the applicable basis. For a same-repository producer, a verified result on the required target basis may suffice; a cross-repository producer normally needs a named verified release or explicitly approved commit/deployment/artifact delivery. Completion-only coordination is an explicit typed exception, not a way to launder availability through issue closure.

### Discovery and resolution

| Source | Compiler action |
| --- | --- |
| Approved explicit `.blocked_by` | Retain a declared precedence obligation and witness |
| Approved typed requires/provides | Resolve deterministically under namespace and provider policy |
| Package manifest/lockfile/build graph | Mechanical observation of a relationship; propose the corresponding task dependency unless an explicit profile authorizes a fully specified translation |
| ADR requirement references, API compatibility evidence | Traceable proposal with source span and conditions |
| Shared files/effects/resources | Conflict or impact finding; not by itself a semantic precedence edge |
| Natural-language inference | Hypothesis with evidence, never a binding edge on its own |

Resolve within the approved discovery universe: explicit roots, trusted repository inventories and a versioned capability index/catalog. Do not search the entire forge or trust every matching claim. Record inventory coverage and failed observations. `no_provider` is justified only for the declared search scope with complete required observations; otherwise report `provider_unknown` and hold. Closed providers are included in the index when relevant; openness is not a provider-selection rule. Availability may be established by a baseline artifact without any current issue provider.

| Situation | Resolution |
| --- | --- |
| Applicable capability already established in baseline | Requirement satisfied, no new producer precedence needed; preserve a baseline witness |
| One admissible planned provider | Bind requirement to that provider/obligation and required delivery gate; remain unsatisfied until verified |
| Several admissible providers | Require explicit binding or approved equivalence class plus deterministic selection rule; otherwise ambiguity and hold |
| No admissible provider in complete inventory | `unsatisfied_requirement`; hold affected task; propose missing producer if authorized |
| Missing/invalid inventory or evidence | `unknown`; do not infer no provider or release unavailable |
| Cross-repository provider | Resolve through named release or explicit approved alternative delivery; a producer closed as completed is insufficient |
| Explicit edge conflicts with capability binding | Preserve both declarations, report conflict; do not silently rewrite intent |
| Impossible contract or cycle | Refuse invalid compiled graph with cycle/constraint witness; no dispatch from invalid plan |

Namespace authority, trust admission, contract approval, provider selection and evidence acceptance are distinct. Deterministic tie-breaking is allowed only within an authorized equivalence class; never pick an arbitrary issue number or nearest repo to solve semantic ambiguity. A provider cannot rely circularly on the capability it is supposed to establish unless an independently verified baseline breaks that requirement.

### Witness and provenance model

| Field | Meaning |
| --- | --- |
| `obligation_id`, `consumer`, `kind` | Stable requirement identity and subject, `declared`, `capability`, or typed delivery |
| `requirement`, `provider`, `provider_obligation` | Versioned contract and binding (optional provider for baseline) |
| `delivery` | Same-repo basis, named release, explicit pinned artifact/commit or coordination exception |
| `sources[]` | Repository/issue stable IDs, body digests, declaration paths/ranges, index and selection policy references |
| `resolution` | Bound, ambiguous, missing, unknown or invalid; candidate list and exclusion reasons where relevant |
| `satisfaction` | The derived verdict and applicable settlement/availability evidence or missing predicate |

A dependency can have multiple witnesses, and multiple obligations may induce the same pair of endpoints. Retain all of them even if the drawing merges parallel edges. A baseline-satisfied requirement has a witness even though no edge is needed. Explain unresolved requirements too; no invented placeholder task may become dispatchable.

### Reduction and safety

Transitive reduction is a graph projection, not an acceptance rule. With typed release, explicit completion and capability predicates, two paths may share endpoints yet impose different requirements. Do not remove a binding or satisfaction check merely because a path exists. Evaluate readiness over all required obligations or over a formally demonstrated equivalent reduction. Report reduction witnesses separately. A graph renderer may simplify display but must preserve links to full constraints. Pure resource contention remains beside the intent DAG (RFC 0015).

The plan may be valid with an unresolved/ambiguous requirement that holds the affected node; structurally invalid contracts, unauthorized graph inputs and cycles follow the existing fail-closed policy. Do not expose untrusted titles or text in public diagnostics. An unknown provider cannot satisfy a requirement.

## Technical design

Perform trust admission and canonical input validation; resolve typed contracts against the pinned inventory and baseline; construct the complete witnessed obligation graph; validate cycles/conflicts; derive readiness under the selected satisfaction profile; then emit a reduced presentation. All resolution inputs, including inventory completeness, compatibility policy and evidence references, are captured and replayable. Recompute with the same evaluator in RFC 0013/0014, not a parallel resolver.

The first slice is `taskalisk explain-edge PARENT CHILD` for existing explicit edges, including redundant ones, returning versioned Parley records of the declaration and source. Preserve existing output contracts and provide typed reason codes for nonexistent or unknown edges. Once `issue-dag` specifies a new format/profile, readers must admit it before any body declares it. Compose the new profile with repository-identity, resource, cross-repo PR and trust behavior rather than regressing them. Legacy bodies retain legacy interpretation when using the legacy profile; no claim that closure proves availability. Strict release/settlement profiles must diagnose unmediated consumption edges and hold them until migrated.

## MUST / SHOULD / COULD / DON'T

### MUST

- Treat contracts as approved, versioned input; use exact matching initially and record all provider-resolution decisions and rejected candidates.
- Separate the promise, provider selection, actual capability verification and delivery predicates; use #263 for settlement and #230/#231 for availability.
- Require an explicit scope and namespace authority; distinguish incomplete inventory, missing provider and unsatisfied evidence.
- Retain all original declarations, requirement witnesses and semantic checks regardless of transitive reduction.
- Preserve explicit edges until an approved graph edit changes them; never turn resource overlap or prose inference into precedence automatically.
- Validate the full graph and replay the same captured inputs deterministically; expose typed failures, not silently weakened constraints.

### SHOULD

- Prefer direct named provider binding when alternative implementations are semantically distinct; use versioned equivalence policies only with evidence.
- Offer `explain-edge` and a requirement-level `why-not` (RFC 0013); show release-mediated paths in Observatory.
- Bind required capability evidence to exact subject, contract, delivery identity and consumer constraints; avoid accidental satisfaction by unrelated releases.

### COULD

- Add compatible version ranges, conjunctions or alternative provider requirements under an explicitly specified contract algebra, with deterministic solving and bounded search.
- Export a namespaced capability catalog and compatibility witnesses for ecosystem-level planning.

### DON'T

- Do not let a provider self-certify by `.provides`, prefer a repo implicitly, or choose a provider by sort order outside a proved equivalence class.
- Do not confuse transitive reachability with implication of typed predicates, or package imports with task-level prerequisites without an approved translation.
- Do not assume no edges means no dependencies, or an opaque/closed issue is evidence of consumable software.

## Verification and rollout

| Fixture | Expected result |
| --- | --- |
| Explicit edge, including one removed from display | Source witness and predicate retained and explainable |
| Same endpoints with distinct typed predicates | Both obligations evaluated even after display reduction |
| Verified baseline satisfies a requirement | No new edge; baseline witness and evidence retained |
| One open provider, no settlement | Binding created, consumer held |
| Producer closed but named package unpublished | Consumer held; release gate named |
| Two providers without equivalence policy | Ambiguity with both identities; no arbitrary binding |
| Empty complete index vs missing index read | Unsatisfied vs unknown, with respective scope |
| Untrusted claim or unauthorized namespace | Cannot establish provider or availability; sanitized finding |
| Cyclic capabilities without baseline | Refuse with source-backed cycle; no dispatch |
| Same captured inputs across two runs | Identical semantic graph, obligation judgments and witnesses |

Rollout: (1) explicit edge witnesses and offline explanation; (2) issue-dag schema and canonical corpus; (3) namespace/index capture and contract resolution in an opt-in profile; (4) verified release/settlement integration; (5) compare plans, review legacy edge migration, deploy readers and explicitly adopt the profile. A narrow provider resolution slice must never claim settlement before #263 exists.

## Decisions formerly open

Namespaces are approved policy, exact versions first. Baseline availability uses applicable verification/delivery evidence; legacy closure is labeled a legacy assumption only and cannot attest a release. Multiple providers require explicit binding or approved equivalence. Lockfile/build observations are proposals by default. The encoding, next format number and registry backend belong to the separate issue-dag decision, not to an agent inventing keys in production.

## SENSEI WISDOM™

An edge is a consequence of a requirement, not a substitute for it. A promise to supply a capability is not proof that the capability exists. Deterministic linking of incomplete contracts makes an incomplete plan reproducibly incomplete.

## COOL IDEAS™

- **Linker diagnostics for projects:** unresolved symbol, ambiguous producer, incompatible version and unavailable delivery, with source spans and proposed remediation.
- **Capability passports:** portable verification records for particular releases, with exact provided contracts and artifact digests.
- **Dependency falsifier:** challenge an alleged prerequisite or independence claim using bounded integration experiments; propose an edit only when evidence warrants it.
- **Proof cones and semantic reduction certificates:** show which exact obligations can be safely reduced and why, not just which arrows can be hidden.
