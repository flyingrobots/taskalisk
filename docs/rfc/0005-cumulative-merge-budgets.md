---
title: Cumulative merge budgets
summary: Plan prospective task merges against measured shared resource limits.
type: decision
visibility: public
status: draft
created: 2026-12-02
related: [../decisions/0001-rust-issue-dag-contract.md, ../topics/output/README.md]
---

# RFC 0005. Cumulative merge budgets

## Summary

A package size ceiling can force a freeing change to merge before a
consumer. A maintainer needs a proposed order with its headroom, an
explanation when a proposed order crosses a bound, and an assessment of
whether the current dispatch batch can be merged in any order.
[Taskalisk #18](https://github.com/flyingrobots/taskalisk/issues/18)

## Design proposal

Attach signed estimates to admitted tasks. Positive values consume
capacity and negative values free it. A repository catalog supplies
capacity, measured usage, its source, and the measurement date. Merge
effects persist after the task completes. Holds and semaphores continue
to describe concurrent execution.

Budget evaluation is advisory and read-only. It computes one feasible
recommendation or prefix, checks an explicit alternative order if
supplied, and flags a batch whose possible prefixes exceed a bound.
A freeing step can produce an advisory dependency when it makes a
previously blocked, otherwise eligible task fit.

## Technical design

Use a fenced `taskalisk-budget` block in the issue body. It has its own
JSON schema and version. The existing planner reads and admits the same
issue body and all its editors under the current trust policy. Then the
budget evaluator reads declarations only from admitted, open modeled
tasks. An omitted estimate contributes zero to this calculation. A new dot key would require a new issue-dag typepack. The separate
block lets this feature retain the published format and planning
profile. [Issue declaration schema](../topics/output/taskalisk-budget.schema.json)

The command reads a captured observation bundle and a local catalog.
The catalog contains pinned measurements. Re-running the command with
the same files and arguments reproduces the budget decisions. The
result names the SHA-256 of both inputs. Unknown budgets, duplicate JSON
members and malformed data fail the run. An untrusted issue is listed
as excluded from budget evaluation. The evaluator leaves its body
unexamined. [Catalog schema](../topics/output/taskalisk-budget-catalog.schema.json)

For each step, find the tasks whose issue prerequisites are satisfied
and whose estimated usage stays between zero and capacity after the
merge. Prefer the fitting task that makes the most currently budget
blocked tasks fit. Break ties using the existing planner ranking.
An explicit order is evaluated in the order given and reports its first
failure. Comparison of candidate orders is repeatable. The recommended
prefix uses a local heuristic and may stop even when an alternative
order could complete more work.

The dispatch batch consists of currently dispatchable tasks. For each
budget, add all negative claims to get the smallest possible usage and
all positive claims to get the largest. A batch is safe for arbitrary
merge order only when both endpoints stay within the budget. Use the
recommended sequence or check another order when the batch is flagged.
Taskalisk records no hard issue edges from budget estimates.

## Verification and rollout

The [budget fixture](../../tests/fixtures/budgets/merge-order.json)
starts with 95 of 100 package bytes consumed. The recommendation puts
the freeing issue first and reports the resulting headroom at every
step. The consumer-first order and the current batch are flagged. A
separate case demonstrates a net-fitting batch with an unsafe prefix.
Additional tests exercise unknown budget names, declared dates, repeated
JSON keys, and excluded or quoted declarations. Capture a representative
repository before relying on the advice for a release.

## Open decisions

Decide whether a future release integrates budget advice into a named
planning profile. Measure recommendation quality against actual merge
histories before choosing a more extensive order search.
