# Decision check: BS-2026-12-07-taskalisk-pr-281-r6

- Case: BS-2026-12-07-taskalisk-pr-281-r6, series `github:flyingrobots/taskalisk/pull/281`, round 6.
- Head checked: `614ed9fb7bd53f1e47adf187060e27913d923878`. Base and merge base: `1aba47f7a3615f710aee62048732a34ea2bc93dc`.
- Draft checked: `case.json` sha256 `265c2010...aabdf1b`; its canonical digest is `2f688d8c...7eb53b`, which matches the current edition in `papers/manifest.json`. `papers/CASE_FILE.md` sha256 `9e5eddcb...0fa01e6`.
- Written 2026-12-07T13:31Z (host clock, UTC).

## Reviewer basis

- **Basis:** FRESH_AGENT. This is a new context. It did not author the target, the case record or any testimony, and it saw no round-6 testimony before this check.
- **Prior exposure:** none to earlier rounds, apart from what this check read in them: `../case4/case.json` and `../case5/case.json`, for E-13 and the round-5 decision statement.
- **Read:** the checker packet in full; `papers/CASE_FILE.md` (header and F-1 to F-11 in rendered form); `case.json` (F-13, F-25 to F-38, P-15 to P-19, E-13, E-19, E-20, RU-9, RU-19 to RU-23, R-13 to R-18, notes, coverage matrix, decision, path to READY, follow-ups); `round6-extra.json`; `mkcase6.py` L160-L200; `evidence/front_office/issue-387.md`, `retrieved-at.txt`, `COMMANDS.md`, `red-742e8ab.txt`, `fo-mutants/results.json`, `scripts/fo_mutants.py`, `replay/results.json` and `results-supplement.json`, and the five re-applied replay outputs; `evidence/watson/WATSON_FIRST.md`, `WATSON_REPAIRS.md` and `recall/out-min/results.json`; `evidence/blind_pass/BLIND_PASS.md`, `mutants.py` and `mutants.json`; in the subject, the round-6 diff, `SKILL.md` L110-L170, test file L1-L40, and the base's `SKILL.md`, which I searched with grep.
- **Not read, as instructed:** the pull request's comments, threads, reviews and CI state, including `pr-threads-read*.json` and `pr-state-read*.json`.

## Execution (EXECUTED in this case)

The runs used a scratch copy under `evidence/checker/`. I extracted the head into `copy/` and 742e8ab into `red/` with `git archive`, then made one scratch `git init` commit in each, with no hooks and no hook-skipping option. Scratch commits: `copy` `81e52a07...`, `red` `38854e05...`.

- **Settings:** `PYTHONDONTWRITEBYTECODE=1`, Python 3.9.6 and 3.13.15, no network.
- **Isolation:** the scratch directory is not a sandbox. The tests were inspected first: they read files and run `git rev-parse HEAD`.
- **Cleanup:** the subject worktree is untouched (`git status --short` empty, HEAD 614ed9f). `git status --short` in `copy/` was empty after every mutant run.

| Run | Command (cwd) | Exit | Result | Artifact |
| --- | --- | --- | --- | --- |
| Golden 3.9.6 | `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (copy) | 0 | 47 tests OK | `golden-py39.txt` (sha256 6b010d27...) |
| Golden 3.13.15 | same, with python3.13 | 0 | 47 tests OK | `golden-py313.txt` (sha256 d062afc2...) |
| RED | `python3.13 -m unittest tests.test_taskalisk_execute_skill` (red, 742e8ab; its SKILL.md is byte-identical to ac6adea's) | 1 | 4 assertion failures, all in `test_resume_matches_what_the_handoff_waits_for` (three phrases and the assertNotIn); no errors | `red-742e8ab.txt` (sha256 9f4b9a9f...) |
| Mutants | `python3.13 -I kmutants.py copy kmut` | 0 | 17 mutants, all as expected (table below); every kill is an AssertionError, not a setup error | `kmutants.py` (a1fc210f...), `kmut/results.json` (b2e27726...), `kmut/*.out` |
| R-15 check | `python3.13 -I kpromote.py copy kpromote` | 0 | With the third phrase extended to "...exit without waiting.", golden passes and the three survivors fail | `kpromote.py` (bce85e55...), `kpromote/results.json` (978f4e23...) |

_Table 1. Runs made in this check, with their exits, results and artifacts._

| Mutant (exact text replacement in SKILL.md) | Expected | Outcome | Failing test |
| --- | --- | --- | --- |
| k6-drop-repost-sentence (delete "If you are resumed ... exit without waiting.") | KILL | FAILED | test_resume_matches_what_the_handoff_waits_for |
| k6-repost-replaced-by-wait ("repost the handoff and exit without waiting." to "keep waiting until it closes.") | KILL | FAILED | test_resume_... |
| k6-exit-replaced-by-wait ("... and exit without waiting." to "... and wait for it to close.") | KILL | FAILED | test_resume_... |
| k6-without-to-after-waiting ("exit without waiting." to "exit after waiting for it to close.") | SURVIVE (F-32) | PASSED | none |
| k6-drop-without-waiting ("exit without waiting." to "exit.") | SURVIVE (F-32) | PASSED | none |
| k6-drop-only ("resumes you only after all" to "resumes you after all") | KILL | FAILED | test_every_listener_misses_nothing, test_resume_... |
| k6-ci-branch-any-check ("all the head's checks have completed" to "any of the head's checks has completed") | KILL | FAILED | test_every_listener_..., test_resume_... |
| k6-bot-branch-drop-window (drop "or the bot window has ended" in the bot branch) | KILL | FAILED | test_resume_... |
| k6-still-open-to-closed ("while your wait is still open" to "after your wait has closed") | KILL | FAILED | test_resume_... |
| k6-coord-drop-reconnect (F-25: drop "and again after a reconnect" from the coordinator's read) | KILL | FAILED | test_every_listener_misses_nothing |
| k6-trust-and-to-or (F-26: "own account and for" to "own account or for") | KILL | FAILED | test_criterion_clauses_keep_their_subjects_and_conditions |
| k6-worker-listens (F-26: "The coordinator listens" to "The worker listens") | KILL | FAILED | test_criterion_clauses_... |
| k6-solo-timeout-to-coordinator (F-26: "hand off to the user." to "hand off to the coordinator.") | KILL | FAILED | test_criterion_clauses_... |
| k6-window-at-least (F-26: "10 minutes by default" to "at least 10 minutes") | KILL | FAILED | test_criterion_clauses_... |
| k6-handoff-optional (F-26: "Post a handoff comment" to "You may post a handoff comment") | KILL | FAILED | test_handoff_and_fallback_keep_their_polarity |
| k6-acts-later (F-31: "acts at once if" to "acts later if") | KILL | FAILED | test_rules_keep_their_polarity |
| k6-negated-acts-at-once (F-31 control: "never acts at once if") | SURVIVE (disclosed) | PASSED | none |

_Table 2. The checker's own mutants. The k6 names are new in this series._

## Checked IDs and results

### Decision obligations and severity precedence

| ID | Result | Evidence |
| --- | --- | --- |
| Open CRITICAL/HIGH | HOLDS | `case.json` has 38 findings: MODERATE 5 (F-1, F-2, F-9, F-14, F-33), LOW 29, INFORMATIONAL 4, and none CRITICAL, HIGH or UNKNOWN. The reckoning in CASE_FILE matches. No finding is REQUIRED_REPAIR or INVESTIGATE. Path to READY is `[]`. The batched follow-ups list equals the 18 active FOLLOW_UP findings. |
| Round budget (RU-19) | HOLDS | `../case5/case.json` decision is READY and has no CRITICAL or HIGH finding. Continuing past budget is permitted, and the case records why. |
| Delta basis (RU-20) | HOLDS | The diff ac6adea..614ed9f is exactly SKILL.md L133-L139 and the test hunk (verified with `git diff`). |

_Table 3. Decision obligations and severity precedence._

### Criterion 9 and F-32: applying the adverse-consequence rule strictly

**HOLDS (FOLLOW_UP).** Criterion 9's rule has three parts, and each is asserted and guarded against removal and replacement.

- **The resume condition.** "Only" is asserted (k6-drop-only is killed). The CI branch is asserted (k6-ci-branch-any-check), and so is the bot branch with its window clause (k6-bot-branch-drop-window). The blind pass's five condition mutants were killed as well.
- **The resumed worker reposts and exits.** Deleting the sentence is killed, as are replacing "repost ... and exit" with a wait (two mutants) and inverting "still open".
- **The Test plan's claim, "catch removal of the rule", holds for criterion 9.**

The survivors keep every word criterion 9 uses ("reposts the handoff and exits"), and the text that results still satisfies criterion 9 as written. Under E-13 (case4, carried in case5), removal means removing or replacing a criterion-named rule's operative words. The survivors remove neither "repost" nor "exit". They change only "without waiting", words criterion 9 does not use. The line was applied the same way in earlier rounds: F-26's "at once" and "10 minutes by default" mutants counted as removals because criteria 8 and 6 name those words, and here no criterion names "without waiting".

The finding fails each limb of the rule:

- **(a)** No criterion is violated at the head. The Test plan's removal claim holds, and #387 discloses that contradicting additions are not caught.
- **(b)** No audience takes a wrong action at this head. The maintainer chain needs a later edit of a disclosed class.
- **(c)** There is no loss of integrity or essential use. The text is correct, and L120 still forbids polling.

So the finding is FOLLOW_UP, LOW.

**Precision fix (see record fixes).** The two "wait" and "poll" survivors are not pure additions. Both replace "without waiting" with contradicting words (`blind_pass/mutants.py` L33-L38, `fo_mutants.py` L7-L10). The mechanism says "adding", and the decision relevance says the edits "keep those words and add ... after them". The conclusion stands, because the replaced words are not criterion words, but the record should say "replace 'without waiting'".

### F-33: a hypothesis, FOLLOW_UP or INVESTIGATE

**HOLDS (MODERATE, HYPOTHESIS, FOLLOW_UP).**

- **The textual gap is real.** Nothing bounds repeated reposts, and the source confirms it (SKILL.md L133-L139, against the solo rule at L153).
- **A hypothesis cannot be REQUIRED_REPAIR.** The open question is whether the uncertainty is decision-critical, which would make it INVESTIGATE. It is not:
  - Both candidate triggers need agents to depart from the text or to disagree on identical text. For trigger (i), the worker reads at L135-L138 that a bot wait is satisfied when "the bot window has ended", and at L162-L164 "log the timeout ... and continue; when the worker has exited, the coordinator logs the timeout". So judging that wait "still open" after the window has ended departs from the text.
  - Trigger (ii), zero checks, needs the coordinator and the worker to evaluate the same predicate differently.
  - No criterion requires an aggregate coordinated bound. Criterion 5's "bounds the whole wait" is written for the solo wait, and criterion 8's "are bounded" is met per listener.
  - Watson's first deposition was a reader check on exactly this paragraph, and it did not misread the paragraph. Its recall (W-E-1) found only that the reading is not excluded.
  - No feasible runnable verification exists in scope: there is no coordinator implementation (#387 Out of scope), and live gh runs are not authorized.
- **Severity is right.** MODERATE rather than HIGH is supported. If triggered, the cost is repeated agent starts, reads and comments, paced by agent start-up. There is no integrity, security or compatibility loss, and the merge gate is unaffected.
- **Record suggestion (optional).** Cite L162-L164 together with L135-L138 as the reason the trigger departs from the text. The record already cites L162-L164.

### F-34

**HOLDS on LOW, HYPOTHESIS, FOLLOW_UP.** If triggered, the harm is an early resume or an early undraft, and the merge gate re-reads CI. The record needs one fix: **origin is wrong**. The record says PRE_EXISTING, "the predicate wording predates round 6 (round-4 text), so origin is PRE_EXISTING within this PR". The origin enum is judged against the change under review, and the scope is the whole PR, 1aba47f..614ed9f. The base `SKILL.md` contains none of "checks have completed", "check on the head", "acts at once" or "stop there" (grep exit 1). The PR introduced the predicate, so origin is INTRODUCED, as the blind pass said. This does not affect severity or the decision.

### F-35 to F-38

**HOLDS.** F-35 is INFORMATIONAL, so it cannot be required. F-36 and F-38 are hypotheses about agent judgement, with no criterion violated. F-37 converges after one extra round: criterion 9 names two branches, both are present, and the cost is bounded.

### Prior repairs still holding

| ID | Result | Evidence |
| --- | --- | --- |
| F-30 (HYPOTHESIS, REPAIRED, ACCEPTED) | HOLDS: repaired | The criterion-9 text is at L135-L139. RED was reproduced here: 742e8ab, whose skill equals ac6adea's, fails the new test on four assertions, with no setup errors. GREEN at the head on 3.9.6 and 3.13.15 (47 OK). Seven condition and removal mutants of the new text were killed independently (Table 2), which corroborates the blind pass's six. The old disjunction is refused by `assertNotIn`. |
| F-31 (REPAIRED) | HOLDS: repaired | The comment at T#L142-L143 now claims "a removal or an edit to those words fails" and says "A negation added before an asserted phrase still passes". k6-acts-later is killed by test_rules_keep_their_polarity, and k6-negated-acts-at-once survives, as disclosed. The comment matches the behaviour. |
| F-25 (REPAIRED) | HOLDS | k6-coord-drop-reconnect is killed by test_every_listener_misses_nothing. The front office's replay output for the same mutant (`moriarty-coordinator-skips-reconnect-read.C1.out`) shows FAILED. |
| F-26 (REPAIRED) | HOLDS | Five of the substitutions F-26's mechanism names were re-expressed independently, and all are killed (Table 2). `replay/results.json` has 50 KILLED and 5 APPLY_FAILED. `results-supplement.json` records the five re-applications, and each `.C1.out`/`.rebased.out` shows FAILED. The renamed mutant follows the naming rule. |

_Table 4. Earlier repairs checked again at the head._

### Material reassurances

| Reassurance | Result | Evidence |
| --- | --- | --- |
| Golden passes (criterion 10): 47 tests on 3.9.6 and 3.13 | HOLDS | Table 1. Discover (187 OK) is REPORTED by the front office and was not rerun here. |
| "Every word of criterion 9's rule is asserted" (F-32) | HOLDS | Source and Table 2. |
| "No audience has anything to do before merge" (Watson Table 5) | HOLDS for the skill text | It does not cover merge-gate items 2 and 3, which are the front office's. |
| R-15 "VALIDATED in scratch" | HOLDS | Reproduced independently (`kpromote/results.json`): with the extended phrase, golden passes and the three survivors fail. Not integrated; not required. |
| R-16 "VALIDATED in scratch" | NOT RECHECKED | It is FOLLOW_UP and has no bearing on the decision. The record says it is not integrated and that a fresh reader has not checked the wording, which is accurate scoping. |

_Table 5. Material reassurances in the draft._

### Required repairs

None are recorded, and I confirm that none is owed. No finding is CONFIRMED with an impact chain that meets (a), (b) or (c) at this head. F-32 is analysed above. F-33, F-34, F-36 and F-38 are hypotheses. F-35 is INFORMATIONAL. F-37 meets none of the limbs.

### Probe dispositions

| ID | Disposition | Result | Notes |
| --- | --- | --- | --- |
| P-15 | ARCHIVE | HOLDS | The six blind-pass kills calibrate a maintained test that already expresses the contract. They are not runner-form records, and the record says so. |
| P-16 | ARCHIVE | HOLDS | Regression evidence; the outputs were verified (above). |
| P-17 | MINIMIZE_THEN_PROMOTE, FOLLOW_UP | HOLDS | The detection gate is met: I reproduced it independently. It is not integrated and does not bear on the decision. Wording fix: the rationale gives the oracle as "criterion 9's intent ('exit without waiting')", while F-32 says criterion 9 does not name "without waiting". Say instead that the oracle follows from the skill's rule read with #387's Outcome (agents do not wait on CI), so the two records do not appear to disagree about what criterion 9 requires. |
| P-18 | ARCHIVE | HOLDS | Control for the disclosed limit; it survives as expected. |
| P-19 | ARCHIVE | HOLDS | Watson's faulty run and setup failures are labelled (`out-run1-faulty`, `out3-aborted-setup`) and establish no product result. |

_Table 6. Probe dispositions P-15 to P-19._

### New observation (returned for adjudication, not promoted)

**K6-O-1.** The new test's comment says "a resumed worker whose wait is still open must not wait again" (T#L131-L132). The test does not enforce "without waiting" (k6-without-to-after-waiting and k6-drop-without-waiting survive). A maintainer could read the comment as coverage. This is the F-31 pattern, a test comment that suggests more than the test checks, although this comment states intent rather than detection power. I suggest folding it into F-32's mechanism and disclosure: F-32 is "UNDISCLOSED to maintainers", and the comment points the other way. R-15 (W-R-1a) makes the comment true. It is LOW at most and meets no adverse-consequence limb at this head, so it has no decision effect.

## Required record fixes (no decision effect)

1. **Decision statement missing.** `mkcase6.py` L175 pops `notes.decision_statement`, and `round6-extra.json` has no `final_notes`, so the round-6 record carries only "Decision: READY." Coverage limits must stay visible in the decision statement (records: Decisions). Add one. Proposed wording: "READY (Baker Street component, merge-gate item 1, at 614ed9fb7bd53f1e47adf187060e27913d923878). Merge-gate items 2 (threads, review requests) and 3 (CI) are front-office facts not established by this case; record them before merging. Coverage limits: no live `gh event listen` or `gh pr checks` run (F-34's trigger unobserved); coordinator implementation out of scope; agent behaviour behind F-33, F-36 and F-38 unobserved; blind pass is one context in two roles; isolation by instruction. 18 batched follow-ups, none CRITICAL or HIGH. Valid only for the recorded artifacts, environment and examined scope."
2. **`notes.checker` is stale.** It is round 5's text and cites `DECISION_RECHECK.md`, which does not exist in this case's `evidence/checker/`. Replace it with this check: FRESH_AGENT, `evidence/checker/DECISION_CHECK.md`, recommendation below.
3. **F-34 origin.** Change PRE_EXISTING to INTRODUCED: introduced by this PR at round 4, and older than the round-6 delta. Update the `round6` note to match.
4. **F-32 precision.** The mechanism should say "replacing 'without waiting' with 'after waiting for it to close' / ', or re-query check status until it closes'". The decision relevance should say "replace words criterion 9 does not name", not "add words after them". The same sentence in RU-22 ("survivors add words after it") needs the same fix. Consider adding K6-O-1.
5. **P-17 rationale.** Fix the oracle wording as described in the probe table.
6. **E-20 timestamp.** E-20 is stamped 13:35:00Z, which is later than this check's host clock (13:31Z). If it is an estimate, mark it so, or correct it.
7. **Evidence locations.** Add this check's artifacts (`kmutants.py`, `kmut/`, `kpromote.py`, `kpromote/`, `golden-py39.txt`, `golden-py313.txt`, `red-742e8ab.txt`) to the manifest and evidence locations.

Fixes 1 and 2 are needed before the decision is posted. Fixes 3 to 7 are precision fixes. None changes a severity, disposition or decision, so none needs a recheck beyond source-checking the wording once it is applied.

## Incomplete checks

- **Not run here:** discover (187 tests) and the full 55-mutant replay. Their outputs were inspected, and the spot reproductions above agree with them.
- **Not checked:** merge-gate items 2 and 3 (threads, review requests, CI). They are not mine to read, and the decision is scoped to item 1.
- **Not checked:** the wording of R-16, which is FOLLOW_UP and was given no fresh reader check.
- **Not done:** live GitHub behaviour (F-34). It is not authorized and not decision-critical, because the worst triggered outcome is LOW and the criteria use the same predicate.
- **Sampling:** no optional sampling of the remaining SUPPORTED claims; cross-examination was not assigned.

## Exact draft decision

READY: the Baker Street component (merge-gate item 1) for PR flyingrobots/taskalisk#281 at `614ed9fb7bd53f1e47adf187060e27913d923878`. There are no CRITICAL or HIGH findings, no REQUIRED_REPAIR or INVESTIGATE obligations, and the path to READY is empty. 18 follow-ups are batched.

## Recommendation

**Revise, then issue.** The decision READY holds for the Baker Street component at 614ed9f. Apply record fixes 1 and 2 before posting, and fixes 3 to 7 as precision fixes. None of them changes a material conclusion. Merge-gate items 2 and 3 remain for the front office to establish and record.
