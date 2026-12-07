# Blind pass commands

Paths are relative to the case directory (`case2/`). `$C` is the case directory and `$B` is `$C/evidence/blind_pass`. Times are about 2026-12-07T11:10Z to 11:25Z (UTC).

| # | Working directory | Command | Exit | Output |
| --- | --- | --- | --- | --- |
| 1 | any | `git -C subject log --oneline 1aba47f..359fc09`; `git -C subject rev-parse HEAD`; `git -C subject status --short`; `git -C subject diff 1aba47f 359fc09` | 0 | inline (8 commits; HEAD 359fc090319fed405913d465e1661a5557e878b3; clean) |
| 2 | any | `git -C subject hash-object` / `rev-parse 359fc09:<path>` for the files in the manifest | 0 | inline (recorded in BLIND_PASS.md manifest) |
| 3 | `$B/scratch-copy` (from `git -C subject archive 359fc09 \| tar -x`) | `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` | 1 | `runs/baseline.out`. FAILED SETUP: `tests/test_build_skill_release.py` runs `git rev-parse HEAD` at import and the archive is not a Git repository. Not a product result. |
| 4 | `$B/scratch-git` (same archive, then `git init`, `git add -A`, `git commit -m "fair copy of 359fc09"` with throwaway identity and no signing) | `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` | 0 | `runs/baseline-git.out`: `Ran 41 tests ... OK` |
| 5 | any | `python3 -I $B/mutants/run_mutants.py $B/scratch-git $B/mutants` | 0 | `mutants/results.json` and one `mutants/<name>.out` per mutant. The script patches `skills/taskalisk-execute/SKILL.md` in the fair copy, runs `python3 -m unittest tests.test_taskalisk_execute_skill`, restores the original bytes and asserts that they are restored. |
| 6 | `$B/mutants` | `grep AssertionError <mutant>.out` for the four killed mutants | 0 | inline; each failure names the removed phrase (checked against the expected RED) |
| 7 | any | `gh --version`; `gh event listen --help >/dev/null; echo $?` | 0 / 0 | gh 2.106.0 (2026-11-25); help exits 0. This is help text only: no subscription and no network write. |
| 8 | any | `shasum -a 256` of the evidence files | 0 | inline (recorded in the manifest) |

Python 3.9.6 (Xcode CommandLineTools). No network access was used except whatever `gh --help` does locally (it opens no subscription). The subject worktree was not modified. The scratch copies remain in place because nothing was deleted.
