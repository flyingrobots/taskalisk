---
title: Taskalisk capability contracts and dependency witnesses
summary: Derive dependencies by matching what tasks require and provide, and give every compiled edge a witness that says why it exists.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#230
  - flyingrobots/taskalisk#231
  - flyingrobots/taskalisk#240
  - flyingrobots/taskalisk#263
---

# RFC 0010 · Capability contracts and dependency witnesses

## Summary

Today a dependency exists only because someone wrote it: a task's `.blocked_by` names an issue, and the compiled edge cites that frontmatter as its evidence. That records which issue comes first, not why. This RFC proposes that a task may also declare the capabilities it requires and the capabilities it provides, that the compiler resolve dependencies by matching those declarations, and that every compiled edge carry a witness naming its reason and, across a repository boundary, how the result is delivered. The maintainer asked on 2026-12-05 how dependencies can be found deterministically; the answer here is that evaluating declared dependencies can be fully deterministic, while discovering them from prose cannot, so the goal is to shrink what must be inferred.

The honest limit stays in view throughout: compiling incomplete contracts deterministically gives a deterministic plan, not a complete one.

## Design proposal

A capability is a stable, namespaced name for something a task makes true and another task needs, such as `echo.receipts.replay`. Listing 1 shows two tasks in a future format version.

```yaml
# flyingrobots/echo#123
.requires: [echo.receipts.v3]
.provides: [echo.receipts.replay]

# flyingrobots/jim#456
.requires: [echo.receipts.replay]
.provides: [jim.history.inspector]
```

_Listing 1. Illustrative contracts, not valid `issue-dag/2`. The dependency of jim#456 on echo#123 follows from matching names, not from either body's prose._

Any new `.` key is a new `issue-dag` version, owned and specified by flyingrobots/issue-dag; this RFC proposes behaviour, and the key names and encoding are that repository's decision. `.blocked_by` stays: an explicit edge is still the strongest source.

### Discovery sources

Not every source of a dependency deserves the same trust. Table 1 ranks them.

| Source | Strength | Compiler action |
| --- | --- | --- |
| Explicit approved edge (`.blocked_by`) | Declared | Edge |
| Typed capability contract | Resolvable under policy | Edge with a capability witness |
| Package or lockfile metadata | Observed | Proposal, or edge when a policy admits it |
| Requirement references (RFC 0011) | Traceable | Proposal |
| Build or import dependency | Observed | Proposal |
| API compatibility analysis | Conditional | Proposal with its condition |
| Shared files or subsystem | Conflict evidence | Resource finding, never an edge |
| Natural-language analysis | Hypothesis | Proposal only, never asserted |

_Table 1. Dependency sources and what the compiler may do with each. Only declarations become edges on their own; everything else becomes a proposal that a person approves before it is written._

The shared-footprint row restates doctrine 1: two tasks touching the same files may need mutual exclusion while they run, but that is a `.holds` or `.meters` matter, never precedence.

### Resolution rules

The compiler resolves each required capability against the tasks that provide it. Table 2 gives the outcome for each case.

| Situation | Outcome |
| --- | --- |
| The capability is already available in the accepted baseline | No edge |
| Exactly one admissible open provider | Edge from the provider, with a witness |
| Several admissible providers | Apply an explicit selection policy, or report the ambiguity; never pick by issue number |
| No provider | Finding: the requirement is unsatisfied, and the task is held |
| The provider is in another repository | Resolve through a release or an approved pinned commit (#230, #231), never by issue closure alone |
| Two contracts conflict | Refuse the plan with a finding naming both |
| A cycle arises from contracts | Report the cycle and the capabilities that formed it |

_Table 2. Resolution of a required capability. Ambiguity and absence are reported, not guessed._

### Witnesses

Every compiled edge carries a witness. For an explicit edge, the witness is today's evidence: the frontmatter that declares it. For a capability edge, it names the capability, the provider, and, across a repository boundary, the delivery (a named release or an approved commit). A new read-only command, `taskalisk explain-edge PARENT CHILD`, prints the witness. Transitive reduction may remove an edge from the drawn graph; it never removes the witness from the record.

The compiler then answers "why does this edge exist?" from data, and an operator can challenge a witness instead of a guess.

## Technical design

The design adds data to the graph and one resolution pass before reduction. It changes no existing edge.

### Data

Each node gains its declared `requires` and `provides` sets. Each edge gains a witness with the fields in Table 3.

| Field | Meaning |
| --- | --- |
| `kind` | `declared` (from `.blocked_by`) or `capability` |
| `requires` | The capability, for a `capability` edge |
| `provided_by` | The issue that provides it |
| `delivery` | `same_repository`, or a release or approved commit for a cross-repository edge |
| `source` | The frontmatter location of each declaration used |

_Table 3. Edge witness fields. Each value comes from recorded frontmatter or a recorded observation._

### Resolution

Resolution runs after trust and validation (doctrine 9) and before reduction. Untrusted issues provide nothing: an untrusted issue cannot satisfy a requirement by declaring a capability, just as it brings no edges today. Capability names are compared exactly; no prefix or fuzzy matching.

### Compatibility

Bodies without contracts compile exactly as today. A capability edge that duplicates an explicit edge is reported as redundant, like any other implied edge.

Contracts only add edges with witnesses; every edge that exists today keeps its meaning.

## Verification and rollout

The first implementation slice is witnesses for today's explicit edges plus `explain-edge`, with no new frontmatter: it delivers the explanation and the record shape before any format change. Contract resolution follows once flyingrobots/issue-dag specifies the keys.

| Case | Expected result |
| --- | --- |
| An explicit edge | `explain-edge` prints a `declared` witness naming its frontmatter line |
| A reduced (redundant) edge | Absent from the drawing; its witness still printed |
| One provider for a requirement | One `capability` edge with a full witness |
| Two providers, no policy | A finding naming both; no edge chosen |
| No provider | The requiring task held, with a finding |
| An untrusted issue declares a provided capability | Ignored; the requirement stays unsatisfied |
| A provider in another repository | No edge satisfied until the release witness holds (#230) |

_Table 4. Verification cases, each a fixture compiled offline. The same inputs must give the same edges and witnesses on every run._

Rollout: ship witnesses and `explain-edge` first; then specify contract keys in issue-dag; then add resolution behind a planning profile, comparing old and new plans on this repository's backlog before it becomes the default.

## Open decisions

These need agreement before contract resolution is built.

- Who may name capabilities, and how a namespace is owned, so two repositories cannot claim the same name.
- Whether "already available in the accepted baseline" is decided by issue closure or by settlement (#263).
- The selection policy for several providers: refuse, prefer the same repository, or require an explicit choice in the requiring task.
- Whether lockfile and build observations may ever become edges without approval, and under which profile.
