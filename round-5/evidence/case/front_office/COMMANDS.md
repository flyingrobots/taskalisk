# Front-office commands (case BS-2026-12-07-taskalisk-pr-281-r5)

Subject: flyingrobots/taskalisk ac6adeaf0d149c276025c1c3a6c63c7a94afe2a2, base main 1aba47f7a3615f710aee62048732a34ea2bc93dc (also the merge base). Basis DELTA_ANCESTOR from 27306877592020ebdc86192bd63ab1ec4390c414: `git merge-base --is-ancestor 2730687 ac6adea` exits 0. Delta: one commit, ac6adea, tests/test_taskalisk_execute_skill.py only, +44/-1. `git diff 2730687 ac6adea -- skills` is empty.

All runs used `PYTHONDONTWRITEBYTECODE=1`. `<case-subject>` is a detached `git worktree` at ac6adea; `copy/` is a `git archive` extraction of ac6adea with a scratch `git init` commit (no hooks installed; no hook-skipping option used) so the tests' `git rev-parse HEAD` works.

## Identity of the installed test file

`shasum -a 256` of the head's tests/test_taskalisk_execute_skill.py and of round 4's proposed file (case4 evidence/front_office/final-validation-4/test_taskalisk_execute_skill.proposed.py): both 2348b9c0f96781ea6c6334abb3f3dd1e3b7215150a7e8c66998e199ff365ec8d; `cmp` reports identical.

## Test plan

| Working directory | Command | Exit | Result | Output |
| --- | --- | --- | --- | --- |
| `<case-subject>` | `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (Python 3.9.6) | 0 | OK | golden-python3.9.txt |
| `<case-subject>` | same with python3.13 | 0 | 46 tests OK | golden-python3.13.txt |
| `<case-subject>` | `python3.13 -m unittest discover -s tests` | 0 | 186 tests OK (1 skipped) | unittest-discover.txt |

`git status --short` in the worktree was empty afterwards.

## Regression replay of round 4's 55 mutants at the actual head

`python3.13 -I scripts/replay55.py copy replay <case4>/evidence` (run in this directory): golden exit 0; 55 of 55 mutants fail the execute-skill tests (33 clause-sweep replacements, 5 checker recheck, 1 schedule mutant, 16 Moriarty patches by `git apply`); skill restored. replay/results.json and one .out per mutant.

## Blind-pass B-F-1 reproduction

`python3.13 -I scripts/never_check.py copy fo-never`: inserting "never" before three asserted phrases; all three pass the suite (SURVIVED). The first invocation stopped on its own assertion (exact-string match failed across a line break) before writing any file; the script was changed to whitespace-tolerant matching and rerun. fo-never/results.json.

## GitHub reads

| File | Contents |
| --- | --- |
| issue-387.json, issue-387.md | #387 body; byte-identical to round 4's copy. Time in retrieved-at.txt. |
| pr-state-read1.json | PR state at case open (CI partly in progress). |
| pr-threads-read1.json | Review threads (3, all resolved), reviews, review requests (none). |
| pr-state-read2.json, pr-threads-read2.json | Re-read before issue. |
| gh-event-listen-help.txt, gh-version.txt | Copied from round 4 (gh 2.106.0, unchanged on this machine). |
| prepare-header.txt | Header preparation; no `.bakerstreetrc` at the subject root. |
| coderabbit-ac6adea.json | Review threads with first comments, and the latest review (CodeRabbit CHANGES_REQUESTED at ac6adea, one unresolved thread on SKILL.md L135-L136). Read as data. |
| branch-protection-main.txt | `gh api repos/flyingrobots/taskalisk/branches/main/protection`: HTTP 404 "Branch not protected" (third time in retrieved-at.txt). |

pr-state-read2.json and pr-threads-read2.json were written at 12:52:09Z, after the decision check's first pass.
