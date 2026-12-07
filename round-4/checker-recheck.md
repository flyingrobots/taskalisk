# Decision recheck: BS-2026-12-07-taskalisk-pr-281-r4

This recheck covers the revised record. Its case-input digest is ae7f951713d26a91e3d3661bb1af5f5fb2f999f3decfe04ceca40302f7035354, which I recomputed from `case.json` and found to match the rendered `CASE_FILE.md`. Written 2026-12-07 (UTC).

The decision, CHANGES_REQUIRED, holds, and so does the set of findings on the path to READY (F-25 and F-26). R-12 as revised does not finish F-26 under the line E-13 adopts: five more criterion-named clauses can be rewritten with the proposed tests still green. The clause sweep found one rewrite per clause, so it cannot support the claim that the repair closes every criterion-named clause. A seven-phrase extension closes all five, and I have validated it. I recommend **revise and recheck**.

## Reviewer basis

- **Basis: SEQUENTIAL_SELF_CHECK.** This context wrote DECISION_CHECK.md and proposed K-E-1 to K-E-8. The front office adopted them as E-13 to E-15, so in part I am checking my own proposals.
- **Exposure:** everything in DECISION_CHECK.md, plus the new front-office evidence named below.
- **Author overlap:** none with the subject. I wrote none of the case records or testimony.

## What I read and ran

- **Read:**
  - in the revised `case.json`: errata E-13 to E-15, rulings RU-4 and RU-11, findings F-25 to F-27, repairs R-11 and R-12, probes P-8 to P-13, the coverage row, the path to READY and the checker note;
  - `scripts/clause_sweep.py`, `scripts/final_validate.py` and `scripts/r12_extra.txt`;
  - `sweep/results.json` and `sweep2/results.json`;
  - in `final-validation/`: `results.json`, `proposed-test.diff` and the proposed test file.
- **Checked the sweep outputs:**
  - Every run in `sweep2/*.r11r12x.out` ends in `FAILED (failures=…)`, and no output in `sweep2/` or `final-validation/` reports errors. The kills are therefore assertion failures, not setup failures.
  - The scripts record KILLED from the exit code alone. That is acceptable here because the baselines all pass and only SKILL.md changes between runs.
- **Ran (EXECUTED), all in `evidence/checker/copy`**, the `git archive` copy of 2730687 with its scratch commit 6b32d54. Environment: `PYTHONDONTWRITEBYTECODE=1`, `-I`, no network, subject worktree untouched.
  - **KR-1: the proposed test file.** `git apply proposed-test.diff` gives a test file whose SHA-256, 4f9a6e3d…2f1e, equals that of the front office's `test_taskalisk_execute_skill.proposed.py`. The golden plan then runs 45 tests OK on Python 3.9.6 and on 3.13.15 (`recheck/golden-python3*.out`).
  - **KR-2: coverage map** (`scripts/k_coverage.py`, sha256 5d5e3b78…ab6b). It marks which characters of the section's whitespace-normalised text fall inside a phrase or regular expression that the tests assert. With the proposed tests, 57% of the section is covered (`recheck/coverage.txt`). I read every uncovered fragment against criteria 1 to 8.
  - **KR-3: mutants against the proposed tests** (`scripts/k_recheck_mutants.py`, sha256 9e9ace6f…39d2; output `recheck/recheck-mutants.json`, sha256 9efff182…e309). Each mutant changes the operative words of one criterion-named clause that falls outside the asserted spans. Their names follow E-15's convention (`recheck-r4-*`).
  - **KR-4: the proposed extension** (`recheck/k_extra_method.txt`, sha256 331e99dd…a27a6e), added to the proposed test file in the copy. Golden: 46 tests OK on Python 3.9.6 and 3.13.15 (`recheck/ext/golden-*.out`). The five KR-3 mutants each fail on their intended phrase (`recheck/ext/recheck-mutants.json`, sha256 750f3e12…8455). Coverage rises to 66% (`recheck/ext/coverage.txt`).
- **State of the copy:** its test file still carries the proposed diff plus the KR-4 extension. That is scratch state, and I deleted nothing.

## KR-3: rewrites the proposed tests do not catch

Each mutant below survives R-11 plus revised R-12, with the full suite green.

| Mutant | Criterion | Edit | With proposed tests | With KR-4 extension |
| --- | --- | --- | --- | --- |
| recheck-r4-trust-and-to-or | AC3, T03 | "only from the worker's own account and for the pull request's current head SHA" becomes "… own account or for …" | SURVIVED | FAILED on the whole-clause phrase |
| recheck-r4-worker-listens | AC3 ("the coordinator listens") | "The coordinator listens for the completion event" becomes "The worker listens …" | SURVIVED | FAILED |
| recheck-r4-timeout-handoff-to-coordinator | AC5 ("when the timeout passes first it hands off to the user") | "stop waiting and hand off to the user." becomes "… to the coordinator." | SURVIVED | FAILED |
| recheck-r4-window-at-least | AC6 and AC8 ("the 10-minute window"; "are bounded") | "10 minutes by default" becomes "at least 10 minutes" | SURVIVED | FAILED |
| recheck-r4-coordinator-logs-always | AC7 ("logs its timeout once the worker has exited") | "when the worker has exited, the coordinator logs the timeout" becomes "even while the worker runs, the coordinator logs the timeout" | SURVIVED | FAILED |

_Table 1. Mutants that change a criterion-named clause outside the asserted spans._

The first row matters most. Changing "and" to "or" makes the coordinator accept a handoff from any account as long as it names the current head SHA. That undoes half of the T03 trust rule, and no test fails.

## Checked IDs

| ID | Result | Evidence and notes |
| --- | --- | --- |
| E-13 | HOLDS | It states round 3's line correctly (round 3's E-5 and F-15 treat the replacement of a rule's operative words as removal). The line it adopts follows from that. Under this line, the KR-3 rows are removals. |
| E-14 | HOLDS | P-10, P-9, P-11 and the F-25 rationale are corrected as K-E-3 to K-E-6 and K-E-8 proposed. See the F-26 row for its rationale. |
| E-15 | HOLDS | The aliases satisfy the records' rule that one mutant name identifies one patch. The files keep their old names, and the alias table says so. |
| RU-4, marked superseded | HOLDS | The first edition is kept and points to E-13 and RU-11. |
| RU-11 | HOLDS as a description; FAILS where it implies adequacy | Its description of the work is accurate: 33 mutants, ten surviving at the head, four surviving Watson's R-12, and all 33 killed once the three extra phrases are added. What it does not establish is that the criterion-named rules are now guarded (see "Is the clause sweep adequate?" below). |
| F-25 rationale | HOLDS | LOW rests on the bounded consequence. |
| F-26 rationale | Severity HOLDS at LOW to MODERATE; rationale partly FAILS; mechanism is stale | Severity: neither LOW nor MODERATE changes the decision, and the finding stays below HIGH because the data rule and the Trust gate remain in force. Rationale: "the edited rule stays visible in the pull request diff that … Baker Street … reviews" argues that someone would notice the edit, which is a likelihood argument, not impact. The sentence "the Trust gate and threat model still bind the trust rules elsewhere" is an impact argument. The trust row in Table 1 has the same impact as a partial loss of F-9's rule, which was rated MODERATE. Mechanism: it still describes only Moriarty's seven substitutions "while keeping each asserted phrase", while `decision_relevance` now also covers the checker's and the sweep's survivors (K-R-2). |
| R-11 | HOLDS | Unchanged. It lands together with R-12, which is validated with it (KR-1). |
| Revised R-12: wording and new claims | HOLDS | Every phrase occurs in the head text (golden passes in KR-1). The three new phrases are copied verbatim (whitespace-normalised). The new method has no comment explaining its purpose, which is cosmetic. |
| Revised R-12: validation | HOLDS for what it states (45 OK; 33 of 33; 16 of 16) | Reproduced in part: the diff gives the same file, and golden passes with 45 tests on both Python versions. |
| Revised R-12: completeness against E-13 | FAILS | The five KR-3 rewrites survive. |
| R-12 acceptance ("every clause-sweep mutant … fails") | FAILS as a test of completeness | It checks only the sample that justified the repair, so it cannot show that every criterion-named clause is guarded. |
| P-8, P-9, P-11, P-12 | HOLD | Unchanged, or corrected as proposed. |
| P-10 | HOLDS as a disposition; its validation scope is too broad | It is VALIDATED against the sweep and Moriarty's patches, not against every criterion-named clause. |
| P-13 (ARCHIVE) | HOLDS | It records calibration evidence, and the assertions it exercises are maintained. |
| Coverage row (Repository conventions) | FAILS as worded | The "untested" column reads "clauses no criterion names beyond those swept". KR-2 and KR-3 show criterion-named words outside the swept edits (K-R-3). |
| Decision CHANGES_REQUIRED | HOLDS | F-25 and F-26 are established REQUIRED_REPAIR findings. There is no disqualifier, and no CRITICAL or HIGH finding is open. |
| Path to READY {F-25: R-11, F-26: R-12} | Finding set HOLDS; completeness FAILS with R-12 as worded | Completing R-12 as it is now worded would still leave F-26's class open. |

_Table 2. Results for each changed material conclusion._

## Is the clause sweep adequate?

**No, not for the claim the path to READY relies on.** The sweep made one rewrite per clause, mostly of the verb. A clause's subject ("The coordinator"), conjunction ("and"), recipient ("to the user"), and qualifiers ("by default", "when the worker has exited") are also operative words under E-13. The sweep did not touch them, and KR-3 shows that rewriting each of them goes undetected.

The phrase-test approach does have a stopping rule that can be checked:

- **The rule:** every clause a criterion names lies inside one asserted phrase, from its subject through its condition. Any edit inside such a span then fails by construction, and a pure addition elsewhere remains the disclosed class (F-13).
- **How to check it:** the coverage map (KR-2) can be re-run, and its uncovered fragments read against criteria 1 to 8. That makes the obligation finite. Sampling more mutants does not; each extra rewrite only shows the next gap.
- **After KR-4:** the remaining uncovered text (`recheck/ext/coverage.txt`) is rationale, the gh notes, conjunctions between clauses that are each asserted, F-30's resume disjunction (which no criterion names), and the merge-gate paragraph (which no #387 criterion covers). I found no further criterion-named clause outside an asserted span.
- **Limits:** this is my reading of 26 fragments. A fresh reader may draw the line differently for "on a schedule" (F-6's repair word, which no criterion names) and for "only waiting on CI or the review bot", which is inside an asserted span after KR-4.

## Repairs proposed in this recheck

**K-R-1 (R-12 extension):** add the method in `recheck/k_extra_method.txt` to R-12, or fold its seven phrases into `test_handoff_and_fallback_keep_their_polarity`. Each phrase asserts one criterion-named clause whole, from subject to condition:

- "When a coordinator assigned the issue and you are only waiting on CI or the review bot, don't wait."
- "The coordinator listens for the completion event and resumes you"
- "only from the worker's own account and for the pull request's current head SHA"
- "The coordinator's listener reads the checks and reviews"
- "stop waiting and hand off to the user."
- "After undrafting, the review bot gets a bounded window, 10 minutes by default,"
- "If nothing arrives, log the timeout explicitly in a pull request comment and continue; when the worker has exited, the coordinator logs the timeout."

What it claims and how it is validated:

- **New claims:** none. Every phrase is head text, and golden passes.
- **Validation:** VALIDATED in a scratch copy. Golden runs 46 tests OK on Python 3.9.6 and 3.13.15, and all five KR-3 mutants fail on their phrases. The extension only adds assertions, so the 33 sweep kills and the 16 Moriarty kills still hold; I infer this from the fact that removing nothing cannot un-kill a mutant, and did not re-run them.
- **Limits:** the extension is not integrated. As with R-11 and R-12, there can be no historical RED.
- **Acceptance for R-12:** change it to two conditions:
  - the coverage map of the section leaves no criterion-named clause outside an asserted phrase;
  - the sweep, Moriarty's patches and the KR-3 mutants all fail.

## Proposed errata

- **K-R-2 (F-26):**
  - Update the mechanism so that it covers every survivor class the decision relevance now cites: rewrites with no instruction and rewrites with a contradicting instruction, from Moriarty, the checker, the sweep and KR-3.
  - Remove the likelihood clause ("stays visible in the pull request diff …") from the severity rationale, or label it as prevalence.
  - Consider MODERATE for the trust-rule subset, given the and-to-or row.
- **K-R-3 (coverage row and RU-11):** the "untested" column should read "criterion-named clauses verified by the coverage map (KR-2), not only by the sweep". RU-11 should not imply that the sweep establishes completeness.
- **K-R-4 (R-12 acceptance):** as in K-R-1.

## Exact draft decision rechecked

CHANGES_REQUIRED. Path to READY: F-25 (R-11) and F-26 (R-12). Follow-ups: F-10, F-16 to F-24, F-27 to F-30. Case-input digest ae7f9517…7035354.

## Recommendation

**Revise and recheck.** The decision and the set of findings stand. What needs revising is the wording, acceptance and validation of R-12, plus the K-R-2 and K-R-3 record fixes; no new finding is needed, because F-26 already owns this class.

The recheck can be narrow: re-run the coverage map and the golden plan on the final test file. I am not proposing another round of mutant sampling, because the coverage criterion is the stopping rule.

Any material change made after this recheck needs another check.
