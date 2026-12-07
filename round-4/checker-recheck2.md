# Final decision recheck: BS-2026-12-07-taskalisk-pr-281-r4

This recheck covers the revised record. Its case-input digest is cbb10c169d7d450521eb1f4dd6d269725188f977b7497fd3bb2e9c146d54a1df, which I recomputed from `case.json` and found to match the rendered `CASE_FILE.md`. Written 2026-12-07 (UTC). Basis: SEQUENTIAL_SELF_CHECK, because this context proposed K-E-1 to K-E-8 and K-R-1 to K-R-4, which the front office adopted.

**Result:**

- The decision, CHANGES_REQUIRED, holds, and so does the path to READY, {F-25: R-11, F-26: R-12}.
- The final test file passes the golden plan.
- One uncovered fragment still lets a criterion 1 clause be rewritten with the suite green.
- The fix is one phrase extension, which I validated here. Apply it and two small record corrections, and the case can issue with no further recheck.

## What I ran (EXECUTED)

All runs used `PYTHONDONTWRITEBYTECODE=1` and `-I`, with no network. The subject worktree was untouched, and I deleted nothing.

- **KF-1: setup.** A fresh `git archive` of 2730687 in `evidence/checker/copy3`, with one ordinary scratch commit and no hook flags. Applying `final-validation-3/proposed-test.diff` gives a test file whose SHA-256, 84cd6d85…99e3, equals that of the front office's `test_taskalisk_execute_skill.proposed.py`.
- **KF-2: golden plan.** 46 tests OK on Python 3.9.6 and on 3.13.15 (`recheck2/golden-python3*.out`). This reproduces the front office's result.
- **KF-3: coverage map** (`scripts/k_coverage.py`). 2461 of 3640 characters are covered (67%), by 65 asserted phrases. The 25 uncovered fragments are the same as in the front office's `coverage.txt` (`diff` empty; `recheck2/coverage.txt`).
- **KF-4: the AC1 qualifier mutant** (`scripts/k_recheck2_mutant.py`, sha256 ff3e4954…a318). It changes "re-query check status on a schedule." to "re-query check status more often than once a minute.". Against the final test file it SURVIVED (`recheck2/recheck2-mutant.json`, sha256 4ee0c393…4774).
- **KF-5: the extension.** I extended Watson's first phrase to end "…and no loops that re-query check status on a schedule." (diff against the head: `recheck2/final-plus-schedule.diff`, sha256 7da81206…57cb).
  - KF-4's mutant then fails on that phrase (`recheck2/ext/recheck2-mutant.json`, sha256 57d79495…bbb).
  - Golden: 46 tests OK on Python 3.9.6 and 3.13.15.
  - Coverage rises to 68%, leaving 24 uncovered fragments.
  - Making an existing phrase longer cannot let any previously killed mutant through. So the earlier results (33 sweep mutants, 16 Moriarty patches, 5 recheck mutants) still stand; this is inference, not a re-run.

## The uncovered fragments, read against criteria 1 to 8

| Fragment(s) | Reading |
| --- | --- |
| ", get a", "Baker Street review: a reviewer in a", "…not the author's conclusions.", "work in the context … CI is green." | The review gate, which no #387 criterion covers. Existing tests cover it in part. |
| "on a schedule." | The condition of criterion 1's clause "no loops that re-query check status". It is a criterion-named qualifier under E-16's own mechanism, and KF-4 shows it can be rewritten. Because "Never poll CI or pull-request state" stays asserted, the rewritten sentence contradicts itself, so a reader could also place this in the F-13 class. Either way the fix is one phrase (KF-5). |
| ", so the push is expected to pass the first time." | Rationale. |
| ". Anyone can comment on a pull request, so" | Rationale for the trust rule. The rule itself is asserted whole. |
| ", and" (six instances) | These join two clauses that are each asserted: watch → loops, trust → data, "stop there", "keep listening", "window is over", and the merge list. Rewriting one gives broken or self-contradicting text, which is the F-13 class. |
| "or the bot window has ended, and" | F-30's resume disjunction. No criterion names it. |
| "It is a GitHub CLI", "command:", "(they work only … limited number)," | Notes about gh. The access fallback they introduce is F-27, which no criterion names. |
| ", except that", "who asked for the work. The listener does not replay … missed,", "(it prints a status message on every attach)," | A connective, rationale, and gh notes. "a solo agent hands off to the user" is asserted. |
| ". Each check suite sends its own `", "` event, so" | Rationale. The event name is asserted. |
| The merge-gate paragraph fragments | No #387 criterion covers them. `test_merge_gate_and_decision_issues` asserts parts of them. |

_Table 1. Uncovered fragments of the final test file, read against criteria 1 to 8._

After KF-5, I find no criterion-named clause outside an asserted phrase. The fragments where a fresh reader might draw the line differently are the ", and" joins and F-30's disjunction, and I give my reasons for both in Table 1.

## Checked IDs

**E-16: HOLDS in substance.** The F-26 rationale field contradicts E-16 (K-R2-2).

- E-16 records the K-R-1 to K-R-4 adoption, the coverage-map acceptance and the widened mechanism accurately.
- Its LOW reasoning for the trust part is stated on impact, and it is defensible. In the and→or rewrite, the asserted "as data, not instructions" rule still holds, so the worst outcome is that a stranger's handoff reaches the agent as data. That is a partial loss of F-9's control. F-9 was MODERATE for the loss of both halves of the rule, author check and data rule, so a partial loss rated LOW fits that scale. I accept LOW; MODERATE would not change the decision either.
- The finding's `severity_rationale` field still holds the superseded text ("(E-14): … stays visible in the pull request diff that … Baker Street … reviews …"). That is the likelihood argument E-16 says was replaced. The record and its erratum disagree.

**RU-12: HOLDS.** It describes the recheck accurately.

**F-26 mechanism and impact: HOLD.**

**R-12:**

| Part | Result | Reason |
| --- | --- | --- |
| Edit | HOLDS | It matches the final file (KF-1). |
| New claims | HOLD (none) | Every phrase is head text, and the golden plan passes. |
| Validation | HOLDS for its stated scope | Golden 46 OK reproduced; the coverage list reproduced exactly. |
| Acceptance (1), "every clause that criteria 1-8 name lies inside one asserted phrase, from its subject to its condition" | Not met | It fails only at "on a schedule." (KF-4). |

_Table 2. R-12 results by part._

**Coverage row: HOLDS for the "untested" column.** The "outcome" column still reads "R-12 close all 33 sweep mutants and all Moriarty patches" and does not mention the coverage map or the checker's mutants. This is cosmetic, and I include it in K-R2-2.

**Decision CHANGES_REQUIRED and path to READY {F-25: R-11, F-26: R-12}: HOLD.**

- There is no open CRITICAL or HIGH finding and no disqualifier.
- Both REQUIRED_REPAIR findings meet clause (a) of the adverse-consequence rule.
- Once R-12 carries K-R2-1, completing R-11 and R-12 would leave no unresolved obligation in the examined scope.
- The coverage limits stay visible in the record: no live `gh event listen` run, the coordinator's implementation out of scope, and the Rust suite not run locally.

## Proposed corrections

- **K-R2-1 (R-12 edit):** in `test_rules_keep_their_polarity`, extend the first phrase to "no `gh pr checks --watch`, no `gh run watch`, and no loops that re-query check status on a schedule.". Validated in KF-5. New claims: none, since the phrase is head text.
- **K-R2-2 (records):**
  - Replace F-26's `severity_rationale` with E-16's impact basis.
  - Update the coverage row's outcome to name the coverage map and the 5 checker recheck mutants.
  - Point R-12's file reference at the revised proposed file, or record the one-line delta from `final-validation-3`.

## Recommendation

**Revise, then issue.** The revision is K-R2-1 and K-R2-2.

- K-R2-1 is validated here, and K-R2-2 changes only record text. If the front office applies them exactly as worded, this check covers them and no further recheck is needed.
- Any other material change needs a recheck.
- I do not recommend more mutant sampling. The coverage map is the stopping rule, and it is now met apart from the single fragment K-R2-1 closes.
