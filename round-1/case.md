<!-- case-input-sha256: 2529f6bac2d5d1f2d3b1505efaae9ee8f1f71e8d3efe295a09c2999e601b2326 -->

# Case BS-2026-12-07-taskalisk-pr-281-r1

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "The 'Review and merge gate' section forbids `gh pr checks --watch`, `gh run watch` and loops that re-query check status (test_no_ci_polling_handoff).",
    "It tells agents to run the repository's required checks locally before each push (test_no_ci_polling_handoff).",
    "A coordinated agent that is only waiting on CI or the review bot posts a handoff comment (pull request, head SHA, what it waits for, next step) and exits; the coordinator listens for the completion event (test_no_ci_polling_handoff).",
    "An agent working alone may wait with a timed `gh event listen` (test_no_ci_polling_handoff).",
    "That solo wait misses nothing: it checks `gh event listen --help` works and hands off when it does not, reads the current state once the listener has attached, and keeps listening until every check suite on the head has completed (test_solo_event_wait_misses_nothing).",
    "The 10-minute bot-review window and its logged timeout are kept (test_bounded_bot_review_wait).",
    "Test plan golden: `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` passes.",
    "Repository merge gate: Baker Street READY, no unresolved review threads and no open review request, required CI checks green."
  ],
  "audience": "Repository maintainers deciding the merge; agents that follow the taskalisk-execute skill (coordinated and solo); coordinators that dispatch them",
  "authorized_actions": "Inspect; run the repository's Python unit tests in the detached review worktree; write case files under the case directory. No edits to the subject, no pushes, no GitHub writes by investigators.",
  "authorized_tools": "Read-only file inspection, git read commands, `gh event listen --help` (help text only, no subscription), python3 unittest in the review worktree.",
  "budget": "Triage: one Holmes source inspection plus the front office's own bounded test run and self-check; about one hour of wall time.",
  "capabilities": "Fresh subagent contexts available (Agent tool); separate git worktree available; bounded execution available; gh CLI authenticated for read and the authorized post.",
  "case_id": "BS-2026-12-07-taskalisk-pr-281-r1",
  "evidence_locations": {
    "gh_event_listen_help": "case/evidence/front_office/gh-event-listen-help.txt",
    "issue_387": "case/evidence/front_office/issue-387.md",
    "repository_rules": "subject/AGENTS.md",
    "subject_worktree": "subject/ (detached worktree at 3c810cd10207880b169d856383696601a30b682b; the case directory is its sibling)"
  },
  "execution": "Holmes: source inspection only (triage). Front office: runs the unit tests named in the test plan in the review worktree; no network beyond read-only gh API reads by the front office.",
  "phase": "front-office synthesis and self-check (triage)",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether PR #281 is READY to merge under the repository's merge gate (AGENTS.md 'Merge gate'), judged against the acceptance criteria of flyingrobots/taskalisk#387",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/taskalisk/pull/281",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "The diff in the range, the whole skills/taskalisk-execute/SKILL.md and its test file at head, other files that reference the changed wording, and the external `gh event listen` contract as documented by `gh event listen --help` (gh 2.106.0). Excluded: Taskalisk compiler and CLI behaviour, the coordinator's event-listener implementation (out of scope per #387), how Taskalisk itself observes CI (#233, #203).",
  "sealed_basis": {
    "base": "1aba47f7a3615f710aee62048732a34ea2bc93dc",
    "dirty_inputs": "NONE: a detached worktree at the head commit, no local modifications",
    "head": "3c810cd10207880b169d856383696601a30b682b",
    "merge_base": "1aba47f7a3615f710aee62048732a34ea2bc93dc",
    "range": "origin/main...origin/docs/execute-no-ci-polling",
    "repository": "flyingrobots/taskalisk"
  },
  "separation": "Holmes runs in a fresh context with no bot review threads, no author replies and no front-office conclusions. The commissioning session co-authored commits d7d0161, 91cc354 and 3c810cd on this branch; the front office (this agent) did not author the target and was not given that session's conclusions.",
  "target": "Pull request flyingrobots/taskalisk#281 'docs(execute): forbid CI polling; coordinated agents hand off and exit': changes to skills/taskalisk-execute/SKILL.md (description and the 'Review and merge gate' section) and tests/test_taskalisk_execute_skill.py, range origin/main...origin/docs/execute-no-ci-polling",
  "tier": "triage",
  "write_directory": "case/evidence/holmes (relative to the case directory)"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 2
- LOW: 6
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-2"
]
```

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "decision_relevance": "Acceptance criterion 3 is met in letter, but the text it adds contradicts the rule the skill says governs every issue write (adverse-consequence rule (a) and (b)).",
    "disclosure": "UNDISCLOSED to maintainers and agents",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "Coordinated worker waiting on CI or the bot -> either posts an unapproved issue comment (breaking a binding repository rule) or cannot post the handoff and exits with nothing for the coordinator to resume from.",
    "intentionality": "UNKNOWN",
    "mechanism": "The coordinated-agent handoff is to be posted as a comment on the issue, but the skill's governing *Propose, then apply* rule requires the user's word-for-word approval for any issue comment, and the handoff text (with a head SHA) cannot be approved in advance.",
    "origin": "INTRODUCED",
    "origin_id": "H-F-1",
    "raised_by": "holmes",
    "repair": "R-1",
    "severity": "MODERATE",
    "sources": [
      "repo:skills/taskalisk-execute/SKILL.md#L125-L129@3c810cd10207880b169d856383696601a30b682b",
      "repo:skills/taskalisk-execute/SKILL.md#L16-L18@3c810cd10207880b169d856383696601a30b682b",
      "repo:skills/taskalisk/SKILL.md#L702-L711@3c810cd10207880b169d856383696601a30b682b",
      "repo:AGENTS.md#L36-L38@3c810cd10207880b169d856383696601a30b682b",
      "repo:skills/taskalisk-execute/SKILL.md#L69-L71@3c810cd10207880b169d856383696601a30b682b"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "decision_relevance": "Bears on #387's Outcome and acceptance criterion 4 ('timed'); a named audience takes a wrong action (rule (b)). The trigger (a never-completing suite) is conditional; the omission is confirmed.",
    "disclosure": "UNDISCLOSED",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "impact": "A check suite that never completes (stuck or queued runner) -> a solo agent following the text literally keeps relaunching timed listeners -> an idle agent kept alive indefinitely, the harm #387's Background names; or it improvises an undefined action at the timeout.",
    "intentionality": "NO",
    "mechanism": "The solo CI wait says to keep listening until every check suite on the head has completed, but never says what to do when the listener's timeout expires; the former bound 'never poll forever' was removed and `gh event listen` exits after one event by default, so the wait proceeds by relaunching listeners with no overall limit.",
    "origin": "INTRODUCED",
    "origin_id": "H-F-2",
    "raised_by": "holmes",
    "repair": "R-2",
    "severity": "MODERATE",
    "sources": [
      "repo:skills/taskalisk-execute/SKILL.md#L131-L139@3c810cd10207880b169d856383696601a30b682b",
      "case/evidence/front_office/gh-event-listen-help.txt",
      "case/evidence/front_office/gh-pr-view-hint.txt",
      "case/evidence/front_office/issue-387.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "decision_relevance": "Qualifies acceptance criterion 5's 'misses nothing' but is bounded and does not prevent READY.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "Last check suite completes during a reconnect or between relaunches -> no further event -> solo agent waits out the timeout despite the 'misses nothing' intent. Bounded by the timeout once R-2 lands.",
    "intentionality": "NO",
    "mechanism": "The state read is required once, when the listener first attaches; the gh help says to read after each attach because events during a disconnect are lost, and each relaunch after the default single event opens the same gap.",
    "origin": "INTRODUCED",
    "origin_id": "H-F-3",
    "raised_by": "holmes",
    "repair": "R-3",
    "severity": "LOW",
    "sources": [
      "repo:skills/taskalisk-execute/SKILL.md#L134-L139@3c810cd10207880b169d856383696601a30b682b",
      "case/evidence/front_office/gh-event-listen-help.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Minor, bounded by the timeout; does not prevent READY.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A solo agent on GHES -> `--help` succeeds but no events arrive -> waits to the timeout before handing off.",
    "intentionality": "UNKNOWN",
    "mechanism": "The skill does not mention that events are available only for pull requests on github.com (not GHES or GHE.com) or that accounts have a limited number of subscriptions; only `--help` failure and 'no access' trigger the handoff.",
    "origin": "INTRODUCED",
    "origin_id": "H-F-4",
    "raised_by": "holmes",
    "repair": "R-3",
    "severity": "LOW",
    "sources": [
      "repo:skills/taskalisk-execute/SKILL.md#L131-L134@3c810cd10207880b169d856383696601a30b682b",
      "case/evidence/front_office/gh-event-listen-help.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Withdrawn: gh 2.106.0's own hint states 'Event subscriptions are in preview and may not be enabled for your account.' The skill's wording ('a GitHub CLI preview command') is a fair paraphrase.",
    "disclosure": "N/A",
    "disposition": "ACCEPTED",
    "id": "F-5",
    "impact": "None active.",
    "intentionality": "N/A",
    "mechanism": "Hypothesis that calling `gh event listen` a 'preview command' is unsupported.",
    "origin": "N/A",
    "origin_id": "H-F-5",
    "raised_by": "holmes",
    "severity": "LOW",
    "sources": [
      "case/evidence/front_office/gh-pr-view-hint.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Wording tension only; does not prevent READY.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "A strictly literal agent skips the per-event read and waits out the timeout, or a reviewer cites the ban against the sanctioned solo path. Most readers will read 'instead' as the exception.",
    "intentionality": "NO",
    "mechanism": "'no loops that re-query check status' reads on its face as forbidding the solo path's event-driven 'after each event read the checks once, and keep listening'.",
    "origin": "INTRODUCED",
    "origin_id": "H-F-6",
    "raised_by": "holmes",
    "repair": "R-3",
    "severity": "LOW",
    "sources": [
      "repo:skills/taskalisk-execute/SKILL.md#L120-L121@3c810cd10207880b169d856383696601a30b682b",
      "repo:skills/taskalisk-execute/SKILL.md#L137-L139@3c810cd10207880b169d856383696601a30b682b"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Partly disclosed in #387's test plan ('Known failure modes'); does not prevent READY.",
    "disclosure": "partly DISCLOSED to maintainers",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "impact": "A later edit can drop those clauses unnoticed.",
    "intentionality": "UNKNOWN",
    "mechanism": "The tests named in #387's acceptance criteria do not assert 'loops that re-query', 'head SHA', 'exit' or 'timeout', so those clauses can be removed without a failure.",
    "origin": "INTRODUCED",
    "origin_id": "H-F-7",
    "raised_by": "holmes",
    "repair": "R-4",
    "severity": "LOW",
    "sources": [
      "repo:tests/test_taskalisk_execute_skill.py#L78-L92@3c810cd10207880b169d856383696601a30b682b"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Cosmetic accuracy of the description; does not prevent READY.",
    "disclosure": "N/A",
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "impact": "A maintainer reading the PR body gets a slightly outdated account of the solo wait and the test count.",
    "intentionality": "NO",
    "mechanism": "The PR body is stale against the head: it reports 40 tests (41 run at head), names only test_no_ci_polling_handoff, and says a solo agent waits with 'one timed `gh event listen`', while the skill now keeps listening across check suites.",
    "origin": "INTRODUCED",
    "origin_id": "FO-F-1",
    "raised_by": "front_office",
    "repair": "R-5",
    "severity": "LOW",
    "sources": [
      "PR #281 body (body_sha256 recorded in the formal review basis)",
      "case/evidence/front_office/unittest-python3.13.txt"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "RU-1",
    "ruling": "Adopted. Verified the cited text of skills/taskalisk/SKILL.md 'Propose, then apply' (a comment is an issue write; approval must come from the user, not a dispatching agent, word for word) and AGENTS.md L36-38. Acceptance criterion 3 does not name where the comment goes, so a PR comment satisfies it.",
    "subject": "F-1"
  },
  {
    "id": "RU-2",
    "ruling": "Adopted at MODERATE. The omission is in the text; the trigger (a suite that never completes) is conditional but real for stuck or queued runners. CONTRIBUTING.md L55 (fork approval) does not apply to an agent's own branch and is not relied on. Severity is judged on impact if triggered: an indefinitely idle agent, the harm #387 exists to remove.",
    "subject": "F-2"
  },
  {
    "id": "RU-3",
    "ruling": "Withdrawn. gh 2.106.0 prints 'Event subscriptions are in preview and may not be enabled for your account.' (evidence gh-pr-view-hint.txt). Holmes did not have this text; the hypothesis was reasonable on his evidence.",
    "subject": "F-5"
  },
  {
    "id": "RU-4",
    "ruling": "Adopted at LOW as FOLLOW_UP; each is bounded by the listener timeout (once R-2 lands) or is a test/wording gap with no wrong action established.",
    "subject": "F-3, F-4, F-6, F-7"
  },
  {
    "id": "RU-5",
    "ruling": "Read once at 2026-12-07T11:13Z: nine CI checks COMPLETED SUCCESS, the CodeRabbit status IN_PROGRESS; 0 unresolved review threads (both bot threads resolved with author replies citing 91cc354/3c810cd); no open review requests; GitHub reviewDecision CHANGES_REQUESTED from CodeRabbit's standing review on 4d7c7d7. The repository gate does not name reviewDecision; recorded for the maintainer.",
    "subject": "Merge-gate facts at the head"
  },
  {
    "id": "RU-6",
    "ruling": "EXECUTED: `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` passes 41 tests on Python 3.9.6 and 3.13.15 at the head; `unittest discover -s tests` passes 181 (1 skipped). Diagnostic RED: head tests against the base skill fail 3 (test_bounded_bot_review_wait, test_no_ci_polling_handoff, test_solo_event_wait_misses_nothing); against the 4d7c7d7 skill fail 1 (test_solo_event_wait_misses_nothing).",
    "subject": "Test plan"
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-2"
]
```

## Batched follow-ups

```json
[
  "F-3",
  "F-4",
  "F-6",
  "F-7",
  "F-8"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "origin": "front-office RED/GREEN runs",
    "rationale": "The maintained tests already exist in the PR; the runs are evidence only."
  }
]
```

## Coverage matrix

```json
[]
```

## Notes

```json
{
  "blind_pass": "Holmes was a fresh context given the pinned head, the issue and repository rules, and no bot findings, author replies or front-office conclusions; no finding-aware investigator reviewed code revisions, so no separate blind pass is owed.",
  "checker": "SEQUENTIAL_SELF_CHECK by the front office (no fresh checker in triage).",
  "coverage_limits": [
    "No live run of `gh event listen`; its contract is judged from the gh 2.106.0 help text and hint.",
    "Coordinator listener implementation out of scope (#387).",
    "Rust, compiler and CLI behaviour not examined (unchanged by this PR; CI reports Rust jobs green).",
    "CodeRabbit status was IN_PROGRESS at the single read."
  ],
  "disclosure": "The session that commissioned this case co-authored d7d0161, 91cc354 and 3c810cd on this branch; its conclusions were not given to the Agency.",
  "repairs": [
    {
      "acceptance": "test_no_ci_polling_handoff fails on the head wording and passes after; no remaining instruction makes a worker write to an issue without approval.",
      "disposition": "REQUIRED_REPAIR",
      "edit": "SKILL.md L126: 'Post a handoff comment on the issue with ...' -> 'Post a handoff comment on the pull request with ...' (Worker lifecycle step 6 already has workers comment on the pull request after each push, outside Propose, then apply). Add 'handoff comment on the pull request' to test_no_ci_polling_handoff. Alternative: put the handoff in the worker's report to the coordinator only.",
      "findings": [
        "F-1"
      ],
      "id": "R-1",
      "scope": "THIS_CHANGE",
      "type": "DOC+TEST",
      "validation": "PROPOSED"
    },
    {
      "acceptance": "The test fails on the head wording and passes after; the solo path has a stated end when CI never completes.",
      "disposition": "REQUIRED_REPAIR",
      "edit": "After '... until every check suite on the head has completed.' add: 'Bound the whole wait, not each listener: if the timeout passes before every check suite has completed, stop waiting and hand off as a coordinated agent would.' Assert the new sentence (or 'Bound the whole wait') in test_solo_event_wait_misses_nothing.",
      "findings": [
        "F-2"
      ],
      "id": "R-2",
      "scope": "THIS_CHANGE",
      "type": "DOC+TEST",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Say 'read the current state each time the listener attaches or is relaunched' (or name `--follow`/`--count`); note events are github.com only; qualify the ban as 'no loops that re-query check status on a timer; one read after each event is not polling'.",
      "findings": [
        "F-3",
        "F-4",
        "F-6"
      ],
      "id": "R-3",
      "scope": "FOLLOW_UP",
      "type": "DOC",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Assert 'loops that re-query check status', 'head SHA', 'exit' and 'timeout' in test_no_ci_polling_handoff.",
      "findings": [
        "F-7"
      ],
      "id": "R-4",
      "scope": "FOLLOW_UP",
      "type": "TEST",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Update the PR body: 41 tests, name test_solo_event_wait_misses_nothing, describe the solo wait as listening until every check suite completes, bounded by the timeout.",
      "findings": [
        "F-8"
      ],
      "id": "R-5",
      "scope": "FOLLOW_UP",
      "type": "PR_BODY",
      "validation": "PROPOSED"
    }
  ],
  "stateful_review": "Not applied: the subject is prose and a structural test, not code with polling.",
  "tier": "triage: Holmes (fresh context) only; Watson, Moriarty, Watson recall and probe triage by investigators not performed. Front office ran the test plan and diagnostic RED."
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
