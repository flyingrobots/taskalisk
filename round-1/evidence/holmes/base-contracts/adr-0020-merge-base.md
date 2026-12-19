---
id: ADR-0020
title: "Accept published default-branch read scope"
status: accepted
date: 2026-12-19
deciders: James Ross
related:
  - RFC-0020
  - taskalisk/taskalisk#523
  - taskalisk/taskalisk#545
  - flyingrobots/baker-street#46
---

# ADR-0020: Accept published default-branch read scope

## Context

A fresh clone of `taskalisk/taskalisk` cannot compile its own backlog because `#523` names `flyingrobots/baker-street#46` and the default C2 scope is the home owner only. The flags that widen scope are secure but undiscoverable from the documented first-run command. Doctor and execute preflight still build a home-owner-only scope.

The list of repositories a project depends on is a property of the project. It must be discoverable by a fresh clone, reviewed like other authority files, and fetched from GitHub rather than from the working tree or operator host settings.

This record accepts future required behaviour. Current live planning still uses the home owner plus `--trust-owner` and `--trust-repo`. Live doctor and execute preflight still build a home-owner-only scope. Doctor rejects the plan-style flags. `docs/threat-model.md` C2 and C6 remain the binding shipped policy until a later change updates them. Current shipped operator settings do not grant read scope.

## Decision

Accept RFC-0020 (Editor’s Edition).

After implementation, a repository may publish `.taskalisk/scope.toml` on its default branch. Live runs fetch the regular-file blob at that path from GitHub at the default-branch commit SHA and union it with the home owner, any `--trust-owner` / `--trust-repo` flags, and any additive operator-local grant. The working-tree copy and any repository `settings.toml` (checkout or default-branch) are never parsed as authority. A symlink, directory, or submodule at the published path fails closed.

Amend C2 and C6 as stated in the RFC, when the later implementation updates the threat model. After implementation, C6 is amended only so C2 repository scope may also come from the published allowlist and from an additive operator-local grant. Agent argv, gate commands, sandbox paths, broker paths, and the App key path stay in operator settings outside the checkout.

The future C2 sources are the home owner, the published regular-file allowlist, this run’s CLI flags, and an additive grant from operator settings outside the checkout. The first published list for this repository is exactly `flyingrobots/baker-street`. Operator settings may supply that additional local grant; they cannot replace the published default. A repository `settings.toml` cannot grant read scope.

C1 still runs after admission. Admitting a repository makes that repository’s `OWNER` association count. This decision does not change C1.

## Consequences

- Merging this decision does not change live planning. A documented `taskalisk plan --repo .` succeeds on a fresh clone only after the loader, tests, later documentation updates, and the published file exist.
- After implementation, doctor, execute preflight, and the other live commands share the same scope.
- After implementation, receipts and captures record the default-branch commit and the digest of the published bytes parsed.
- Default-branch mergers gain the ability to change the project’s default read scope; that authority is equivalent to the ability to change the planner.
- C1 still runs. An `OWNER` of an admitted repository is trusted under current C1.
- C6 executable settings and the existing working-tree refusals remain. After implementation, C6 is amended so the published allowlist can supply C2 scope.
- One-run exceptions continue to use the existing CLI flags.
- Until the threat model is updated, a security-policy reader obeys the current threat-model C2 and C6 text.

## Status

Accepted as future required behaviour. Not implemented. Awaiting human merge of the decision pull request. Current planning still uses the home owner plus CLI flags.
