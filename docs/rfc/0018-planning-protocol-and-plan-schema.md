---
title: Taskalisk Planning Protocol and plan/1 schema
summary: Extend RFC 0011 with a formal design-to-execution lifecycle, a versioned taskalisk/plan/1 contract, pre-ratification CI validation, and idempotent GitHub issue materialization.
type: decision
status: draft
visibility: public
authors:
  - James Ross
  - Gemini 4 Hydrogen (Medium)
created: 2026-12-06T19:47:00-08:00
related:
  - flyingrobots/taskalisk#368
  - flyingrobots/taskalisk#264
---

# RFC 0018 · Taskalisk Planning Protocol and `taskalisk/plan/1`

**Decision target for `flyingrobots/taskalisk#368` — extends RFC 0011 (*Design documents as task sources*, proposed in `flyingrobots/taskalisk#264`).**

## Contents

This RFC extends RFC 0011 with the end-to-end planning protocol that turns `"Use Taskalisk to plan XYZ"` into a governed, compiler-validated lifecycle from RFC draft to verified implementation.

- [Topic map](#topic-map)
- [Executive summary](#executive-summary)
- [1. Lifecycle and ownership boundary](#1-lifecycle-and-ownership-boundary)
- [2. The `taskalisk/plan/1` contract](#2-the-taskaliskplan1-contract)
- [3. Proposed CLI surface](#3-proposed-cli-surface)
- [4. MUST / SHOULD / COULD / DON'T](#4-must--should--could--dont)
- [5. Verification and rollout](#5-verification-and-rollout)
- [Appendices](#appendices)

## Topic map

Figure 1 maps the four pillars of this extension: the 12-step lifecycle, the `agent-hub` vs Taskalisk ownership split, the compiled `taskalisk/plan/1` format, and the proposed CLI surface.

```mermaid
mindmap
  root((Taskalisk Planning Protocol))
    Lifecycle
      RFC draft PR and review
      ADR plus plan on same PR
      Pre-ratification CI check
      Idempotent post-merge apply
    Ownership
      Agent Hub owns prose and wide-md
      Taskalisk owns plan schema and validation
      taskalisk-plan skill teaches agents
    Plan Contract
      taskalisk/plan/1 YAML
      Symbolic IDs and satisfies links
      Source revision and digest pin
    CLI Surface
      init check preview diff
      apply reconcile status explain
```

_Figure 1. Topic map for extending RFC 0011 with the Taskalisk Planning Protocol._

The sections below define each pillar and conclude with verification, rollout slices, and appendices; the decision card for `flyingrobots/taskalisk#368` lives on PR #369.

## Executive summary

Taskalisk should own the **design-to-execution lifecycle**, not merely issue-graph execution. Extending RFC 0011 (*Design documents as task sources*) with the **Taskalisk Planning Protocol** connects RFCs, ADRs, implementation plans, `taskalisk` DAG compilation, `taskalisk-execute` delivery, and Observatory settlement into one traceable loop: **one decision → all work**.

Instead of scraping a Markdown table after merge, authors and agents declare a versioned `taskalisk/plan/1` artifact alongside the RFC and ADR on the same PR. CI validates the proposed task graph, critical path, size estimates, and requirement coverage **before** human ratification. After merge, an explicitly authorized `plan apply` step materializes GitHub issues idempotently and recovers cleanly from partial failure.

## 1. Lifecycle and ownership boundary

Formalizing `"Use Taskalisk to plan XYZ"` requires separating human/agent prose conventions from compiler-enforced planning contracts.

### 1.1 The 12-step planning-to-settlement lifecycle

Figure 1.1 and Table 1.1 trace an idea from optional community exploration through pre-ratification validation, idempotent materialization, execution, and verified settlement.

```mermaid
flowchart LR
  D[0. Discussion] --> R[1-2. Draft and finalize RFC PR]
  R --> A[3-4. ADR and plan.yaml on same PR]
  A --> C[5. CI: taskalisk plan check]
  C --> M[6-7. Ratify and merge to main]
  M --> P[8. taskalisk plan apply]
  P --> G[9. Compile issue-dag/2]
  G --> E[10. taskalisk-execute]
  E --> S[11. Verified settlement]
```

_Figure 1.1. End-to-end Taskalisk Planning Protocol connecting RFC 0009, 0011, 0012, and 0017._

| Step | Event | Result |
| --- | --- | --- |
| 0 | Optional GitHub Discussion | Community exploration |
| 1 | Draft RFC PR opened | Design proposal |
| 2 | RFC reviewed and finalized | Candidate design |
| 3 | ADR drafted on the same branch | Explicit decision |
| 4 | `taskalisk/plan/1` file authored | Proposed task graph |
| 5 | Taskalisk validates plan in CI | Reviewable planning evidence |
| 6 | ADR and plan explicitly approved | Authorization |
| 7 | PR merged to `main` | Durable ratification record |
| 8 | Taskalisk materializes approved plan | GitHub issues and edges |
| 9 | Taskalisk compiles adopted DAG | Executable plan |
| 10 | Agents execute via `taskalisk-execute` | Implementation evidence |
| 11 | Requirements verified | Settlement |

_Table 1.1. Steps of the Taskalisk Planning Protocol._

Validating the implementation plan in Step 5 guarantees that reviewers see the proposed task count, hour budget, critical path, and requirement coverage before ratifying the ADR.

### 1.2 Ownership boundary

Never put an invariant exclusively in a skill: skills can be ignored or truncated, whereas a compiler enforces the contract. Table 1.2 separates prose formatting from machine-readable planning contracts.

| Responsibility | Owner |
| --- | --- |
| Markdown formatting and `wide-md` | Agent Hub |
| General documentation standards, generic RFC and ADR templates | Agent Hub |
| Taskalisk RFC/ADR planning profile | Taskalisk |
| Requirement identity and `taskalisk/plan/1` schema | Taskalisk |
| Design-plan validation and idempotent issue materialization | Taskalisk |
| GitHub issue templates (`issue-dag/2`) | Taskalisk |
| Agent planning procedure | `taskalisk-plan` skill |

_Table 1.2. Ownership split between Agent Hub and Taskalisk._

This boundary lets documentation standards evolve independently while Taskalisk enforces graph validity, requirement traceability, and safe materialization. Proposed ecosystem base templates paired with this RFC live at [RFC-TEMPLATE.md](./templates/RFC-TEMPLATE.md) and [ADR-TEMPLATE.md](./templates/ADR-TEMPLATE.md).

## 2. The `taskalisk/plan/1` contract

Instead of scraping a `## Taskalisk Tasks` Markdown table, each planning package pairs an RFC, an ADR, and a versioned YAML plan (for example `docs/plans/0042-observatory.plan.yaml`). Listing 2.1 shows the illustrative `taskalisk/plan/1` shape.

```yaml
schema: taskalisk/plan/1
decision: ADR-0042
tasks:
  - id: report-schema
    type: task
    title: Define observatory report schema
    size_hours: 2
    satisfies: [R001]
    blocked_by: []
    acceptance:
      - Valid report fixtures pass schema validation.
  - id: report-generator
    type: task
    title: Implement deterministic report generator
    size_hours: 4
    satisfies: [R002, R003]
    blocked_by: [report-schema]
    acceptance:
      - Identical inputs produce identical report bytes.
```

_Listing 2.1. Illustrative `taskalisk/plan/1` implementation plan linking symbolic task IDs to ADR requirement IDs._

Symbolic task IDs (`report-schema`, `report-generator`) stay stable before GitHub assigns issue numbers, and `satisfies` distinguishes **planned coverage** (every requirement mapped to tasks) from **verified settlement** (acceptance evidence passing on merged PRs).

## 3. Proposed CLI surface

The commands in Table 3.1 are proposed conceptual subcommands extending RFC 0011; they are not claims about the current `taskalisk` binary.

| Command | Purpose |
| --- | --- |
| `taskalisk plan init` | Scaffold a planning package using the configured documentation profile |
| `taskalisk plan check` | Validate requirements, symbolic tasks, dependencies, and planned coverage |
| `taskalisk plan preview` | Show the proposed graph and GitHub delta without writing |
| `taskalisk plan diff` | Compare two revisions of a plan (cost, critical path, coverage delta) |
| `taskalisk plan apply` | Materialize an explicitly authorized plan idempotently |
| `taskalisk plan reconcile` | Detect divergence between the accepted plan and materialized issues |
| `taskalisk plan status` | Show implementation and verification coverage |
| `taskalisk plan explain` | Trace a task back to its RFC, ADR, ratification PR, and requirements |

_Table 3.1. Conceptual `taskalisk plan` subcommands._

Every write flows through `plan check` and `plan preview` first, preserving RFC 0009's planning-versus-execution separation.

## 4. MUST / SHOULD / COULD / DON'T

Table 4.1 records the normative rules proposed for the RFC 0011 extension.

| Ruling | Requirement |
| --- | --- |
| MUST | Bind the ADR to the exact RFC revision it accepts |
| MUST | Give requirements and planned tasks stable symbolic identities independent of GitHub issue numbers |
| MUST | Validate the proposed graph before ratification |
| MUST | Preserve source revision, digest, authorization, and provenance |
| MUST | Make issue materialization idempotent and recoverable after partial failure |
| MUST | Prevent dispatch from incompletely materialized or unadopted plans |
| MUST | Require authorization for the exact graph delta and destination repositories |
| SHOULD | Automatically publish planning reports on RFC PRs |
| SHOULD | Generate human-readable requirement traceability matrices |
| SHOULD | Support multiple ADRs contributing to one release plan |
| COULD | Automate post-merge materialization under an explicit repository policy |
| COULD | Generate release notes from verified ADR requirements |
| COULD | Detect contradictions between proposed and existing ADRs |
| DON'T | Let an LLM silently reinterpret accepted requirements after ratification |
| DON'T | Treat ordinary PR approval as automatic authorization for arbitrary issue creation |
| DON'T | Delete or rewrite in-flight tasks when an ADR changes |
| DON'T | Equate closed issues with fulfilled design intent |

_Table 4.1. Normative rulings for the Taskalisk Planning Protocol._

Because GitHub issue creation is not transactional across a graph, `plan apply` must reconcile existing materialized issues by symbolic identity and resume cleanly if interrupted mid-graph.

## 5. Verification and rollout

Rollout is sequenced into three read-only-first slices, each gated by RED-to-GREEN tests matching Taskalisk's Parley output schemas.

### 5.1 Rollout slices

1. `taskalisk/plan/1` schema parsing and `taskalisk plan check` / `preview` / `diff` (read-only, zero GitHub writes).
2. Idempotent `taskalisk plan apply` / `reconcile` with partial-failure recovery fixtures.
3. `taskalisk plan status` / `explain` and the `taskalisk-plan` skill entry point.

### 5.2 Verification gates

Each slice must pass RED-to-GREEN unit and fixture tests, and human maintainer ratification on `flyingrobots/taskalisk#368` is required before filing implementation tasks.

## Appendices

The appendices record key terminology introduced by this RFC and the document colophon.

### Glossary

Table A.1 defines the terms introduced by the Taskalisk Planning Protocol.

| Term | Meaning |
| --- | --- |
| `taskalisk/plan/1` | Versioned YAML implementation plan binding symbolic tasks to ADR requirements |
| Planned coverage | Static check that every normative requirement maps to at least one planned task |
| Verified settlement | Runtime/CI check that materialized tasks produced passing acceptance evidence |
| Materialization | Idempotent creation/reconciliation of GitHub `issue-dag/2` issues from an authorized plan |

_Table A.1. Glossary of terms introduced by RFC 0018._

These definitions keep static planning coverage distinct from runtime settlement evidence.

### Colophon

Drafted on 2026-12-06 by James Ross and Gemini 4 Hydrogen (Medium) for `flyingrobots/taskalisk#368` (`.type: decision`). Formatted against `MARKDOWN.md` and `DOCUMENTATION_STANDARDS.md` and checked with `wide-md --check`. Human maintainer sign-off and merge are required before implementation tasks are filed.
