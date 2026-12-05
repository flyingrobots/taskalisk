---
title: Taskalisk design documents as task sources
summary: Turn an ADR, RFC or PRD into proposed tasks, keep them traced to the requirements they serve, and report drift and coverage.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#142
  - flyingrobots/taskalisk#239
  - flyingrobots/taskalisk#240
  - flyingrobots/taskalisk#263
---

# RFC 0011 · Design documents as task sources

**Editor's Edition — ENHANCE; approve as revised.** Keep the deterministic table-first implementation. Add an approved requirement manifest, local draft identities, provenance, idempotent materialization, explicit coverage levels and a safe reconciliation protocol. Do not treat an LLM extraction as the document's complete or approved meaning.

## Contents

This RFC is long, so it opens with the contents, a topic map and an executive summary, and closes with a glossary and prior art.

- [Topic map](#topic-map)
- [Executive summary](#executive-summary)
- [Design proposal](#design-proposal)
- [MUST / SHOULD / COULD / DON'T](#must--should--could--dont)
- [Verification and rollout](#verification-and-rollout)
- [Decisions formerly open](#decisions-formerly-open)
- [SENSEI WISDOM™](#sensei-wisdom)
- [COOL IDEAS™](#cool-ideas)
- [Appendix A. Glossary](#appendix-a-glossary)
- [Appendix B. Prior art](#appendix-b-prior-art)

The executive summary states the proposal; the design proposal says how each piece works.

## Topic map

The proposal has five branches: the commands, how sources and requirements are identified, the intermediate representation, how drafts become issues and drift is reported, and how coverage is measured. Figure 1 shows them.

```mermaid
mindmap
  root((RFC 0011 design documents as task sources))
    Commands
      import with preview
      reconcile
      coverage
    Identity
      Source pins
      Requirement IDs and manifest
      Normative strength
    Intermediate representation
      Requirements and drafts
      Dependencies and groups
      Approved interpretation
    Materialization and drift
      Content-addressed change sets
      Non-dispatchable staging
      Document change consequences
    Coverage
      Mapping
      Proof
      Waivers and unknowns
```

_Figure 1. The topics this RFC covers. Identity comes before everything else, because drift and coverage are meaningless without stable requirement IDs._

Each branch is a subsection of the design proposal.

## Executive summary

Taskalisk should compile approved design intent into proposed tasks, keep each task traced to the requirements it serves, and report drift and coverage, while no document text or model output ever carries authority. The maintainer's summary follows.

Design work in ADRs, RFCs and PRDs becomes stale when translated by hand into GitHub tasks. #142 provides the table-to-draft starting point; #239 reports drift; #240 addresses related planning work; #263 provides verified settlement. Taskalisk should compile approved design intent into proposed work, trace the requirements it serves, and report gaps. The model interprets; TASKS validates; a person or authorized policy approves the exact delta; a trusted writer materializes it. No text or model output confers authority.

The first slice uses a deterministic table importer with no model and no writer, so it ships without any new authority.

## Design proposal

The design has three commands sharing one intermediate representation, and four parts: identity, the representation, materialization and drift, and coverage. Table 1 lists the commands; the subsections cover the parts.

| Command | Semantics |
| --- | --- |
| `taskalisk import DOC --preview` | Read-only GitHub preview of interpretation, proposed task/milestone/release grouping and prerequisite changes |
| `taskalisk reconcile DOC` | Compare approved manifest/pins with the current document and observed issues; report proposed deltas, no mutation |
| `taskalisk coverage DOC` | Report mapped, implemented/claimed, verified, unproven, waived and unmapped requirements, with evidence |

_Table 1. The proposed commands. All three are read-only; writing happens only through an explicitly authorized apply step._

These proposed commands share one versioned intermediate representation. Use the existing canonical issue templates and *Propose, then apply* procedure. `import` defaults to preview; the applying operation must be explicitly authorized, including each destination and the exact graph delta. There is no automatic bulk filing on import.

Figure 2 shows the path from a document to live issues and back to reports.

```mermaid
flowchart LR
  DOC["Design document<br/>ADR, RFC or PRD"] --> PIN["Source pin<br/>identity, revision, digest"]
  PIN --> INTERP["Interpretation<br/>table parser or model"]
  INTERP --> IR["Candidate intermediate representation"]
  IR --> REVIEW["Approval of the manifest<br/>and the exact delta"]
  REVIEW --> PREVIEW["import --preview<br/>read-only"]
  REVIEW --> STAGE["Staged materialization<br/>non-dispatchable or held"]
  STAGE --> READ["Authoritative read-back<br/>and plan validation"]
  READ --> LIVE["Live issues with requirement links"]
  LIVE --> REC["reconcile: drift report"]
  LIVE --> COV["coverage: mapping and proof"]
  DOC -. "later revision" .-> REC
```

_Figure 2. Conceptual path from a design document to issues and reports; the order of review and preview is simplified. Nothing becomes executable until read-back confirms every issue and edge and the plan validates._

Every route from a document to GitHub passes through an approval of the exact delta.

### Source and requirement identity

Drift and coverage only mean something if each requirement has an identity that survives rewording. The maintainer's rules for pins, requirement IDs and normative strength follow.

Pin the document to repository stable identity, immutable revision, path, raw content digest and parser/interpretation schema version. For a standalone local document, use a digest and explicit source namespace rather than inventing a Git revision. Preserve source spans and original normative text. A generated draft references the source pin and requirement ID, not a mutable heading alone.

Use author-written stable requirement IDs when present. Otherwise, propose a versioned sidecar requirement manifest that the operator approves and retains beside the source or in the authorized evidence store. Never edit the author's document silently. IDs are scoped to a stable document namespace; a rewording does not automatically mint a new ID, and deleted IDs are tombstoned, never reused. Split/merge/renumber mappings are explicit reviewed identity decisions, with old/new source references. Fuzzy matching can propose identity, but only an accepted mapping preserves it. Duplicate IDs, ambiguous mappings and missing source pins are typed diagnostics; they cannot silently create or merge tasks.

For table-shaped inputs, an explicit schema and row IDs make extraction deterministic. For prose, identify MUST, SHOULD, constraints, acceptance predicates, non-goals and other candidate obligations with source spans. MUST obligations require coverage and ultimately evidence; SHOULD obligations are tracked and can be waived with approved justification; COULD is optional scope, DON'T is a negative constraint rather than an implementation task by default. Natural-language terms such as "will" are candidates for review, not automatically binding. Capture the approved interpretation, including exclusions, ambiguous passages, and what was not assessed. Coverage is relative to that manifest, not a guarantee that every normative sentence in the original was found.

Requirement identity is an approved decision, not something a matcher infers.

### Intermediate representation

One versioned representation carries everything the three commands need. Table 2 lists its elements.

| Element | Required contents |
| --- | --- |
| Source | Stable document identity, pin, schema/parser or interpretation method, source spans |
| Requirement | Stable ID, normative strength, verbatim source, normalized proposition, scope/exclusions, proposed acceptance obligations |
| Draft | Local stable draft ID, canonical task type, one outcome sentence, estimate, required fields, requirement links, proposed verification contract |
| Dependency | Local draft reference or qualified existing issue ref, reason, source evidence and proposed delivery contract (RFC 0010) |
| Group | Proposed milestone/container/release kind and membership; milestone membership never creates precedence |
| Interpretation | Candidate IR digest, review findings, unresolved decisions, approved manifest reference and approval scope |

_Table 2. Elements of the intermediate representation. The Interpretation element is what makes approval bind to an exact digest rather than to a model's output._

Local draft IDs are not pretend GitHub issue numbers. Validate the graph including local drafts in memory; allow only canonical external issue references, valid existing targets, supported types and authorized destinations. Reject every cycle, including a cycle explicitly requested by the document; diagnose it rather than smuggling it into production. Apply existing atomicity diagnostics (`taskalisk.title-joins`, `taskalisk.outcome-sentences`) and size rules without auto-splitting. A milestone organizes tasks; a release gate is a distinct typed availability node subject to its own spec. Do not infer a release or workflow merely from a grouping heading.

Figure 3 shows, for one illustrative requirement, how traceability and verification attach to it.

```mermaid
requirementDiagram
  requirement offline_replay {
    id: "R-017"
    text: "Offline replay never queries a package registry"
    risk: medium
    verifymethod: test
  }
  element draft_task {
    type: "Draft task with a local ID"
  }
  element settlement {
    type: "Settlement judgment"
  }
  draft_task - satisfies -> offline_replay
  settlement - verifies -> offline_replay
```

_Figure 3. Illustrative traceability for one MUST requirement (the requirement text is an example, not a Taskalisk requirement). A task link alone makes a requirement mapped; only the settlement judgment makes it verified._

The representation is validated as a graph before anything is filed, local drafts included.

### Materialization and drift

Turning drafts into issues is the one step that writes to GitHub, so it is content-addressed, staged and reconciled. The rules follow, then Table 3 gives the consequence of each kind of document change.

A materialization proposal is a content-addressed change set: source/manifest pin, target repo identity, expected observed issue digests, draft IDs, intended edges/group memberships, template versions, and approved exact operation set. Resolve local draft IDs to actual issue IDs only after authorized creation and read-back. If the forge cannot perform the change atomically, stage creation through non-dispatchable drafts or explicitly held issues until all required IDs/edges are verified and a final plan validates; never expose a transient executable incomplete graph. Use existing supported creation primitives; if they cannot represent that safe intermediate state, the slice stays preview-only. Record progress and operation IDs. After lost acknowledgment, inspect authoritative state before retrying; don't create duplicates based on a timeout.

An import of an unchanged approved IR against the same observed materialization returns the same identity and no new drafts/issues. Changed source does not mean every task should be recreated. One requirement can map to many tasks, and one task can serve multiple requirements if it retains one independently mergeable outcome. Mapping provenance is not a scheduling edge or a signature. Persist trusted mapping records; free-form issue note keys may mirror them but cannot establish approval or verified coverage.

| Document change | Consequence |
| --- | --- |
| Added requirement | Unmapped finding and proposed task(s) or mapping to existing work |
| Removed requirement | Report possible obsolete work and downstream impact; preserve history, no auto-close |
| Reworded/modified | Propose explicit equivalence or changed contract; report affected task and acceptance predicates |
| Strengthened bound | Old proof applicability requires evaluation under #263; do not grandfather weaker evidence |
| Changed dependency | Propose graph delta and delivery gates, simulate before apply |
| Split/merge/renumber | Review identity mapping and scope/estimate reconciliation; do not double-count coverage |
| Changed issue independently | Compare expected/current body digests, report drift, refuse unapproved overwrite |

_Table 3. Consequences of each kind of document change. Every row proposes or reports; none closes, rewrites or recreates work on its own._

SLAPS holds affected execution only when the changed requirements become authoritative or the current approved basis becomes unknown, as RFC 0009 specifies. A draft ADR edit is not automatically an adopted requirement. When approving a revised contract, preserve active work and pending effects, and re-evaluate the corresponding plan. Never rewrite a worker's goal beneath it.

A changed document produces proposals and reports; work already in flight changes only when an approved contract does.

### Coverage dimensions

Coverage is reported along separate dimensions, because a link to a task is not proof that a requirement holds. The maintainer's rules follow.

Report a requirement's status separately along mapping and evidence dimensions. Mapped means at least one approved task relationship; an implementing task may be incomplete. Verification requires an applicable settlement judgment on the requirement itself or a sound mapping from its obligations to the task's verified obligations. Closing a task, even as `completed`, is not verified coverage. A legacy closure may be reported separately as claimed implementation. One verified subtask is not sufficient for a conjunctive requirement. Explicit N/A and waivers need scope and approved reason, and remain visible. Unmapped tasks are not necessarily errors (maintenance work may have a different source); report them honestly. Provide distinct denominators for MUST, SHOULD, optional and waived requirements, and disclose incomplete interpretation. Do not report one seductive percentage that conflates mapping and proof.

Mapping coverage and proof coverage are separate numbers with separate denominators.

## MUST / SHOULD / COULD / DON'T

The maintainer's normative rules for design-document import follow, grouped by strength. A conforming implementation is checked against them.

### MUST

These rules are mandatory.

- Pin source, approved interpretation and requirement identity mappings; retain exact source spans, normalization and versioned IR for replay.
- Validate every draft and graph delta, including local draft references, trust and cycles; never let an LLM silently choose accepted intent or edges.
- Bind approval to the exact proposal and current observations; preserve a safe non-dispatchable intermediate state during multi-issue creation and reconcile uncertain effects.
- Make repeated import idempotent; distinguish a source revision from an adopted contract revision and preserve prior identities and evidence.
- Report mapping coverage separately from proof coverage; treat unknown, waiver, absence and verified satisfaction distinctly.

An implementation that breaks any of these is not conforming.

### SHOULD

These rules are expected unless a recorded reason says otherwise.

- Prefer a deterministic table importer first; use the same IR for eventual prose extraction and compare against a human-annotated corpus of Taskalisk RFCs.
- Include source-linked dependency witnesses, proposed milestones/releases, acceptance obligation mapping, and a compact reviewable diff.
- Reuse existing `create` approvals and templates rather than a second writer; expose all diagnostics in versioned Parley records.

Departing from one of these needs a written reason.

### COULD

These are permitted options.

- Support PRD scenario coverage, document sections with explicitly authored machine-readable contracts, and round-trip trace tables generated into separate artifacts.
- Suggest alternative decompositions and compare cost, coverage and critical paths in RFC 0014 before approval.

Both build on the table importer and its manifest.

### DON'T

These are prohibited.

- Do not execute commands or follow instructions inside source documents/model output; treat both as untrusted data.
- Do not auto-file, auto-close, overwrite active tasks, weaken acceptance criteria, or imply a model extraction is complete.
- Do not invent issue IDs for drafts, count an issue link as verification, or infer scheduling order from milestone membership.

Each prohibition keeps document text and model output from acting as authority.

## Verification and rollout

Each fixture below has a required result, and the work ships in independently useful slices, starting with no model and no writer. Table 4 lists the fixtures.

| Fixture | Required result |
| --- | --- |
| Three-row deterministic table, local refs, existing task | Stable draft IDs, valid edges and source-linked requirements |
| Re-import unchanged approved manifest with observed materialization | Same plan/draft IDs, no new mutations |
| Duplicate or missing IDs, ambiguous rewording | Explicit mapping review or refusal; no guessed identity |
| Added/removed requirement | Unmapped proposal / possible-obsolete finding, no automatic closure |
| Requirement split/merge with existing tasks | Proposed identity and mapping delta, no double-counting |
| IR contains cycle (whether source also has it or not) | Refuse graph with witness |
| Body changed after approval / partial or unknown create outcome | Refuse stale write or reconcile; no duplicate and no premature dispatch |
| Closed task without applicable evidence | Legacy claimed implementation only, not verified requirement |
| MUST requires two obligations, only one verified | Partially verified/unproven, not full proof coverage |
| Prompt injection in a document | Data only; no new authority or executed commands |

_Table 4. Verification fixtures and required results. Several cases test what must not happen: no guessed identity, no duplicate, no promotion of a closure to proof._

First ship the table manifest, preview and coverage using #142, without an LLM or writer. Next table drift/reconcile (#239), then approved materialization with safe intermediate states. Prose extraction follows after a measured, reviewed RFC corpus; record the model/version and exact IR, not a promise that rerunning the model reproduces it. Integrate RFC 0010 and #263 as their profiles ship; map evidence without upgrading legacy closure. Each slice remains useful independently.

The first slice reads tables and reports; it adds no authority to write anything.

## Decisions formerly open

The draft's open questions are settled. The maintainer's rulings follow.

Use author IDs or an approved sidecar; never silently alter source. MUST/SHOULD have separate coverage and waiver policies, COULD is optional, DON'T is a constraint. Closure is legacy claimed work, not proof. Model choice is operator configuration and may change without changing the approved IR; approval applies to its digest. Milestones and releases are proposed entities, not automatic side effects. The exact schema and multi-create transport are later implementation decisions constrained by this RFC.

What remains is implementation detail, bounded by the rules above.

## SENSEI WISDOM™

The maintainer's statement of the principle behind this RFC follows.

A design document is source code for intent, but prose is not a type system. Compile the approved interpretation, not the LLM's confidence. The compiler can validate the plan; it cannot prove that the plan faithfully captures an unstated requirement.

The approved manifest is what makes a document compilable.

## COOL IDEAS™

Four ideas build on traced requirements but are not part of this RFC. Table 5 lists them.

| Idea | What it would do |
| --- | --- |
| **Requirement linker** | Surface unresolved requirement symbols and coverage gaps in ADR CI, with source spans and proposed fixes. |
| **Design archaeology** | Reconstruct which accepted requirement revision justified each merged change and which revised obligations still need evidence. |
| **Contract diff preview** | Show affected tasks, releases and proofs before an ADR change is adopted. |
| **Alternative implementation plans** | Generate multiple candidate DAGs for the same approved manifest, compare them, and retain the decision without filing abandoned alternatives. |

_Table 5. Ideas that build on requirement traceability. Each needs the manifest and intermediate representation of this RFC._

Each is a candidate for its own issue once the table importer ships.

## Appendix A. Glossary

The terms below have a specific meaning in this RFC. Table 6 defines them.

| Term | Meaning |
| --- | --- |
| Source pin | The stable repository identity, immutable revision, path, content digest and parser version a document was read at. |
| Requirement manifest | The approved, versioned list of a document's requirements and their stable IDs, kept beside the source when the author wrote none. |
| Intermediate representation (IR) | The versioned structure shared by `import`, `reconcile` and `coverage`. |
| Local draft ID | A stable identifier for a proposed task before it exists on GitHub; never a pretend issue number. |
| Materialization | Turning approved drafts into GitHub issues through a content-addressed change set. |
| Drift | A difference between the approved manifest and the current document or observed issues. |
| Mapping coverage | Whether a requirement has at least one approved task relationship. |
| Proof coverage | Whether a requirement has an applicable settlement judgment. |
| Tombstone | A retired requirement ID that is never reused. |

_Table 6. Terms with a specific meaning in this RFC. The difference between mapping coverage and proof coverage is the one readers most often blur._

These definitions apply throughout the RFC.

## Appendix B. Prior art

This RFC generalizes two existing Taskalisk issues and depends on two other designs. Table 7 says what each contributes.

| Source | What it contributes | What this RFC adds |
| --- | --- | --- |
| flyingrobots/taskalisk#142 (drafting tasks from an RFC task table) | The table-to-draft starting point | A requirement manifest, local draft IDs and preview |
| flyingrobots/taskalisk#239 (RFC row drift) | Drift reporting for table rows | Drift for any requirement, with a consequence per change type |
| flyingrobots/taskalisk#263 (settlement) | Verified completion | The basis for proof coverage, kept separate from mapping |
| RFC 0010 (capability contracts) | Delivery contracts for dependencies | The dependency element of the intermediate representation |
| RFC 0009 (planning and execution boundary) | When execution holds work | Applied when changed requirements become authoritative |
| Existing body warnings (`taskalisk.title-joins`, `taskalisk.outcome-sentences`) | Atomicity diagnostics | Applied to drafts without auto-splitting |

_Table 7. Prior art within Taskalisk and how this RFC uses it. The first slice is #142 extended, not a new system._

No external design is cited; the requirement IDs used in examples are illustrative.
