---
id: RFC-NNNN
title: "{Short descriptive title}"
summary: "{One sentence stating the proposed change, who benefits, and why it matters.}"
type: explanation
visibility: public
status: draft
stage: draft
created: YYYY-MM-DDTHH:MM:SS-08:00
related: []
---

# RFC-NNNN: {Title}

## Summary

{Describe the proposed change in one paragraph: open with the proposal, explain who benefits and why it matters, and close with what this RFC asks reviewers to decide.}

## Motivation

{State the problem that exists today and why it is worth solving now. Include observed evidence, examples, or current limitations, and close with the consequence of doing nothing.}

## Goals

{Summarize the intended outcomes before listing each measurable goal.}

- {An outcome the proposal intends to achieve.}

{Close with how these goals relate to the motivation above.}

## Non-goals

{State why these boundaries keep the proposal focused before listing explicit exclusions.}

- {An outcome explicitly outside this proposal's scope, noting where it lives instead if tracked elsewhere.}

{Close with a reminder that non-goals are not implied rejections of future work.}

## Proposed design

{Explain the proposed architecture, behavior, interfaces, data model, and invariants. Open with a Mermaid diagram (`flowchart`, `sequenceDiagram`, `stateDiagram-v2`, etc.) whenever structure, flow, or state transitions are clearer visually than in prose, and follow every figure or listing with an italic caption (`_Figure 1. ..._`, `_Listing 1. ..._`). Include a concrete example of the intended experience, and close with the core invariant the design must preserve.}

### Proposed requirements

{Introduce the candidate requirements below; these are proposals for review, not accepted policy.}

| ID | Proposed level | Requirement |
| --- | --- | --- |
| R-001 | MUST | {One observable requirement.} |
| R-002 | SHOULD | {One expected behavior with justified exceptions.} |

_Table 1. Candidate requirements for RFC-NNNN. Preserve identifiers across revisions and never reuse retired IDs._

{Close by noting which candidate requirements carry the highest implementation cost or risk.}

## Alternatives and trade-offs

{Introduce the alternatives evaluated and why the proposed design is compared against the status quo.}

| Alternative | Benefits | Costs or risks | Assessment |
| --- | --- | --- | --- |
| Status quo | {Benefits of keeping current behavior.} | {Costs or risks of doing nothing.} | {Reject / baseline} |
| Proposed design | {Benefits of the proposal.} | {Costs or risks of the proposal.} | {Recommended} |
| {Alternative} | {Benefits.} | {Costs or risks.} | {Reject / defer} |

_Table 2. Comparison of alternatives considered for RFC-NNNN._

{Explain why the proposed approach is preferable and what evidence or constraint change would flip that conclusion.}

## Impact and risks

{Discuss relevant compatibility, migration, security, privacy, performance, resource bounds, failure modes, operability, and accessibility. Identify mitigations and remaining risks, omitting irrelevant topics, and close with the highest-priority risk to monitor.}

## Validation strategy

{Describe observable success criteria, evidence, tests, experiments, or counterexamples that could falsify the proposal. Identify assumptions that still need testing and close with what must be proved before ratification.}

## Rollout and reversibility

{Describe migration, incremental delivery, compatibility, rollback or recovery, and any irreversible steps where applicable. Close with the safe rollback boundary.}

## Open questions

{Summarize the unresolved questions for reviewers before listing them below.}

| ID | Question | Blocking decision? |
| --- | --- | --- |
| Q-001 | {Question for reviewers.} | Yes / No |

_Table 3. Open questions for reviewers; remove the example row if none remain._

{Resolve blocking questions before acceptance or explicitly exclude them from the decision's scope.}

## Prior art and references

{List the relevant specifications, implementations, discussions, issues, experiments, or sources, noting what each contributes.}

- {Relevant specification, implementation, discussion, issue, experiment, or source.}

{Close with how this proposal builds on or diverges from the listed prior art.}

## Acknowledgments

{Credit contributors and reviewers whose ideas, issues, or pull requests informed this proposal, and note the authoring date and formatting checks applied.}
