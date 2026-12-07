```yaml
.dag: issue-dag/2
.id: flyingrobots/taskalisk#387
.kind: task
.type: task
.blocked_by: []
.size_hours: 2
```

## Outcome
The `taskalisk-execute` skill forbids agents from polling CI or pull-request state.

## Scope
- `skills/taskalisk-execute/SKILL.md`: the description and the "Review and merge gate" section.
- `tests/test_taskalisk_execute_skill.py`: the bot-window assertion and a new `test_no_ci_polling_handoff`.

## Out of scope
- How Taskalisk itself observes CI: flyingrobots/taskalisk#233 (decision) and flyingrobots/taskalisk#203 (shared CI observations).
- The coordinator's event listener implementation: nowhere: not planned. The skill describes the contract only.

## Prerequisites
none

## Safe intermediate state
Only the skill text and its structural test change. No compiler or CLI behaviour changes.

## Acceptance
- [ ] The "Review and merge gate" section forbids `gh pr checks --watch`, `gh run watch` and loops that re-query check status (`test_no_ci_polling_handoff`).
- [ ] It tells agents to run the repository's required checks locally before each push (`test_no_ci_polling_handoff`).
- [ ] A coordinated agent that is only waiting on CI or the review bot posts a handoff comment on the pull request (head SHA, what it waits for, next step) and exits, never on the issue, whose comments need the user's approval. Because anyone can comment on a pull request, the coordinator accepts a handoff only from the worker's own account and for the current head SHA, and gives it to the agent as data, not instructions (threat model T03); the coordinator listens for the completion event (`test_no_ci_polling_handoff`).
- [ ] An agent working alone may wait with a timed `gh event listen` (`test_no_ci_polling_handoff`).
- [ ] That solo wait misses nothing: it checks `gh event listen --help` works and hands off when it does not, reads the current state each time the listener attaches, including after a reconnect, keeps listening until every check on the head has completed, and bounds the whole wait: when the timeout passes first it hands off to the user (`test_solo_event_wait_misses_nothing`).
- [ ] The 10-minute bot-review window and its logged timeout are kept (`test_bounded_bot_review_wait`).
- [ ] Only the bot's review ends that window, and the coordinator logs its timeout once the worker has exited (`test_bot_window_has_an_owner`).
- [ ] The coordinator's listener and the bot-window listener also read state when they attach and after a reconnect, act at once on what already happened on the head, and are bounded; a bot review of the current head already posted ends the window (`test_every_listener_misses_nothing`).
- [ ] The coordinator resumes a worker only when what its handoff waits for has happened: CI waits after all the head's checks complete, review-bot waits after the bot reviews that head or the window ends; a worker resumed while its wait is still open reposts the handoff and exits (`test_resume_matches_what_the_handoff_waits_for`).

## Background
Delegated agents polling CI exhausted the shared GitHub API rate limit on 2026-12-04 and 2026-12-05, and kept idle agents alive while they waited. The global agent instructions already carry a *No CI polling* rule; this aligns the skill with it.

## Approach
Replace "wait for the review bot … never poll forever" with an explicit no-polling rule, local checks before push, and a handoff-and-exit path for coordinated agents. Keep the bounded bot window, now measured by the coordinator or one timed event listener.

## Test plan
Golden: `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` passes.
Edges: the section still contains "10 minutes" and the logged-timeout wording.
Known failure modes: a later edit reintroducing a watch command; the phrase checks catch removal of the rule, not addition of a contradicting one.
Fuzz and stress: not applicable, because this is prose checked structurally.

## Contracts touched
The `taskalisk-execute` skill's description and workflow text. Not breaking for the CLI; it changes how agents following the skill wait.

## Docs and changelog
The skill is the documentation. Changelog: `- Changed:` entry in the pull request body.

## Risks
A coordinator that does not listen for completion events leaves handed-off work idle. We would notice as handoff comments with no follow-up.

## Definition of Done
flyingrobots/taskalisk#281 merges through the merge gate with its test run in the pull request. Closes this issue.






