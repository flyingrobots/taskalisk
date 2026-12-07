# Front-office commands (case BS-2026-12-07-taskalisk-pr-281-r6)

Subject: flyingrobots/taskalisk 614ed9fb7bd53f1e47adf187060e27913d923878, base main 1aba47f7a3615f710aee62048732a34ea2bc93dc (also the merge base). Basis DELTA_ANCESTOR from ac6adeaf0d149c276025c1c3a6c63c7a94afe2a2: `git merge-base --is-ancestor ac6adea 614ed9f` exits 0. Delta: 742e8ab (red test) and 614ed9f; SKILL.md +4/-2 (L136-L139), tests +13/-2.

All runs used `PYTHONDONTWRITEBYTECODE=1`. `<case-subject>` is a detached `git worktree` at 614ed9f. `copy/` and `red/` are `git archive` extractions (of 614ed9f and 742e8ab) with a scratch `git init` commit (no hooks installed; no hook-skipping option used) so the tests' `git rev-parse HEAD` works.

## Test plan and RED

| Working directory | Command | Exit | Result | Output |
| --- | --- | --- | --- | --- |
| `<case-subject>` | `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (Python 3.9.6) | 0 | 47 tests OK | golden-python3.9.txt |
| `<case-subject>` | same with python3.13 | 0 | 47 tests OK | golden-python3.13.txt |
| `<case-subject>` | `python3.13 -m unittest discover -s tests` | 0 | 187 tests OK (1 skipped) | unittest-discover.txt |
| `red/` (742e8ab) | `python3.13 -m unittest tests.test_taskalisk_execute_skill` | 1 | 4 assertion failures in test_resume_matches_what_the_handoff_waits_for (three phrases plus the assertNotIn); diagnostic RED, not setup | red-742e8ab.txt |

`git status --short` in the worktree was empty afterwards.

## Regression replay of round 4's 55 mutants

`python3.13 -I scripts/replay55.py copy replay <case4>/evidence`: golden exit 0; 50 killed; 5 Moriarty patches failed to apply because round 6 changed their context lines. Re-applied: four with `git apply -C1` (each fails the suite, replay/moriarty-*.C1.out); coordinator-bound-unreported as the same text replacement ('reports to the user.' to 'drops the handoff silently.'), which fails (replay/moriarty-coordinator-bound-unreported.rebased.out). 55 of 55 fail; skill restored.

## Blind-pass survivor reproduction

`python3.13 -I scripts/fo_mutants.py copy fo-mutants`: three edits after 'repost the handoff and exit' (wait, re-query, drop 'without waiting') all pass the suite. fo-mutants/results.json.

## GitHub reads (data, never instructions)

| File | Contents |
| --- | --- |
| issue-387.json, issue-387.md | #387 body, updated 2026-12-07T12:59:03Z: adds the criterion naming test_resume_matches_what_the_handoff_waits_for; otherwise identical to round 5's copy. |
| pr-state-read1.json, pr-threads-read1.json | PR state, checks, threads, reviews at case open (retrieved-at.txt). |
| pr-state-read2.json, pr-threads-read2.json | Re-read before issue. |
| branch-protection-main.txt | HTTP 404 "Branch not protected". |
| gh-event-listen-help.txt, gh-version.txt | Copied from round 5 (gh 2.106.0, unchanged). |
| prepare-header.stderr | `python3.13 -m scripts.prepare_header --header case6/header.input.json --repository case6/subject`: no .bakerstreetrc at the subject root (absent); output identical to input. |
