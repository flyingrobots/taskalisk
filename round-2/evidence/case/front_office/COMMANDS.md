# Front-office commands (case BS-2026-12-07-taskalisk-pr-281-r2)

Subject: flyingrobots/taskalisk 359fc090319fed405913d465e1661a5557e878b3. The basis is DELTA_ANCESTOR from 3c810cd10207880b169d856383696601a30b682b: `git merge-base --is-ancestor 3c810cd 359fc09` exits 0.

## Test plan

Working directory `<fo-worktree>`: a detached `git worktree` at 359fc09 with no local changes.

| Command | Exit | Result | Output |
| --- | --- | --- | --- |
| `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (Python 3.9.6) | 0 | 41 tests | unittest-python3.9.txt |
| `python3.13 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (Python 3.13) | 0 | 41 tests | unittest-python3.13.txt |
| `python3.13 -m unittest discover -s tests` | 0 | 181 tests, 1 skipped | unittest-discover.txt |

## Failed setup

The same three commands were first run in a `git archive` extraction. They failed at import: `tests/test_build_skill_release.py` runs `git rev-parse HEAD`, which needs a Git checkout. This failure is retained as evidence, not reported as a product result. Output: setup-failure-archive-copy-*.txt.

## Diagnostic RED

Working directory `<red-copy>`: a `git archive` of 359fc09, with `skills/taskalisk-execute/SKILL.md` replaced by its 3c810cd version.

| Command | Exit | Result | Output |
| --- | --- | --- | --- |
| `python3.13 -m unittest tests.test_taskalisk_execute_skill` | 1 | 2 failures | red-head-tests-on-3c810cd-skill.txt |

The two failures:

- `test_no_ci_polling_handoff`: 'handoff comment on the pull request' not found.
- `test_solo_event_wait_misses_nothing`: 'each time the listener attaches, including after a reconnect' not found.

## Other evidence

| File | Contents |
| --- | --- |
| gh-event-listen-help.txt | Output of `gh event listen --help` from gh 2.106.0. No subscription was created. |
| gh-version.txt | The gh version. |
| prepare-header.txt | The command that prepared the case header. The subject has no `.bakerstreetrc`. |
| issue-387.md, issue-387.json | Issue body, read 2026-12-07T11:20Z. |
| pr-state-read1.json | PR state, read 11:20Z. |
| pr-state-read2.json | PR state, read 11:26Z. |
| pr-threads-read1.json | PR review threads and reviews, read 11:20Z. |
| retrieved-at.txt | Retrieval time of these reads. |
