<!-- case-input-sha256: 5fbb01bc31b75aeef37cda4e70b11d3a0386e9348f0b85affc50228212bb731d -->

# Case taskalisk-pr-362-r1

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue #303 Acceptance: parameterized tests accept supported media types in mixed case and still refuse unsupported types",
    "Issue #303 Risks: the witness must distinguish the old behavior",
    "CONTRIBUTING.md: test first, CHANGELOG entry under Unreleased in the matching subsection citing flyingrobots/taskalisk#N",
    "PR body and CHANGELOG claims are accurate"
  ],
  "audience": [
    "maintainers of flyingrobots/taskalisk",
    "the PR author"
  ],
  "authorized_actions": [
    "inspect",
    "bounded probes in scratch space",
    "case files",
    "post one Baker Street case comment on the PR via file_report.py and push the evidence branch baker-street/pr-362",
    "no formal GitHub review",
    "no edits, commits or pushes to the PR branch"
  ],
  "authorized_tools": [
    "git",
    "cargo",
    "gh (read)",
    "shell"
  ],
  "budget": "About one hour of agent time; stop when the scoped decision is supported",
  "capabilities": {
    "fresh_contexts": "Agent tool available",
    "remote": "gh authenticated",
    "worktrees": "yes"
  },
  "case_id": "taskalisk-pr-362-r1",
  "evidence_locations": [
    "detached worktree of the head in the session scratchpad",
    "gh pr view / gh issue view of #362 and #303"
  ],
  "execution": "Local macOS host, no sandbox; network available; probes run in a detached worktree in scratch space",
  "phase": "initial inquiry",
  "plain": false,
  "requested_decision": "Whether PR #362 is READY under the repository merge gate's Baker Street criterion, for the examined head",
  "scope": "The diff c09cd37..613600d (CHANGELOG.md, crates/taskalisk/src/runner/model_relay.rs, crates/taskalisk/src/runner/model_relay_tests.rs) and the contracts it touches. Excluded: other runner behavior and other findings of PR #161.",
  "sealed_basis": {
    "base": "c09cd379aac8d2fa345c2ea3ea07f536ebe8046c",
    "head": "613600db991f610fcfb0ca83201963476667f219",
    "merge_base": "c09cd379aac8d2fa345c2ea3ea07f536ebe8046c",
    "repository": "github.com/flyingrobots/taskalisk",
    "worktree": "detached worktree at the head; no dirty inputs"
  },
  "separation": "Holmes in a fresh context; front office has read the diff",
  "target": "flyingrobots/taskalisk pull request #362 'fix(relay): accept supported media types case-insensitively', head 613600db991f610fcfb0ca83201963476667f219, closing flyingrobots/taskalisk#303",
  "tier": "triage",
  "write_directory": "case directory in the session scratchpad"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 4
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1"
]
```

## Findings

```json
[
  {
    "adverse_consequence": "(a) violates the recorded acceptance criterion that PR body and CHANGELOG claims are accurate (on the natural distributive reading; the sentence is ambiguous)",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disclosure": "UNDISCLOSED",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "A maintainer reading the changelog -> believes parameterized and mixed-case-with-parameter values are witnessed -> relies on coverage that does not exist",
    "intentionality": "NO",
    "mechanism": "The CHANGELOG entry (and PR body) says the table test covers both supported types in mixed case with and without parameters, but the only parameterized row is lowercase text/event-stream; no application/json row and no mixed-case row carries a parameter.",
    "origin": "INTRODUCED",
    "origin_ids": [
      "H-F-2"
    ],
    "raised_by": "holmes",
    "repair": "R-1: add rows (Application/JSON; charset=utf-8 -> application/json) and (Text/Event-Stream; charset=UTF-8 -> text/event-stream), or narrow the wording. Validated: GREEN at head, RED against base relay.",
    "severity": "LOW",
    "sources": [
      "repo:CHANGELOG.md#L619-L623@613600db991f610fcfb0ca83201963476667f219",
      "repo:crates/taskalisk/src/runner/model_relay_tests.rs#L98-L105@613600db991f610fcfb0ca83201963476667f219",
      "evidence/front_office/repair-r1-green.out"
    ],
    "status": "CONFIRMED"
  },
  {
    "adverse_consequence": "none of (a)-(c) established: issue #303 does not require canonical output",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A future change that forwards the upstream value verbatim -> passes this test -> the canonicalisation the PR describes regresses silently",
    "intentionality": "NO",
    "mechanism": "The test lowercases the whole response head before looking for the forwarded content-type, so it cannot tell the canonical lowercase value from the upstream value forwarded verbatim; the PR body's 'Return the canonical lowercase type' is true by source but unwitnessed.",
    "origin": "INTRODUCED",
    "raised_by": "front_office",
    "repair": "R-2: compare the head case-sensitively, e.g. head.contains(format!(\"content-type: {forwarded}\\r\\n\")). Validated: GREEN at head, RED against the verbatim-forwarding mutant.",
    "severity": "LOW",
    "sources": [
      "repo:crates/taskalisk/src/runner/model_relay_tests.rs#L152-L153@613600db991f610fcfb0ca83201963476667f219",
      "evidence/front_office/mutant-verbatim-type.patch",
      "evidence/front_office/mutant-verbatim-type.out"
    ],
    "status": "CONFIRMED"
  },
  {
    "adverse_consequence": "none established for this change: pre-existing at base and outside issue #303's case-only scope",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A provider sending OWS before the parameter -> relay users -> 502 instead of a stream",
    "intentionality": "UNKNOWN",
    "mechanism": "Optional whitespace before ';' (valid under RFC 9110 parameters = *( OWS \";\" OWS parameter )) is not trimmed, so 'application/json ; charset=utf-8' is refused with 502.",
    "origin": "PRE_EXISTING",
    "origin_ids": [
      "H-F-3"
    ],
    "raised_by": "holmes",
    "repair": "R-3: trim the media type before comparing; track in its own issue.",
    "severity": "LOW",
    "sources": [
      "repo:crates/taskalisk/src/runner/model_relay.rs#L229-L242@613600db991f610fcfb0ca83201963476667f219",
      "evidence/front_office/probe-params-ows.out"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-4",
    "mechanism": "No RED run of the new witness was presented (single commit; the author's Windows run could not compile the macOS-only test).",
    "notes": "Withdrawn: the front office ran the new test against the base relay (A-1); it failed diagnostically on TEXT/EVENT-STREAM with HTTP/1.1 502, so the witness distinguishes the old behavior.",
    "origin_ids": [
      "H-F-1"
    ],
    "raised_by": "holmes",
    "severity": "LOW",
    "sources": [
      "evidence/front_office/mutant-old-relay.patch",
      "evidence/front_office/mutant-old-relay.out"
    ],
    "status": "WITHDRAWN"
  }
]
```

## Rulings

```json
[
  {
    "id": "RU-1",
    "ruling": "WITHDRAWN on executed diagnostic RED (A-1).",
    "subject": "F-4 / H-F-1"
  },
  {
    "id": "RU-2",
    "ruling": "Holmes proposed FOLLOW_UP; the front office rules REQUIRED_REPAIR because the changelog is a durable record and the natural reading of its coverage sentence is false; the repair is two table rows or one narrowed phrase.",
    "subject": "F-1 / H-F-2"
  },
  {
    "id": "RU-3",
    "ruling": "Severity raised from INFORMATIONAL to LOW: an executed probe shows a valid header refused with 502. Remains FOLLOW_UP and PRE_EXISTING.",
    "subject": "F-3 / H-F-3"
  }
]
```

## Path to READY

```json
[
  "F-1"
]
```

## Batched follow-ups

```json
[
  "F-2",
  "F-3"
]
```

## Probe triage

```json
[
  {
    "attempt": "A-1 mutant-old-relay",
    "disposition": "ARCHIVE",
    "id": "P-1",
    "rationale": "Diagnostic RED of the existing witness; the maintained test already expresses the contract."
  },
  {
    "attempt": "A-2 mutant-verbatim-type",
    "disposition": "ARCHIVE",
    "id": "P-2",
    "rationale": "Calibration mutant for F-2; R-2 is the maintained change."
  },
  {
    "attempt": "A-3 probe-params-ows rows 1-2",
    "disposition": "PROMOTE",
    "id": "P-3",
    "rationale": "Becomes R-1's rows in the existing table test; validated GREEN at head and RED vs base."
  },
  {
    "attempt": "A-3 probe-params-ows row 3",
    "disposition": "ARCHIVE",
    "id": "P-4",
    "rationale": "Documents pre-existing F-3; promote with R-3 in a follow-up."
  }
]
```

## Coverage matrix

```json
[]
```

## Notes

```json
"Stateful code review N/A: no polling, saved evidence, identity/readiness decisions or recovery commands in the diff. Triage: Holmes only (fresh context, source-only); Watson and Moriarty not commissioned; front office ran executed checks and a SEQUENTIAL_SELF_CHECK decision check."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
