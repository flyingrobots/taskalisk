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

## Contents

This RFC is long, so it opens with the contents, a topic map and an executive summary, and closes with a glossary and prior art.

- [Topic map](#topic-map)
- [Executive summary](#executive-summary)
- [Design proposal](#design-proposal)
- [Technical design](#technical-design)
- [MUST / SHOULD / COULD / DON'T](#must--should--could--dont)
- [Verification and rollout](#verification-and-rollout)
- [Decisions formerly open](#decisions-formerly-open)
- [SENSEI WISDOM™](#sensei-wisdom)
- [COOL IDEAS™](#cool-ideas)
- [Appendix A. Glossary](#appendix-a-glossary)
- [Appendix B. Prior art](#appendix-b-prior-art)

The executive summary is enough to know what is proposed; the sections after it say how.

## Topic map

The proposal has four branches: what a capability is, how a requirement finds its provider, what a witness records, and why reduction must not drop obligations. Figure 1 shows them.

```mermaid
mindmap
  root((RFC 0010 capability contracts))
    Capability identity
      Namespace authority
      Versioned contracts
      Promise versus fact
    Discovery and resolution
      Approved discovery universe
      One, several or no providers
      Unknown is not unsatisfied
    Witnesses
      Obligation fields
      Sources and digests
      Satisfaction verdict
    Reduction and safety
      Display reduction only
      Fail-closed invalid graphs
```

_Figure 1. The topics this RFC covers. The central distinction, promise versus fact, runs through every branch._

Each branch is a subsection of the design proposal below.

## Executive summary

Capability contracts let Taskalisk say why a task depends on another, not only that it does, while never treating a promise or an inference as established fact. The maintainer's summary follows.

An explicit `.blocked_by` tells TASKS what must precede a task, not necessarily why. Capability contracts state what a task requires and what it promises to establish. Resolving approved typed contracts can be deterministic; discovering the right contracts in arbitrary prose cannot. RFC 0011 supplies proposed requirements, #230/#231 model delivery, and #263 determines whether an obligation is actually satisfied. The resulting graph is only as complete as its declared contracts and observation scope.

The first slice adds witnesses to the explicit edges that exist today, so it ships before any format change.

## Design proposal

The design has four parts: capability identity, discovery and resolution, the witness model, and the rule that reduction never drops an obligation. Each subsection states one part.

### Capability identity and scope

A capability is a named, versioned contract owned by a namespace, and a declaration that a task provides one is only a promise until it is verified and delivered. The rules and an illustrative declaration follow.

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

_Listing 1. Illustrative producer and consumer declarations; not valid issue-dag today. The consumer names its delivery gate, a release, rather than relying on the producer issue closing._

The provider declaration is a promise backed by a planned obligation. It becomes a usable fact only when the approved verification and delivery predicates are established on the applicable basis. For a same-repository producer, a verified result on the required target basis may suffice; a cross-repository producer normally needs a named verified release or explicitly approved commit/deployment/artifact delivery. Completion-only coordination is an explicit typed exception, not a way to launder availability through issue closure.

A declared capability is a promise; only verification and delivery turn it into a fact a consumer can rely on.

### Discovery and resolution

Sources of dependency information differ in how much the compiler may trust them, and resolution must distinguish a missing provider from missing knowledge. Table 1 ranks the sources, Table 2 gives the resolution rules, and Figure 2 shows the main decisions.

| Source | Compiler action |
| --- | --- |
| Approved explicit `.blocked_by` | Retain a declared precedence obligation and witness |
| Approved typed requires/provides | Resolve deterministically under namespace and provider policy |
| Package manifest/lockfile/build graph | Mechanical observation of a relationship; propose the corresponding task dependency unless an explicit profile authorizes a fully specified translation |
| ADR requirement references, API compatibility evidence | Traceable proposal with source span and conditions |
| Shared files/effects/resources | Conflict or impact finding; not by itself a semantic precedence edge |
| Natural-language inference | Hypothesis with evidence, never a binding edge on its own |

_Table 1. Sources of dependency information and what the compiler does with each. Only approved declarations bind; everything else is a proposal or a finding._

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

_Table 2. Resolution rules by situation. Every uncertain case holds the consumer; none is resolved by guessing._

```mermaid
flowchart TD
  REQ["A requirement for a capability"] --> BASE{"Established in the baseline?"}
  BASE -- yes --> SAT["Satisfied: keep a baseline witness"]
  BASE -- no --> INV{"Inventory and evidence complete?"}
  INV -- no --> UNK["unknown: hold"]
  INV -- yes --> COUNT{"Admissible providers?"}
  COUNT -- none --> UNS["unsatisfied_requirement: hold"]
  COUNT -- several --> EQ{"Explicit binding or approved equivalence?"}
  EQ -- no --> AMB["ambiguous: hold"]
  EQ -- yes --> BIND["Bind to the provider obligation"]
  COUNT -- one --> BIND
  BIND --> CROSS{"Provider in another repository?"}
  CROSS -- yes --> REL["Gate on a named release or approved delivery"]
  CROSS -- no --> VER["Gate on verification on the target basis"]
  REL --> HELD["Consumer held until the gate is met"]
  VER --> HELD
```

_Figure 2. The main resolution decisions (conceptual; conflicts and cycles, the last two rows of Table 2, are omitted). Every path that is not a verified baseline ends in a hold until evidence arrives._

Namespace authority, trust admission, contract approval, provider selection and evidence acceptance are distinct. Deterministic tie-breaking is allowed only within an authorized equivalence class; never pick an arbitrary issue number or nearest repo to solve semantic ambiguity. A provider cannot rely circularly on the capability it is supposed to establish unless an independently verified baseline breaks that requirement.

Resolution is deterministic only inside an approved scope, and anything outside that scope is reported as unknown, not as absent.

### Witness and provenance model

Every dependency carries a witness that records which obligation it serves, where the declaration came from and what evidence satisfies it. Table 3 lists the fields, and Figure 3 shows how they relate.

| Field | Meaning |
| --- | --- |
| `obligation_id`, `consumer`, `kind` | Stable requirement identity and subject, `declared`, `capability`, or typed delivery |
| `requirement`, `provider`, `provider_obligation` | Versioned contract and binding (optional provider for baseline) |
| `delivery` | Same-repo basis, named release, explicit pinned artifact/commit or coordination exception |
| `sources[]` | Repository/issue stable IDs, body digests, declaration paths/ranges, index and selection policy references |
| `resolution` | Bound, ambiguous, missing, unknown or invalid; candidate list and exclusion reasons where relevant |
| `satisfaction` | The derived verdict and applicable settlement/availability evidence or missing predicate |

_Table 3. The fields of a witness. Sources and resolution make a dependency explainable; satisfaction says whether it currently holds._

```mermaid
erDiagram
  CONSUMER_TASK ||--o{ OBLIGATION : declares
  OBLIGATION }o--|| CAPABILITY_CONTRACT : requires
  PROVIDER_OBLIGATION }o--|| CAPABILITY_CONTRACT : promises
  OBLIGATION }o--o| PROVIDER_OBLIGATION : "binds to"
  OBLIGATION }o--o| DELIVERY : "gated by"
  OBLIGATION ||--o{ WITNESS : "explained by"
  WITNESS }o--o{ EVIDENCE : cites
```

_Figure 3. Conceptual data model of obligations and witnesses; field names follow Table 3 but the storage layout is not specified here. A consumer's obligation may have no provider (a baseline) and several witnesses, which is why witnesses attach to obligations rather than to edges._

A dependency can have multiple witnesses, and multiple obligations may induce the same pair of endpoints. Retain all of them even if the drawing merges parallel edges. A baseline-satisfied requirement has a witness even though no edge is needed. Explain unresolved requirements too; no invented placeholder task may become dispatchable.

Witnesses belong to obligations, so a merged or hidden edge never loses its reasons.

### Reduction and safety

Transitive reduction simplifies what is drawn, never what is checked. The maintainer's rules follow.

Transitive reduction is a graph projection, not an acceptance rule. With typed release, explicit completion and capability predicates, two paths may share endpoints yet impose different requirements. Do not remove a binding or satisfaction check merely because a path exists. Evaluate readiness over all required obligations or over a formally demonstrated equivalent reduction. Report reduction witnesses separately. A graph renderer may simplify display but must preserve links to full constraints. Pure resource contention remains beside the intent DAG (RFC 0015).

The plan may be valid with an unresolved/ambiguous requirement that holds the affected node; structurally invalid contracts, unauthorized graph inputs and cycles follow the existing fail-closed policy. Do not expose untrusted titles or text in public diagnostics. An unknown provider cannot satisfy a requirement.

Readiness is evaluated over every obligation, however the graph is drawn.

## Technical design

The compiler resolves contracts in a fixed order over captured, replayable inputs, and the first slice explains today's explicit edges before any new format exists. The two paragraphs below give the pipeline and the rollout constraints.

Perform trust admission and canonical input validation; resolve typed contracts against the pinned inventory and baseline; construct the complete witnessed obligation graph; validate cycles/conflicts; derive readiness under the selected satisfaction profile; then emit a reduced presentation. All resolution inputs, including inventory completeness, compatibility policy and evidence references, are captured and replayable. Recompute with the same evaluator in RFC 0013/0014, not a parallel resolver.

The first slice is `taskalisk explain-edge PARENT CHILD` for existing explicit edges, including redundant ones, returning versioned Parley records of the declaration and source. Preserve existing output contracts and provide typed reason codes for nonexistent or unknown edges. Once `issue-dag` specifies a new format/profile, readers must admit it before any body declares it. Compose the new profile with repository-identity, resource, cross-repo PR and trust behavior rather than regressing them. Legacy bodies retain legacy interpretation when using the legacy profile; no claim that closure proves availability. Strict release/settlement profiles must diagnose unmediated consumption edges and hold them until migrated.

The pipeline reduces only at its last step, after every obligation has been checked.

## MUST / SHOULD / COULD / DON'T

The maintainer's normative rules for capability resolution follow, grouped by strength. A conforming implementation is checked against them.

### MUST

These rules are mandatory.

- Treat contracts as approved, versioned input; use exact matching initially and record all provider-resolution decisions and rejected candidates.
- Separate the promise, provider selection, actual capability verification and delivery predicates; use #263 for settlement and #230/#231 for availability.
- Require an explicit scope and namespace authority; distinguish incomplete inventory, missing provider and unsatisfied evidence.
- Retain all original declarations, requirement witnesses and semantic checks regardless of transitive reduction.
- Preserve explicit edges until an approved graph edit changes them; never turn resource overlap or prose inference into precedence automatically.
- Validate the full graph and replay the same captured inputs deterministically; expose typed failures, not silently weakened constraints.
- Bind required capability evidence to exact subject, contract, delivery identity and consumer constraints; for a cross-repository provider, the named release or artifact must contain the verified provider result, avoiding accidental satisfaction by unrelated releases.

An implementation that breaks any of these is not conforming.

### SHOULD

These rules are expected unless a recorded reason says otherwise.

- Prefer direct named provider binding when alternative implementations are semantically distinct; use versioned equivalence policies only with evidence.
- Offer `explain-edge` and a requirement-level `why-not` (RFC 0013); show release-mediated paths in Observatory.

Departing from one of these needs a written reason.

### COULD

These are permitted options.

- Add compatible version ranges, conjunctions or alternative provider requirements under an explicitly specified contract algebra, with deterministic solving and bounded search.
- Export a namespaced capability catalog and compatibility witnesses for ecosystem-level planning.

Both depend on the exact-match foundation shipping first.

### DON'T

These are prohibited.

- Do not let a provider self-certify by `.provides`, prefer a repo implicitly, or choose a provider by sort order outside a proved equivalence class.
- Do not confuse transitive reachability with implication of typed predicates, or package imports with task-level prerequisites without an approved translation.
- Do not assume no edges means no dependencies, or an opaque/closed issue is evidence of consumable software.

Each prohibition stops an inference from being treated as a fact.

## Verification and rollout

Each fixture below has an expected result, and the work ships in five steps. Table 4 lists the fixtures.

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

_Table 4. Verification fixtures and expected results. The pair "empty complete index" and "missing index read" is the test that unknown never collapses into unsatisfied._

Rollout: (1) explicit edge witnesses and offline explanation; (2) issue-dag schema and canonical corpus; (3) namespace/index capture and contract resolution in an opt-in profile; (4) verified release/settlement integration; (5) compare plans, review legacy edge migration, deploy readers and explicitly adopt the profile. A narrow provider resolution slice must never claim settlement before #263 exists.

The first step changes no format and can ship on its own.

## Decisions formerly open

The draft's open questions are settled. The maintainer's rulings follow.

Namespaces are approved policy, exact versions first. Baseline availability uses applicable verification/delivery evidence; legacy closure is labeled a legacy assumption only and cannot attest a release. Multiple providers require explicit binding or approved equivalence. Lockfile/build observations are proposals by default. The encoding, next format number and registry backend belong to the separate issue-dag decision, not to an agent inventing keys in production.

What remains, the encoding and format number, belongs to `flyingrobots/issue-dag`.

## SENSEI WISDOM™

The maintainer's statement of the principle behind this RFC follows.

An edge is a consequence of a requirement, not a substitute for it. A promise to supply a capability is not proof that the capability exists. Deterministic linking of incomplete contracts makes an incomplete plan reproducibly incomplete.

The witness model exists so that every edge can point back to its requirement.

## COOL IDEAS™

Four ideas build on witnessed capabilities but are not part of this RFC. Table 5 lists them.

| Idea | What it would do |
| --- | --- |
| **Linker diagnostics for projects** | Unresolved symbol, ambiguous producer, incompatible version and unavailable delivery, with source spans and proposed remediation. |
| **Capability passports** | Portable verification records for particular releases, with exact provided contracts and artifact digests. |
| **Dependency falsifier** | Challenge an alleged prerequisite or independence claim using bounded integration experiments; propose an edit only when evidence warrants it. |
| **Proof cones and semantic reduction certificates** | Show which exact obligations can be safely reduced and why, not just which arrows can be hidden. |

_Table 5. Ideas that build on witnesses. Each needs the obligation model of this RFC and none is required by it._

Each is a candidate for its own issue once witnesses ship.

## Appendix A. Glossary

The terms below have a specific meaning in this RFC. Table 6 defines them.

| Term | Meaning |
| --- | --- |
| Capability | A namespace-owned, versioned semantic contract that a task can require or promise to provide. |
| Obligation | One requirement a consumer declares, with a stable identity; the unit that witnesses attach to. |
| Provider obligation | A planned obligation by which a task promises to establish a capability. |
| Delivery | How a provided capability reaches a consumer: same-repository basis, named release, pinned artifact or commit, or a coordination exception. |
| Witness | The record of why a dependency exists: sources, resolution and satisfaction. |
| Baseline | Capabilities already established by verified artifacts, needing no current provider task. |
| Discovery universe | The approved scope in which providers are searched: explicit roots, trusted inventories and a versioned index. |
| `provider_unknown` | Resolution result when the inventory or evidence is incomplete; distinct from no provider. |
| Equivalence class | An approved set of providers that may satisfy the same requirement interchangeably. |

_Table 6. Terms with a specific meaning in this RFC. Obligation and witness are the two the rest of the design rests on._

These definitions apply throughout the RFC.

## Appendix B. Prior art

This RFC extends existing Taskalisk work rather than replacing it. Table 7 says what it takes from each source.

| Source | What it contributes | What this RFC adds |
| --- | --- | --- |
| Explicit `.blocked_by` in `issue-dag/2` | Declared precedence between issues | A witness and a reason for each declared edge |
| flyingrobots/taskalisk#230 and #231 (release-aware readiness) | Cross-repository delivery through releases | Typed delivery gates bound to capability obligations |
| flyingrobots/taskalisk#263 (settlement) | Whether an obligation is actually satisfied | Uses it as the satisfaction verdict; never claims settlement first |
| RFC 0011 (design documents as task sources) | Proposed requirements from design documents | Consumes them as proposals, not approved contracts |
| RFC 0015 (scheduling) | Resource contention beside the intent DAG | Keeps shared files and resources out of precedence |

_Table 7. Prior art within Taskalisk and how this RFC uses it. The format change itself belongs to `flyingrobots/issue-dag`._

No external design is cited; the linker analogy in the COOL IDEAS™ section is an analogy, not a source.
