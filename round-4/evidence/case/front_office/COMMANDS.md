# Front-office commands (case BS-2026-12-07-taskalisk-pr-281-r4)

Subject: flyingrobots/taskalisk 27306877592020ebdc86192bd63ab1ec4390c414, base main 1aba47f7a3615f710aee62048732a34ea2bc93dc (also the merge base). Basis DELTA_ANCESTOR from c9463582f23dd858617ef51ea9081728efc40dd7: `git merge-base --is-ancestor c946358 2730687` exits 0. Delta: 92df204 (red tests) and 2730687 (skill text), two files, +31/-7.

All runs used `PYTHONDONTWRITEBYTECODE=1`. `<case-subject>` is a detached `git worktree` at 2730687; `<fo-head>`, `<fo-red-commit>`, `<fo-red-copy>` and `<fo-r11>` are `git archive` extractions.

## Test plan

| Working directory | Command | Exit | Result | Output |
| --- | --- | --- | --- | --- |
| `<case-subject>` | `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (Python 3.9.6) | 0 | 43 tests OK | unittest-python3.9.txt |
| `<case-subject>` | `python3.13 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (3.13) | 0 | 43 tests OK | unittest-python3.13.txt |
| `<case-subject>` | `python3.13 -m unittest discover -s tests` | 0 | 183 tests OK (1 skipped) | unittest-discover.txt |

`git status --short` in the worktree was empty afterwards.

## Diagnostic RED for R-8 (F-14)

| Working directory | Command | Exit | Result | Output |
| --- | --- | --- | --- | --- |
| `<fo-red-commit>`: archive of 92df204 (the red commit as pushed; its test file is byte-identical to the head's) | `python3.13 -m unittest -v tests.test_taskalisk_execute_skill` | 1 | 6 failures, all subtests of test_every_listener_misses_nothing, one per new phrase | red-commit-92df204.txt |
| `<fo-red-copy>`: archive of 2730687 with the skill replaced by its c946358 version | same | 1 | the same 6 failures | red-head-tests-on-c946358-skill.txt |

Each failure is an assertion on a phrase the repair adds, so the RED is diagnostic, not setup. All other tests pass in both runs, so the R-10 assertions pass on the c946358 text (no historical RED is possible for R-10: the phrases existed).

## Mutation calibration for R-10 (F-15)

`python3.13 -I scripts/r10_calibrate.py <fo-head> r10-calibration` applies each of round 3's five named mutants, adapted to the head text, as exact single-occurrence replacements, runs the execute-skill tests, and restores the file (`restored: true`). Baseline exit 0; handoff-drops-head-sha and handoff-drops-wait-and-next-step fail test_no_ci_polling_handoff; attach-ignores-state and stop-after-first-event fail test_solo_event_wait_misses_nothing; any-review-ends-window fails test_bot_window_has_an_owner; each on the phrase R-10 added (r10-calibration/*.out, results.json).

## F-25 reproduction and R-11 validation

- fo-coordinator-skips-reconnect-read.out: in `<fo-head>`, "when it attaches and again after a reconnect, acts at once" replaced by "when it attaches, acts at once" in the skill; `python3.13 -m unittest tests.test_taskalisk_execute_skill`: exit 0, OK (survivor). File restored.
- `python3.13 -I scripts/r11_validate.py <fo-r11> r11-validation` (`<fo-r11>` holds a scratch `git init` commit so `git rev-parse HEAD` works): control (head test, mutant skill) exit 0; with R-11's phrase the golden plan passes (43 tests) and the mutant fails 1 test on the new phrase. Files restored.

## Other evidence

| File | Contents |
| --- | --- |
| gh-event-listen-help.txt, gh-version.txt | `gh event listen --help` from gh 2.106.0; byte-identical to round 3's copy. No subscription created. |
| prepare-header.txt | The header preparation command; no `.bakerstreetrc` at the subject root. |
| issue-387.md, issue-387.json | Issue body read 2026-12-07T12:00:27Z; since round 3 it gained criterion 8 (test_every_listener_misses_nothing). |
| pr-state-read1.json, pr-state-read2.json | PR state at 12:00:27Z and 12:12:29Z. |
| pr-threads-read1.json | Review threads, reviews and review requests (GraphQL) at 12:00Z. |
| testimony-frozen.sha256 | Digests of HOLMES.md, MORIARTY.md and WATSON_FIRST.md when returned. |
