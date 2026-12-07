<!-- case-input-sha256: 2529f6bac2d5d1f2d3b1505efaae9ee8f1f71e8d3efe295a09c2999e601b2326 -->

# Provisional findings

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
