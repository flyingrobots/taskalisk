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

## Decision

Accept RFC-0020 (Editor’s Edition).

A repository may publish `.taskalisk/scope.toml` on its default branch. Live runs fetch that file from GitHub at the default-branch commit SHA and union it with the home owner and any `--trust-owner` / `--trust-repo` flags. The working-tree copy and any `settings.toml` (checkout or default-branch) are never parsed as authority.

Amend C2 and C6 as stated in the RFC. The first published list for this repository is exactly `flyingrobots/baker-street`. Operator settings may supply an additional local additive grant; they cannot replace the published default.

## Consequences

- A documented `taskalisk plan --repo .` succeeds on a fresh clone once the file is published.
- Doctor, execute preflight, and the other live commands share the same scope.
- Receipts and captures record the default-branch commit and the published list.
- Default-branch mergers gain the ability to change the project’s default read scope; that authority is equivalent to the ability to change the planner or CODEOWNERS.
- C1, C6 executable settings, and the existing working-tree refusals remain intact.
- One-run exceptions continue to use the existing CLI flags.

## Status

Accepted.
