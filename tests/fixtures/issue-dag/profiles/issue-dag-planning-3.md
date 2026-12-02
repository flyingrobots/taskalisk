# The issue-dag-planning/3 profile

This profile applies the graph rules of [issue-dag-planning/2](issue-dag-planning-2.md) with the following labelled substitutions. It changes deferral and ranking. Edge satisfaction, resource conflict, trust and graph discovery follow the inherited rules.

## Inputs

**I7.** The profile supports both [issue-dag/2](../formats/issue-dag-2.md) and [issue-dag/3](../formats/issue-dag-3.md) in one graph. Each body is judged under its own declared format. Use this profile for every node in the graph, regardless of that node's format.

**I8.** Replace the draft-flag clauses of I4 and I5 with this rule. The draft flag is required and MUST be boolean for every S1 linked pull request of an open node, including a deferred task. The flag is part of the linked pull request observation retained in the plan even when S3 determines status. A flag outside these linked observations is never required. A required unavailable flag makes the plan incomplete under F2.

## Dispatch and ordering

**S3.** An open task is deferred when its decoded record has a `deferred` member or when its declared `.status` is `blocked`. Report a deferred task as `blocked` before applying S2, while retaining its admitted linked pull requests under S1. Other statuses follow S2.

**Q3.** A deferred task does not enter a dispatch batch, including when an admitted open pull request closes it. Its dependency-ready membership under Q1 is unchanged. It remains incomplete and can block its dependents.

**K9.** In K4, `InFlight(u)` is 1 for `wip` or `in-review` and 0 otherwise. `Parked(u)` is 0 for every node. Use K5 and K6 with those terms. Declared `active` and `parked` may still appear in status output and have no effect on rank.

## Compatibility

The effective status and dispatch eligibility of a blocked task with a linked pull request can change for an unchanged issue-dag/2 document. The ranking contribution of declared active and parked states can also change. The profile makes no preservation claim for O4, O5 or O6 in [the version policy](../versions.md#compatibility-claims).
