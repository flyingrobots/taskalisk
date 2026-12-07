# Front-office commands (case BS-2026-12-07-taskalisk-pr-281-r1)

Working directory `<review-worktree>`: a detached worktree of flyingrobots/taskalisk at
3c810cd10207880b169d856383696601a30b682b, no local changes.

- `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (Python 3.9.6) -> exit 0, 41 tests. Output: unittest-python3.txt
- `python3.13 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (Python 3.13.15) -> exit 0, 41 tests. Output: unittest-python3.13.txt
- `python3.13 -m unittest discover -s tests` -> exit 0, 181 tests, 1 skipped. Output: unittest-discover.txt

Diagnostic RED, working directory `<base-export>`: `git archive 1aba47f7a3615f710aee62048732a34ea2bc93dc`
extracted, with tests/test_taskalisk_execute_skill.py replaced by its 3c810cd version.

- `python3.13 -m unittest tests.test_taskalisk_execute_skill` with the base SKILL.md -> exit 1, 3 failures. Output: red-head-tests-on-base-skill.txt
- Same with skills/taskalisk-execute/SKILL.md from 4d7c7d7 -> exit 1, 1 failure (test_solo_event_wait_misses_nothing). Output: red-head-tests-on-4d7c7d7-skill.txt

Other evidence: gh-event-listen-help.txt (`gh event listen --help`, gh 2.106.0, no subscription created),
gh-pr-view-hint.txt (the stderr hint gh 2.106.0 prints on `gh pr view`), issue-387.md (issue body as read),
pr-state-read1.json (one read of PR head, checks and review state at 2026-12-07T11:13Z).
