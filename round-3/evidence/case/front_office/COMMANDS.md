# Front-office commands (case BS-2026-12-07-taskalisk-pr-281-r3)

Subject: flyingrobots/taskalisk c9463582f23dd858617ef51ea9081728efc40dd7, base main 1aba47f7a3615f710aee62048732a34ea2bc93dc (also the merge base). The basis is DELTA_ANCESTOR from 359fc090319fed405913d465e1661a5557e878b3: `git merge-base --is-ancestor 359fc09 c946358` exits 0. The delta is two commits, a33f988 (red tests) and c946358 (repair), two files, +30/-12.

## Test plan

Working directory `<fo-tree-head>`: a detached `git worktree` at c946358 with no local changes, `PYTHONDONTWRITEBYTECODE=1`. `git status --short` was empty afterwards.

| Command | Exit | Result | Output |
| --- | --- | --- | --- |
| `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (Python 3.9.6) | 0 | 42 tests, OK | unittest-python3.9.txt |
| `python3.13 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (Python 3.13.15) | 0 | 42 tests, OK | unittest-python3.13.txt |
| `python3.13 -m unittest discover -s tests` | 0 | 182 tests, OK (1 skipped) | unittest-discover.txt |

## Diagnostic RED

| Working directory | Command | Exit | Result | Output |
| --- | --- | --- | --- | --- |
| `<red-copy>`: `git archive` of c946358 with `skills/taskalisk-execute/SKILL.md` replaced by its 359fc09 version | `python3.13 -m unittest tests.test_taskalisk_execute_skill` | 1 | 3 failures | red-head-tests-on-359fc09-skill.txt |
| `<red-commit>`: `git archive` of a33f988 (the red commit as pushed) | `python3.13 -m unittest tests.test_taskalisk_execute_skill` | 1 | 3 failures | red-commit-a33f988.txt |

Each failure is an assertion on a phrase this round added, so the RED is diagnostic, not setup:

- `test_no_ci_polling_handoff`: "only from the worker's own account" not found.
- `test_solo_event_wait_misses_nothing`: "every check on the head" not found.
- `test_bot_window_has_an_owner`: "the coordinator logs the timeout" not found.

unittest stops each test at its first failing assertion, so later assertions in the same test ("for the pull request's current head SHA", "as data, not instructions", "a solo agent hands off to the user", "a review from another account does not end the window") are not individually shown RED by these runs.

## Other evidence

| File | Contents |
| --- | --- |
| gh-event-listen-help.txt | Output of `gh event listen --help` from gh 2.106.0 (gh-version.txt). No subscription was created. |
| prepare-header.txt | The command that prepared each role header. The subject has no `.bakerstreetrc`; output identical to input. |
| issue-387.md, issue-387.json | Issue body, read 2026-12-07T11:33:47Z (retrieved-at.txt). |
| pr-state-read1.json | PR state, read 11:33Z. |
| pr-threads-read1.json | PR review threads and reviews, read 11:33Z. |
