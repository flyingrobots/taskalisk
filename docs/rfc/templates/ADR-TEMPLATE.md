---
id: ADR-NNNN
title: "{Short descriptive title}"
summary: "{One sentence stating what was decided, for whom, and why it matters.}"
type: decision
visibility: public
stage: draft
disposition: null
created: YYYY-MM-DDTHH:MM:SS-08:00
rfc: null
supersedes: []
plan: null
related: []
---

# ADR-NNNN: {Title}

## Decision

{State the decision in the first sentence: what is accepted, rejected, or deferred. Identify the scope, effective conditions, and material exclusions in plain, direct language. Close with what this decision authorizes or prohibits.}

## Context

{Briefly summarize the problem, constraints, and decision drivers. Link the exact RFC, relevant prior decisions, and supporting evidence rather than duplicating the design discussion. Close with the constraint or question that forced this decision.}

## Rationale

{Explain why this decision was made in one opening claim, followed by the decisive trade-offs, rejected alternatives, and any material dissent or uncertainty. Close with what evidence or assumption the rationale rests on.}

## Binding requirements

{Introduce the authoritative requirement set below and note whether it adopts RFC requirements verbatim, amends them, or adds new constraints.}

| ID | Level | Requirement or exact RFC reference | Verification criteria |
| --- | --- | --- | --- |
| R-001 | MUST | {Requirement or exact RFC reference.} | {Observable passing evidence.} |
| R-002 | SHOULD | {Requirement or exact RFC reference.} | {Expected evidence or justified exception.} |

_Table 1. Authoritative binding requirements for ADR-NNNN. Use `MUST NOT` for prohibitions, `MAY` for permitted options, and `SHOULD NOT` for discouraged behavior; rejected or deferred proposals impose no implementation requirements._

{Summarize any explicit exclusions or amendments from the candidate RFC requirements.}

## Consequences

{Summarize the overall trade-off accepted by this decision before listing positive, negative, and risk outcomes.}

- Positive: {Expected benefit.}
- Negative: {Accepted cost, limitation, or technical debt.}
- Risk: {Remaining risk and its mitigation or explicit acceptance.}

{State how the accepted costs and risks will be monitored.}

## Adoption and rollout

{State prerequisites, compatibility commitments, migration order, recovery strategy, and any conditions on adoption. Close with the condition required before rollout begins.}

## Implementation plan

{For work coordinated by Taskalisk, link the versioned `taskalisk/plan/1` artifact identified in the frontmatter without duplicating its task graph here. If no implementation plan is needed, state why; rejected or deferred proposals do not authorize implementation, though separately authorized research or follow-up work may be planned independently.}

## Settlement criteria

{Define the decision-level evidence required to declare the adopted intent fulfilled, including integration, migration, performance, negative, or independent verification gates. For a rejection or deferral, state the disposition record or reconsideration trigger instead.}

## Reconsideration and supersession

{Identify the concrete evidence, changed constraints, or events that would justify revisiting this decision. Replace an effective decision with a new ADR rather than silently rewriting it.}

## References

{List the exact RFC revision, prior ADRs, reviews, experiments, or specifications that support this decision in IEEE style where applicable.}

- [1] {Author or team, "Title," Venue or repository, Date. [Online]. Available: URL — State what this supports.}

{Close with a colophon note naming the date, human and AI authors, formatting checks applied, and ratification status.}
