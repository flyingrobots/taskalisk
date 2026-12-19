---
id: RFC-0020
title: "Published default-branch read scope"
summary: "Let a repository publish a reviewed default-branch allowlist so a fresh clone can plan across the repositories that its backlog actually names, without reading checkout files or operator host settings."
type: explanation
visibility: public
status: accepted
stage: accepted
created: 2026-12-18T23:38:43-08:00
accepted: 2026-12-19
related:
  - taskalisk/taskalisk#523
  - taskalisk/taskalisk#545
  - flyingrobots/baker-street#46
  - ../threat-model.md
  - README.md
  - ADR-0020
---

# RFC-0020: Published default-branch read scope

## Executive summary

A fresh clone of `taskalisk/taskalisk` cannot compile its own backlog. Issue `#523` names `flyingrobots/baker-street#46`, and the default read scope is the home owner only. The flags that widen scope are secure but undiscoverable from the documented first-run command.

This RFC accepts that the home repository may publish `.taskalisk/scope.toml` on its default branch. Every live planner fetches that file from GitHub at the default-branch commit SHA and unions it with the home owner and any `--trust-owner` / `--trust-repo` flags. The working-tree copy, any checkout `settings.toml`, and any default-branch `settings.toml` are never parsed as authority.

The published file is a C2 declaration only. C1, C6, and the existing refusals of working-tree and repository settings remain intact. One-run exceptions stay on the CLI flags.

## Motivation

Read scope (C2) and author trust (C1) are separate gates. C2 decides which repositories may be fetched. C1 decides whose issues inside that scope may become nodes. Today C2 defaults to the home owner and extends only with CLI flags. Ordinary `taskalisk plan` loads no configuration file for the decision.

That design is secure for an operator who already knows the flags. It fails for the documented first run. `README.md`, `AGENTS.md`, and the FAQ begin with `taskalisk plan --repo .`. On 2026-12-18 the installed 0.1.0 binary, run from a checkout of this repository against live GitHub, exited 2 with an unresolved reference to `flyingrobots/baker-street#46`. The remedy text did not name `--trust-repo`. Doctor exhibited the same home-owner-only scope and rejected the plan-style flag. Issue `#545` already records the doctor and execute preflight gap.

The list a project needs is a property of the project, not of one laptop. A home-directory file cannot teach a fresh clone. A checkout file can be dirty, on a feature branch, or supplied by an opened pull request. Execute already treats that class of file as hostile. The remaining candidate is a file on the default branch, fetched from GitHub at a named commit, and restricted to a pure read-scope allowlist.

## Goals

- A fresh clone of a repository whose default branch publishes a valid `.taskalisk/scope.toml` can run the documented `taskalisk plan --repo .` and follow the references that list admits.
- A missing published file preserves today’s default: home owner plus CLI flags.
- An unreadable, oversized, or invalid published file fails the run closed.
- Plan, doctor, edit, parked, views, audit, and execute preflight use the same admitted scope.
- C1 author and editor trust remains independent of C2 repository scope.
- Agent argv, gate commands, sandbox paths, broker paths, and the GitHub App key path remain in operator settings outside the checkout.
- Every live receipt names the default-branch commit, the published file’s presence and digest (or absence), and the admitted owners and repositories by source.

## Non-goals

- Changing C1, C3, C17, or C18.
- Putting commands, host paths, tokens, or the App key in any repository file.
- Making `~/.config` or `--config-dir` the project’s default read list.
- Inferring scope from token permissions, frontmatter, or CODEOWNERS.
- Automatically inheriting an upstream list into a fork.
- Replacing the CLI flags for one-run exceptions.
- Deciding delivery across repository boundaries (RFC 0019).

## Proposed design

The planner builds one read scope before discovery. The home owner is always present. The published default-branch list may add owners or repositories. CLI flags may add more for this run. The working tree never contributes.

### Published file

Path: `.taskalisk/scope.toml` on the home repository’s default branch.

Version 1 schema (strict):

```toml
version = 1
repositories = ["flyingrobots/baker-street"]
owners = []
```

- Prefer `repositories`. Use `owners` only when the project truly plans every repository under that owner.
- Parser rejects unknown keys, missing or unsupported `version`, empty names, names containing whitespace or control characters, and files larger than 16 KiB.
- Names compare case-insensitively, matching GitHub.
- The file contains no login allowlist, no command, and no host path.

The first published list for this repository is exactly `repositories = ["flyingrobots/baker-street"]` with `owners = []`.

### Fetch rule

A live run resolves the home repository, asks GitHub for its default branch and current commit SHA, and fetches `.taskalisk/scope.toml` at that SHA via the contents API. The fetch is pinned to the commit so the receipt can name the exact bytes.

The planner never parses the working-tree copy, never runs `git show` against a local branch as authority, and never reads `.taskalisk/settings.toml` from the checkout or the default branch. If a working-tree copy exists and differs, the run reports that it was ignored. The GitHub blob is the only published input.

| Observation | Result |
|-------------|--------|
| HTTP 404 at the pinned commit | No published list. Scope = home owner + CLI flags. |
| File present and valid | Union published owners and repositories into the scope. |
| File present and invalid, oversized, or not UTF-8 | Fail closed. Do not plan. |
| GitHub unavailable or default-branch commit unresolvable | Fail closed. |
| Working-tree copy present | Ignore as authority; optionally report. |

### Effective scope

Union of:

1. the home repository’s owner,
2. `owners` and `repositories` from a present and valid published file,
3. `--trust-owner` and `--trust-repo` on this run.

CLI flags widen only. They do not narrow the published list and do not rewrite the file. Admission is not authorization: if the token cannot read an admitted repository, the run fails closed.

C1 still runs after a repository is in scope. Publishing a repository never trusts its authors or editors.

### Shared loader

The published loader sits in front of the existing C2 builder used by plan and the other live commands. Live doctor and execute preflight use the same loader, closing the gap recorded in `#545`. Offline replay uses the scope recorded in the bundle or evaluation record and does not refetch.

### What execute continues to refuse

`load_operator_settings` still requires the operator directory and `settings.toml` to sit outside the worktree, notices checkout `.taskalisk/settings.toml` with `symlink_metadata`, and never parses it. Repository settings cannot supply the agent, sandbox, or broker. The App key path remains an absolute host path in operator settings. The published allowlist is a C2 declaration, not a C6 settings file.

### Error text

An out-of-scope finding names the reference and the two grants that would admit it: publish or update `.taskalisk/scope.toml` on the default branch, or pass `--trust-repo` / `--trust-owner` for this run.

### Policy amendments

**C2** (amended): The scope is the home owner, extended with the published default-branch allowlist fetched from GitHub at the default-branch commit, and with `--trust-owner` and `--trust-repo`. The declaration is the reviewed file, the flags, or both. Out-of-scope issues are never fetched.

**C6** (amended): Agent argv, gate commands, sandbox paths, broker paths, and the App key path come only from the operator configuration directory. C1 login allowlists stay operator or CLI declarations. C2 repository scope may also come from the published allowlist. A repository `settings.toml` remains unable to supply commands, host paths, login allowlists, or read scope.

**Core invariant**: Taskalisk fetches an issue only when its repository is inside a scope assembled from the home owner, a GitHub blob at the home default-branch commit, and this run’s CLI flags, and it never takes that scope from the working tree or from `settings.toml`.

### Requirements

| ID | Level | Requirement |
|----|-------|-------------|
| R-001 | MUST | A live compile loads `.taskalisk/scope.toml` only from GitHub at the home repository’s default-branch commit SHA. |
| R-002 | MUST | A missing published file leaves the default scope as the home owner plus CLI flags. |
| R-003 | MUST | An unreadable or invalid published file fails the run closed and fetches no issue the home-owner default would have refused. |
| R-004 | MUST | The working-tree copy of `.taskalisk/scope.toml` is never parsed as authority. |
| R-005 | MUST | Neither checkout nor default-branch `.taskalisk/settings.toml` supplies read scope, login trust, agent argv, or host paths. |
| R-006 | MUST | Plan, doctor, edit, parked, views, audit, and execute preflight use the same admitted scope. |
| R-007 | MUST | C1 author and editor checks still run for every issue in an admitted repository. |
| R-008 | MUST | The receipt and capture record the default-branch name and commit, the published file’s presence and digest (or absence), and the admitted owners and repositories by source. |
| R-009 | MUST | Offline replay uses the recorded scope and does not refetch the published file. |
| R-010 | MUST | An out-of-scope finding names the reference and the published-file or CLI grant that would admit it. |
| R-011 | MUST | The first published list for this repository names only `flyingrobots/baker-street` in `repositories` and leaves `owners` empty. |
| R-012 | SHOULD | A run reports when a working-tree `.taskalisk/scope.toml` exists and was ignored. |
| R-013 | MAY | Operator settings outside the checkout may add a local read-scope grant for that operator. The local grant is additive only; it cannot replace or narrow the published project default. |

## Alternatives considered

| Alternative | Assessment |
|-------------|------------|
| Status quo (CLI flags only) | Insufficient for clone-time use. |
| `~/.config` / `--config-dir` as project default | Fresh clone has no such file. Optional local grant remains available (R-013). |
| Working-tree `.taskalisk/scope.toml` | Rejected. A branch, dirty tree, or opened PR becomes authority. |
| Default-branch `.taskalisk/settings.toml` | Rejected. Mixes read scope with agent argv, host paths, and the App key. |
| Frontmatter or CODEOWNERS | Rejected. Frontmatter is attacker-writable (C17); CODEOWNERS is people, not scope (C18). |
| Implicit trust of every repository the token can read | Rejected. Token visibility is not a project declaration. |
| Published `.taskalisk/scope.toml` fetched at the default-branch commit | Accepted. |

## Impact and risks

Compatibility is preserved for repositories that publish no file. CLI flags remain additive. Receipts and captures gain fields.

The residual risk is that a default-branch merger can add a repository to the list. That is the same authority that can change the planner, the skill, or CODEOWNERS. Mitigations: review on the file (CODEOWNERS protection recommended if the repository already protects other authority files), a receipt that names the commit and list, and CLI flags for one-run exceptions. A malicious published list can cause the planner to read issues in a repository the maintainers named; C1 still drops untrusted authors there, and C2 still refuses every repository the list does not name.

Performance cost is one default-branch commit lookup and one contents read per live run. Failure modes remain fail-closed.

## Validation strategy

The proposal is false if a checkout file can widen scope, if a missing file changes today’s default, if an invalid published file still plans, or if doctor and plan disagree. The observable cases in the original draft remain the acceptance tests. The shared loader, fail-closed parser, working-tree ignore, settings refusal, and receipt fields must be tested before the file is published on this repository.

## Rollout

1. Accept this RFC and ADR-0020 (C2 and C6 amendments).
2. Implement the loader, shared command wiring, receipt fields, error remedies, and tests. A missing file keeps the home-owner default.
3. Teach doctor and execute the same scope.
4. Update the threat model, skill doctrine, README, FAQ, and findings remedies.
5. Merge `.taskalisk/scope.toml` listing only `flyingrobots/baker-street`.
6. Confirm that a documented `taskalisk plan --repo .` compiles.

Rollback of the compiler is a revert. Rollback of a published list is a reviewed merge that removes the entry.

## Closed questions

| ID | Decision |
|----|----------|
| Q-001 | Version 1 allows `owners`. This repository leaves it empty. |
| Q-002 | Operator settings may add a local additive grant (R-013). It cannot replace the published default. |
| Q-003 | CLI flags widen only. |
| Q-004 | Protect the file with CODEOWNERS if this repository already protects other authority files. |
| Q-005 | Pin the contents fetch to the default-branch commit SHA. |
| Q-006 | The first list is exactly `flyingrobots/baker-street`. |

## Prior art

Default-branch contents fetch already used for CODEOWNERS. Checkout ignore already used for execute settings. Reviewed `.taskalisk/` configuration already documented for views enrollments. This RFC diverges from `#545` by refusing to make operator settings the project’s clone-time default.
