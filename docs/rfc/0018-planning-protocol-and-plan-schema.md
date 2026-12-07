---
id: RFC-0018
title: "Taskalisk Planning Protocol and plan/1 schema"
summary: "Extend RFC 0011 with a formal design-to-execution lifecycle, a versioned taskalisk/plan/1 contract, pre-ratification CI validation, and idempotent GitHub issue materialization."
type: decision
visibility: public
status: draft
stage: draft
created: 2026-12-06T19:47:00-08:00
updated: 2026-12-06T19:55:00-08:00
related:
  - flyingrobots/taskalisk#368
  - flyingrobots/taskalisk#264
---

# RFC-0018: Taskalisk Planning Protocol and `taskalisk/plan/1`

## Summary

This RFC extends RFC 0011 (*Design documents as task sources*, proposed in `flyingrobots/taskalisk#264`) with the **Taskalisk Planning Protocol**: a governed lifecycle that connects an RFC, its accepting ADR, a versioned `taskalisk/plan/1` YAML contract, pre-ratification CI validation, idempotent GitHub issue materialization, and verified requirement settlement. Maintainers, contributors, and AI agents benefit by gaining one traceable path from architectural intent (`One decision -> all work`) to verified execution, and reviewers are asked to evaluate the lifecycle, ownership split, and candidate `taskalisk/plan/1` contract below.

## Motivation

Today, saying *"Use Taskalisk to plan XYZ"* relies on ad-hoc agent steps rather than a compiler-enforced design-to-execution protocol. Design decisions in RFCs and ADRs are translated manually into GitHub `issue-dag/2` issues after merge, which creates three recurring failure modes: reviewers ratify designs before seeing the actual task breakdown, hour budget, or critical path; requirements in prose lose traceability once issues are filed; and partial failures during multi-issue creation can leave incomplete or duplicate graphs in the backlog.

Formalizing the planning protocol now unifies Taskalisk's existing design threads — RFC 0009 (planning vs execution boundary), RFC 0010 (dependency witnesses), RFC 0011 (design documents as task sources), RFC 0012 (falsification and settlement), RFC 0014 (scored forecasts), and RFC 0017 (observatory reports) — before teams scale multi-agent planning across repositories.

## Goals

This proposal aims to make architectural planning as deterministic and auditable as `issue-dag/2` execution.

- Bind every materialized GitHub task back to a ratified ADR, an exact RFC revision, and stable requirement IDs.
- Validate proposed task graphs, size budgets, critical paths, and planned requirement coverage in CI **before** an ADR is ratified and merged.
- Separate prose formatting (`agent-hub` / `wide-md`) from machine-readable planning contracts (`taskalisk/plan/1`) enforced by Taskalisk.
- Make post-ratification GitHub issue materialization idempotent and recoverable after partial failure.

Together, these goals turn *"one decision -> all work"* from a convention into a compiler-checked invariant.

## Non-goals

Keeping this proposal focused avoids coupling Taskalisk's compiler to prose style or premature automation.

- Putting general Markdown formatting, `wide-md`, or generic RFC/ADR prose conventions into the Taskalisk binary (owned by `agent-hub`).
- Scraping Markdown tables such as `## Taskalisk Tasks` as an authoritative input format.
- Requiring an RFC for routine bug fixes or small standalone ADRs.
- Auto-merging or auto-materializing issues from an unapproved PR without explicit authorization.

Excluding these keeps the boundary clean between document authoring and compiled plan execution.

## Proposed design

The Taskalisk Planning Protocol pairs a human-readable RFC and ADR with a machine-readable `taskalisk/plan/1` file on the same PR, validated by Taskalisk in CI prior to ratification and materialized idempotently after merge. A plan is not merely a collection of tasks: it is an **authorized mutation of the work graph** across four orthogonal structures — **Authority** (RFCs, ADRs, requirements), **Organization** (roadmaps, containers, workstreams), **Precedence** (tasks, dependencies, release barriers), and **Delivery** (milestones, releases, outcomes) — with no forced 1:1 hierarchy among them.

Figure 1 shows the 12-step lifecycle from optional community discussion to verified settlement, and Figure 2 shows the five explicit relationships in the canonical work graph.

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

_Figure 1. Twelve-step Taskalisk Planning Protocol connecting RFC 0009, 0011, 0012, and 0017._

```mermaid
flowchart LR
  RFC[RFC] -->|resolved by| ADR[ADR]
  ADR -->|realized through| Plan[Plan]
  Container[Container] -->|contains| Task[Task]
  Task -->|contributes to| Milestone[Milestone]
  Task -->|precedes| TaskB[Downstream Task]
```

_Figure 2. Five explicit relationships in the canonical work graph. Containment, milestone membership, and architectural authority never imply scheduling dependencies._

Never put an invariant exclusively in a skill: skills can be ignored or truncated, whereas a compiler enforces the contract. Under this design, `agent-hub` owns Markdown formatting and base [RFC-TEMPLATE.md](./templates/RFC-TEMPLATE.md) / [ADR-TEMPLATE.md](./templates/ADR-TEMPLATE.md) prose templates, Taskalisk owns the `taskalisk/plan/1` schema, validation, and materialization commands, and the `taskalisk-plan` skill teaches agents how to run the protocol.

Listing 1 illustrates a `taskalisk/plan/1` file (for example `docs/plans/0038-rendering.yaml`) proposing containers, milestones, and tasks with stable symbolic IDs before GitHub assigns issue numbers. During materialization, `apply` translates each task's `container` reference into the target container's ordered `.children` list required by `issue-dag/2`, preserving existing `.children` entries during replanning so discovery walks all planned tasks without clobbering prior children. When multiple ADRs feed one plan, `satisfies` qualifies requirement IDs by decision (`ADR-0038:R-001`); single-decision plans may omit the prefix.

```yaml
schema: taskalisk/plan/1
id: PLAN-0038
decision: ADR-0038
containers:
  - id: rendering
    title: Next-generation rendering
    kind: container
milestones:
  - id: foundation
    title: Rendering foundation
    outcome: The new rendering IR is operational.
tasks:
  - id: define-ir
    type: task
    title: Define rendering IR
    container: rendering
    milestone: foundation
    satisfies: [ADR-0038:R-001]
    blocked_by: []
    size_hours: 4
  - id: implement-validator
    type: task
    title: Implement IR validator
    container: rendering
    milestone: foundation
    satisfies: [ADR-0038:R-002]
    blocked_by: [define-ir]
    size_hours: 3
```

_Listing 1. Illustrative `taskalisk/plan/1` contract proposing containers, milestones, tasks, dependency edges, and decision-scoped requirement links._

Taskalisk exposes eight conceptual `taskalisk plan` subcommands over this contract while keeping bare `taskalisk plan --repo ...` (live `issue-dag/2` compilation) backward-compatible: `init` (scaffold from profile), `check` (validate graph and planned coverage), `preview` (render GitHub delta read-only), `diff` (compare two plan revisions), `apply` (verify the ratified plan digest and materialize the authorized plan), `reconcile` (detect drift between plan and issues), `status` (implementation vs verification coverage), and `explain` (trace any issue back to its RFC, ADR, and requirements).

### Proposed requirements

The candidate requirements below define the behavioral contract for review; they are proposals, not yet accepted policy.

| ID | Proposed level | Requirement |
| --- | --- | --- |
| R-001 | MUST | Bind each ADR to the exact RFC path and SHA-256 digest it accepts. |
| R-002 | MUST | Give requirements (`R-NNN`) and planned tasks stable symbolic IDs independent of GitHub issue numbers. |
| R-003 | MUST | Validate the proposed task graph (acyclic, valid size budgets, 100% planned coverage of `MUST` requirements) in CI before ratification. |
| R-004 | MUST | Bind authorization to the exact plan digest/revision checked before ratification; `apply` must verify the plan still matches it and require new authorization for any revision or replan. |
| R-005 | MUST | Make `taskalisk plan apply` idempotent and recoverable after partial GitHub API failure without creating duplicate issues. |
| R-006 | MUST | Prevent `taskalisk` dispatch from incompletely materialized or unadopted plans. |
| R-007 | MUST NOT | Allow an LLM to silently reinterpret accepted requirements or equate a closed issue with verified settlement. |
| R-008 | SHOULD | Publish a deterministic planning report comment on RFC/ADR PRs showing task count, effort, critical path, and requirement coverage. |
| R-009 | SHOULD | Support multiple ADRs contributing to one release plan, one ADR spanning multiple milestones, and standalone ADRs or tasks where an RFC is unnecessary. |
| R-010 | COULD | Automate post-merge materialization under an explicit repository policy and generate roadmap or release notes from verified requirements. |
| R-011 | MUST | Keep containment, provenance, scheduling, and dependency relationships separate; ordinary containers stay out of the dependency-ready frontier and named release artifacts serve as cross-repository barriers. |
| R-012 | MUST | Allow plans to reference existing tasks, containers, and milestones, and allow authorized replanning without silently changing binding ADR requirements or rescheduling existing work. |
| R-013 | MUST NOT | Infer scheduling dependencies from hierarchy, require a 1:1 mapping among RFCs/ADRs/containers/milestones, or treat native GitHub milestone membership and Taskalisk containment as interchangeable until an explicit correspondence contract is adopted. |

_Table 1. Candidate requirements for RFC-0018. Preserve identifiers across revisions and never reuse retired IDs._

Requirements `R-003` and `R-005` carry the primary implementation complexity because GitHub issue creation is not transactional across a multi-issue graph.

## Alternatives and trade-offs

Table 2 compares the proposed protocol against keeping ad-hoc planning or scraping Markdown tables.

| Alternative | Benefits | Costs or risks | Assessment |
| --- | --- | --- | --- |
| Status quo (ad-hoc manual/skill filing) | Zero new compiler code | No pre-ratification validation, lost traceability, partial-failure duplicates | Reject |
| Scrape `## Taskalisk Tasks` Markdown tables in a skill | No YAML plan file | Fragile prose parsing; invariants live only in a skill agents can skip | Reject |
| Separate standalone planning subsystem | Isolated from RFC 0011 | Duplicates RFC 0009, 0011, 0012, and 0017 contracts | Reject |
| Extend RFC 0011 with `taskalisk/plan/1` + `taskalisk plan` | Compiler-checked pre-merge; idempotent apply; clean `agent-hub` split | Requires defining `taskalisk/plan/1` schema and reconciliation logic | Recommended |

_Table 2. Comparison of alternatives considered for RFC-0018._

Extending RFC 0011 with a versioned YAML contract is preferable because it enforces graph and coverage invariants before ratification without polluting Taskalisk with Markdown style rules; this conclusion would only change if `taskalisk` dropped `issue-dag/2` compilation altogether.

## Impact and risks

Adopting `taskalisk/plan/1` adds a small YAML artifact per multi-task ADR (`docs/plans/NNNN-<slug>.yaml`) and requires a read-only `taskalisk plan check` CI step on RFC/ADR PRs. The primary operational risk is non-transactional GitHub issue creation: if `plan apply` creates 17 of 20 issues and fails—or creates an issue whose HTTP response is lost before recording its number—a naive retry would duplicate issues or leak an incomplete DAG into execution. Mitigation requires embedding a deterministic creation-identity marker so retries locate already-created issues, recording mappings incrementally, and holding dispatch via `R-006` until `plan reconcile` confirms the full graph.

## Validation strategy

The proposal is falsified if `plan check` accepts a plan with cyclic dependencies, orphaned `MUST` requirements, or missing source digests, or if killing `plan apply` mid-flight causes a subsequent `plan apply` to create duplicate GitHub issues. Validation requires RED-to-GREEN schema tests, simulated partial-failure recovery fixtures, and a golden PR planning report fixture matching Taskalisk's Parley output contracts.

## Rollout and reversibility

Rollout proceeds in three reversible slices after `flyingrobots/taskalisk#368` is ratified alongside RFC 0011 (`flyingrobots/taskalisk#264`):

1. `taskalisk/plan/1` schema parsing and read-only `plan check` / `preview` / `diff`.
2. Prerequisite `R-006` dispatch gate (blocking partial/unadopted plan tasks from entering the executable frontier until `plan reconcile` confirms the full graph), followed by idempotent `plan apply` and `plan reconcile` with partial-failure and lost-response recovery tests.
3. `plan status` / `explain` and the `taskalisk-plan` skill entry point.

Because slice 1 is read-only and existing `issue-dag/2` workflows remain untouched, the rollout can be paused or revised at any slice boundary without disrupting active repositories.

## Open questions

Table 3 lists the remaining design questions to settle before or during ADR ratification.

| ID | Question | Blocking decision? |
| --- | --- | --- |
| Q-001 | Should RFC 0018 be merged as a standalone RFC or folded into RFC 0011 once `flyingrobots/taskalisk#264` lands? | No |
| Q-002 | Should `taskalisk/plan/1` schemas and validators be generated from Wesley SDL or hand-authored in Rust + JSON Schema? | No |
| Q-003 | What exact marker/creation-identity mechanism stores symbolic-ID-to-issue-number bindings and recovers when GitHub creates an issue whose response is lost? | Yes |

_Table 3. Open questions for reviewers of RFC-0018._

`Q-003` must be answered before implementing slice 2 (`plan apply`), while `Q-001` and `Q-002` can be resolved independently.

## Prior art and references

This proposal builds directly on Taskalisk's existing RFC series and ecosystem templates:

- `flyingrobots/taskalisk#264`: proposes RFCs 0009–0017, including RFC 0011 (*Design documents as task sources*) that this RFC extends.
- `flyingrobots/taskalisk#368`: tracking decision issue for this planning protocol.
- [RFC-TEMPLATE.md](./templates/RFC-TEMPLATE.md) and [ADR-TEMPLATE.md](./templates/ADR-TEMPLATE.md): proposed ecosystem base templates paired with this RFC.

Unlike pure prose templates, RFC-0018 pairs human-facing Markdown conventions with a compiler-checked `taskalisk/plan/1` contract.

## Acknowledgments

Authored on 2026-12-06 by James Ross (`@flyingrobots`) and Gemini 4 Hydrogen (Medium), incorporating the ecosystem-wide RFC/ADR template separation and `taskalisk/plan/1` design review; formatted against `MARKDOWN.md` and `DOCUMENTATION_STANDARDS.md` and checked with `wide-md --check`.
