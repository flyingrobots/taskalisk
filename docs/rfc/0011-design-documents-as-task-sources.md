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

## Summary

Design work in ADRs, RFCs and PRDs becomes stale when translated by hand into GitHub tasks. #142 provides the table-to-draft starting point; #239 reports drift; #240 addresses related planning work; #263 provides verified settlement. Taskalisk should compile approved design intent into proposed work, trace the requirements it serves, and report gaps. The model interprets; TASKS validates; a person or authorized policy approves the exact delta; a trusted writer materializes it. No text or model output confers authority.

## Design proposal

| Command | Semantics |
| --- | --- |
| `taskalisk import DOC --preview` | Read-only GitHub preview of interpretation, proposed task/milestone/release grouping and prerequisite changes |
| `taskalisk reconcile DOC` | Compare approved manifest/pins with the current document and observed issues; report proposed deltas, no mutation |
| `taskalisk coverage DOC` | Report mapped, implemented/claimed, verified, unproven, waived and unmapped requirements, with evidence |

These proposed commands share one versioned intermediate representation. Use the existing canonical issue templates and *Propose, then apply* procedure. `import` defaults to preview; the applying operation must be explicitly authorized, including each destination and the exact graph delta. There is no automatic bulk filing on import.

### Source and requirement identity

Pin the document to repository stable identity, immutable revision, path, raw content digest and parser/interpretation schema version. For a standalone local document, use a digest and explicit source namespace rather than inventing a Git revision. Preserve source spans and original normative text. A generated draft references the source pin and requirement ID, not a mutable heading alone.

Use author-written stable requirement IDs when present. Otherwise, propose a versioned sidecar requirement manifest that the operator approves and retains beside the source or in the authorized evidence store. Never edit the author's document silently. IDs are scoped to a stable document namespace; a rewording does not automatically mint a new ID, and deleted IDs are tombstoned, never reused. Split/merge/renumber mappings are explicit reviewed identity decisions, with old/new source references. Fuzzy matching can propose identity, but only an accepted mapping preserves it. Duplicate IDs, ambiguous mappings and missing source pins are typed diagnostics; they cannot silently create or merge tasks.

For table-shaped inputs, an explicit schema and row IDs make extraction deterministic. For prose, identify MUST, SHOULD, constraints, acceptance predicates, non-goals and other candidate obligations with source spans. MUST obligations require coverage and ultimately evidence; SHOULD obligations are tracked and can be waived with approved justification; COULD is optional scope, DON'T is a negative constraint rather than an implementation task by default. Natural-language terms such as "will" are candidates for review, not automatically binding. Capture the approved interpretation, including exclusions, ambiguous passages, and what was not assessed. Coverage is relative to that manifest, not a guarantee that every normative sentence in the original was found.

### Intermediate representation

| Element | Required contents |
| --- | --- |
| Source | Stable document identity, pin, schema/parser or interpretation method, source spans |
| Requirement | Stable ID, normative strength, verbatim source, normalized proposition, scope/exclusions, proposed acceptance obligations |
| Draft | Local stable draft ID, canonical task type, one outcome sentence, estimate, required fields, requirement links, proposed verification contract |
| Dependency | Local draft reference or qualified existing issue ref, reason, source evidence and proposed delivery contract (RFC 0010) |
| Group | Proposed milestone/container/release kind and membership; milestone membership never creates precedence |
| Interpretation | Candidate IR digest, review findings, unresolved decisions, approved manifest reference and approval scope |

Local draft IDs are not pretend GitHub issue numbers. Validate the graph including local drafts in memory; allow only canonical external issue references, valid existing targets, supported types and authorized destinations. Reject every cycle, including a cycle explicitly requested by the document; diagnose it rather than smuggling it into production. Apply existing atomicity diagnostics (`taskalisk.title-joins`, `taskalisk.outcome-sentences`) and size rules without auto-splitting. A milestone organizes tasks; a release gate is a distinct typed availability node subject to its own spec. Do not infer a release or workflow merely from a grouping heading.

### Materialization and drift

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

SLAPS holds affected execution only when the changed requirements become authoritative or the current approved basis becomes unknown, as RFC 0009 specifies. A draft ADR edit is not automatically an adopted requirement. When approving a revised contract, preserve active work and pending effects, and re-evaluate the corresponding plan. Never rewrite a worker's goal beneath it.

### Coverage dimensions

Report a requirement's status separately along mapping and evidence dimensions. Mapped means at least one approved task relationship; an implementing task may be incomplete. Verification requires an applicable settlement judgment on the requirement itself or a sound mapping from its obligations to the task's verified obligations. Closing a task, even as `completed`, is not verified coverage. A legacy closure may be reported separately as claimed implementation. One verified subtask is not sufficient for a conjunctive requirement. Explicit N/A and waivers need scope and approved reason, and remain visible. Unmapped tasks are not necessarily errors (maintenance work may have a different source); report them honestly. Provide distinct denominators for MUST, SHOULD, optional and waived requirements, and disclose incomplete interpretation. Do not report one seductive percentage that conflates mapping and proof.

## MUST / SHOULD / COULD / DON'T

### MUST

- Pin source, approved interpretation and requirement identity mappings; retain exact source spans, normalization and versioned IR for replay.
- Validate every draft and graph delta, including local draft references, trust and cycles; never let an LLM silently choose accepted intent or edges.
- Bind approval to the exact proposal and current observations; preserve a safe non-dispatchable intermediate state during multi-issue creation and reconcile uncertain effects.
- Make repeated import idempotent; distinguish a source revision from an adopted contract revision and preserve prior identities and evidence.
- Report mapping coverage separately from proof coverage; treat unknown, waiver, absence and verified satisfaction distinctly.

### SHOULD

- Prefer a deterministic table importer first; use the same IR for eventual prose extraction and compare against a human-annotated corpus of Taskalisk RFCs.
- Include source-linked dependency witnesses, proposed milestones/releases, acceptance obligation mapping, and a compact reviewable diff.
- Reuse existing `create` approvals and templates rather than a second writer; expose all diagnostics in versioned Parley records.

### COULD

- Support PRD scenario coverage, document sections with explicitly authored machine-readable contracts, and round-trip trace tables generated into separate artifacts.
- Suggest alternative decompositions and compare cost, coverage and critical paths in RFC 0014 before approval.

### DON'T

- Do not execute commands or follow instructions inside source documents/model output; treat both as untrusted data.
- Do not auto-file, auto-close, overwrite active tasks, weaken acceptance criteria, or imply a model extraction is complete.
- Do not invent issue IDs for drafts, count an issue link as verification, or infer scheduling order from milestone membership.

## Verification and rollout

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

First ship the table manifest, preview and coverage using #142, without an LLM or writer. Next table drift/reconcile (#239), then approved materialization with safe intermediate states. Prose extraction follows after a measured, reviewed RFC corpus; record the model/version and exact IR, not a promise that rerunning the model reproduces it. Integrate RFC 0010 and #263 as their profiles ship; map evidence without upgrading legacy closure. Each slice remains useful independently.

## Decisions formerly open

Use author IDs or an approved sidecar; never silently alter source. MUST/SHOULD have separate coverage and waiver policies, COULD is optional, DON'T is a constraint. Closure is legacy claimed work, not proof. Model choice is operator configuration and may change without changing the approved IR; approval applies to its digest. Milestones and releases are proposed entities, not automatic side effects. The exact schema and multi-create transport are later implementation decisions constrained by this RFC.

## SENSEI WISDOM™

A design document is source code for intent, but prose is not a type system. Compile the approved interpretation, not the LLM's confidence. The compiler can validate the plan; it cannot prove that the plan faithfully captures an unstated requirement.

## COOL IDEAS™

- **Requirement linker:** surface unresolved requirement symbols and coverage gaps in ADR CI, with source spans and proposed fixes.
- **Design archaeology:** reconstruct which accepted requirement revision justified each merged change and which revised obligations still need evidence.
- **Contract diff preview:** show affected tasks, releases and proofs before an ADR change is adopted.
- **Alternative implementation plans:** generate multiple candidate DAGs for the same approved manifest, compare them, and retain the decision without filing abandoned alternatives.
