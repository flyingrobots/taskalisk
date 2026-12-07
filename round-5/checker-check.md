# Decision check, case BS-2026-12-07-taskalisk-pr-281-r5

- Phase: decision check, round 5 (triage tier, with a fresh blind pass).
- Subject: flyingrobots/taskalisk#281 at `ac6adeaf0d149c276025c1c3a6c63c7a94afe2a2`, base `1aba47f7a3615f710aee62048732a34ea2bc93dc`.
- Draft checked: `papers/CASE_FILE.md`, case-input-sha256 `9752119e57c57f0ca1e8b5553ede484d74fd75541c3ebc0d60cf887c112e58ac`. The manifest is current and the digest of `case.json` matches it.
- Exact draft decision: **READY**. `path_to_ready` is `[]`. Thirteen batched follow-ups: F-10, F-16 to F-21, F-23, F-27 to F-31.
- Checked at: 2026-12-07T12:50Z.

## Reviewer basis

- Basis: FRESH_AGENT. I had no prior context on this series.
- Author overlap: none. I did not write the subject, case.json, mkcase5.py or any testimony.
- What I read:
  - the packet;
  - `case.json`, `mkcase5.py` and `papers/CASE_FILE.md`;
  - `BLIND_PASS.md`, `mutants.py` and `mutants.out`;
  - the front office's `COMMANDS.md`, `replay55.py`, `replay/results.json` and a sample of the `.out` files;
  - `fo-never/results.json`, `issue-387.md`, `pr-state-read1.json` and `pr-threads-read1.json`;
  - from round 4: `case.json`, `DECISION_CHECK.md` (the E-13 reasoning), Moriarty's `make_mutants.py` and `MORIARTY.md`, and `WATSON_REPAIRS.md` L125;
  - the subject's SKILL.md L112-L170 and its test file in full.
- Prior knowledge: only the workspace AGENTS.md and CLAUDE.md.
- Cross-examination sampling: not assigned, not performed.

## Executions (EXECUTED in this case)

- Scratch copy: `evidence/checker/copy/`.
  - Made by `git archive ac6adea | tar -x`, then `git init` and a scratch commit (45f88d16…). That repository has no hooks, and no hook-skipping option was used.
  - Its SKILL.md and test file have the same sha256 as the head (b9ed9c2b…50da51 and 2348b9c0…5ec8d).
  - Python 3.13.15, `PYTHONDONTWRITEBYTECODE=1`.
  - Isolation by instruction only: no network sandbox. No test that calls `gh` was run.
  - The subject worktree was not touched.
- Golden plan: `python3.13 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` ran 46 tests, OK, exit 0. Output: `golden.out` (sha256 f3b4053d…).
- Mutants: `python3.13 -I k_mutants.py copy runs`, run from `evidence/checker`.
  - Script: `k_mutants.py` (sha256 43844af1…).
  - Results: `runs/results.json` (sha256 848af54b…), with one `.out` per mutant.
  - Method: each mutant rewrites SKILL.md with a whitespace-tolerant regex. The regex must match exactly once, or the mutant is recorded as SETUP_FAILED.
  - Each mutant then runs the execute-skill test module, and the original bytes are restored afterwards. Restoration was asserted, and `git status --short` in the copy printed 0 lines.

| Mutant | Class | Outcome | Failing tests |
| --- | --- | --- | --- |
| k5-control-identity | control | SURVIVED (correct) | none |
| k5-coord-drop-reconnect-read | removal (F-25) | FAILED | test_every_listener_misses_nothing |
| k5-description-drops-no-polling | removal (F-22) | FAILED | test_rules_keep_their_polarity |
| k5-window-measurer-removed | removal (F-24) | FAILED | test_criterion_clauses_…, test_rules_keep_their_polarity |
| k5-never-acts-at-once | negation insertion (AC8) | SURVIVED | none |
| k5-never-keep-listening | negation insertion (AC5) | SURVIVED | none |
| k5-never-gives-as-data | negation insertion (AC3) | SURVIVED | none |
| k5-not-accepts-only-from | negation insertion (AC3) | FAILED | test_rules_keep_their_polarity |
| k5-never-run-local-checks ("Do not Run the …") | negation insertion (AC2) | SURVIVED | none |
| k5-never-reports-to-user | negation insertion (AC8) | FAILED | test_rules_keep_their_polarity |
| k5-dont-read-on-attach | negation insertion inside an asserted phrase (AC5) | FAILED | test_solo_event_wait_misses_nothing |
| k5-logs-timeout-never | negation insertion inside an asserted phrase (AC7) | FAILED | test_bot_window_has_an_owner, test_criterion_clauses_… |

_Table 1. Checker mutants. Every FAILED output contains an AssertionError on the intended phrase; none contains an import ERROR._

- For each mutant, I checked the failing tests against the clause the mutant edits. I record the three removal mutants as KILLED.
- `k5-never-run-local-checks` is artificial: it puts a capital "Run" in the middle of a sentence. It shows that the round-4 Moriarty mutant `local-checks-forbidden` ("Never run …") was caught only because the capital "R" is part of the asserted phrase.

## Per-ID results

| ID | Result | Evidence |
| --- | --- | --- |
| Identity of the installed file (R-11 and R-12 integrated byte for byte) | HOLDS | sha256 2348b9c0…5ec8d at the head and in round 4's `final-validation-4/…proposed.py`, recomputed. `git diff 2730687 ac6adea -- skills` is empty, and `git merge-base --is-ancestor 2730687 ac6adea` exits 0. |
| F-25 repaired | HOLDS | Test L121 asserts the full clause "…when it attaches and again after a reconnect". My `k5-coord-drop-reconnect-read` fails on that phrase. The front office's replay outputs (moriarty-coordinator-skips-reconnect-read, sweep-r4-coord-no-reconnect) show the same AssertionError. |
| F-26 repaired (scoped to R-12's recorded acceptance) | HOLDS, with a wording defect noted under F-31 | R-12's acceptance has three parts: the coverage map, the 55 mutants, and golden on 3.9 and 3.13. The skill text is unchanged since round 4, so the round-4 coverage map still applies. `replay/results.json`: 55 of 55 KILLED and `restored: true`. Every replay `.out` except golden contains an AssertionError, and none has `ERROR:` lines. The front office labelled KILLED by exit code alone; I checked the output type, which closes that gap for this record. The impact "None active … for the swept clauses" is correctly scoped. |
| F-22 repaired | HOLDS | Test L149 asserts "without CI polling" in the description. `k5-description-drops-no-polling` FAILED. |
| F-24 repaired | HOLDS on substance; record FAILS on consistency (minor) | Asserted at L145 and L167. `k5-window-measurer-removed` FAILED. But `decision_relevance` still reads "No criterion names it; FOLLOW_UP." next to `resolution: REPAIRED`. |
| F-25 and F-26 `round5` fields | FAILS (record consistency, not decision-relevant) | The `round5` text says "…Unchanged." because mkcase5.py sets the generic text and never overrides it for these two. Their `decision_relevance` says "repaired … verified this round". |
| F-31 (B-F-1): status, severity and mechanism | HOLDS | Reproduced in three independent runs: the blind pass, `fo-never`, and my k5 runs. Three of three survive. CONFIRMED, LOW and INTRODUCED are supported. |
| F-31 disposition FOLLOW_UP under the adverse-consequence rule | HOLDS, as a defensible stated reading; the rationale needs two additions | See the section on F-31 below. |
| F-31 repair ID "R-13" | FAILS (structural) | `notes.repairs` now contains two entries with id R-13: round 4's DOC repair for F-28, F-29 and F-30, and the new TEST repair for F-31. CASE_FILE.md L1346 and L1359 show both. The F-31 repair needs a new ID (R-14), with F-31's `repair` field and P-14's rationale updated to match. |
| B-F-2 mapped to F-16 | HOLDS | Same source (SKILL.md "a single timed event listener", gh `--count` default 1). Round 4 already folded the restart-extends-window variant into F-16 (Moriarty M-F-3 part b). No new mechanism. |
| B-F-3 mapped to F-20 | HOLDS | Same mechanism: commit statuses send no check-suite event, and the bounded handoff covers it. Keeping F-20 as LOW HYPOTHESIS rather than adopting the blind pass's INFORMATIONAL is conservative and does not affect the decision. |
| Round budget (RU-14) | HOLDS | Severity counts by round: case 1 (MODERATE 2, LOW 6), case 2 (3/9/1), case 3 (4/17/3), case 4 (4/23/3). No CRITICAL or HIGH finding was ever raised, so continuing without a Referral is permitted, and the case records why it exceeded the budget. |
| Tier and basis (RU-15, RU-16) | HOLDS | DELTA_ANCESTOR is valid: `from_head` equals the prior head, and ancestry was verified. The delta is the test file only (+44/-1). The blind pass read the whole base..head diff (BLIND_PASS L5) and reports compliance with the blindness instructions and its exposure to commit messages. Triage on a tests-only delta, with a binding blind pass, is proportionate. |
| Decision READY | HOLDS (Baker Street component only) | No CRITICAL or HIGH finding is open. No finding is REQUIRED_REPAIR or INVESTIGATE. The open HYPOTHESIS findings (F-19, F-20, F-28 to F-30) are LOW, and none bears on a criterion. Golden passed (EXECUTED by me). Criteria 1-8 hold by source; the blind pass's B-C-1..B-C-9 agree. Criterion 10's limit is disclosed. The coverage limits are listed in the notes. |
| Probe P-14 ARCHIVE | HOLDS | The replays are regression evidence. R-14 (renumbered) is FOLLOW_UP, so promotion is not required. |
| Coverage matrix | FAILS (record accuracy, minor) | See the note below the table. |
| Disclosures | HOLDS, with one omission | The header's `separation` field discloses that the session wrote the commits and that the round-4 Agency authored the test file. It omits that the overclaiming comment F-31 reports is the Agency's own text. See the F-31 section. |
| Case header | FAILS (record completeness, minor) | See the note below the table. |
| `notes.checker` | FAILS (stale) | It still describes the round-4 checker. It must record this round-5 check (FRESH_AGENT) and its result. |

_Table 2. Result for each checked ID._

Coverage matrix:

- Every row carries the same `round5` note, "…plus F-31 for regression sensitivity". That note does not apply to the Saved positive evidence, Identity, or CLI rows.
- The Repository conventions row's outcome still reads "F-25 and F-26 required". It should say that both were repaired at ac6adea, cite `replay/results.json`, and add F-31.

Case header:

- `case.json` reuses `header.blind.json`, so its `evidence_locations` lists only what the blind pass could read.
- It omits the front office's replay and fo-never results, the prior case, the PR reads and the checker report.
- Its `authorized_actions` field says "no GitHub reads", which describes the blind pass, not the front office.
- Use the checker header's `evidence_locations`, adding `evidence/checker/`.

## F-31: the line between FOLLOW_UP and REQUIRED_REPAIR

1. **The E-13 reading is stated, and it is tenable.**
   - E-13 (round 4) put the line here: an edit that "removes or replaces the operative words" must be caught, and "an addition that leaves those words in place" belongs with F-13.
   - An inserted "never" leaves every asserted word in place, so it falls on the F-13 side.
   - The blind pass's other survivors are of the same kind: appended qualifiers such as "if you have time" and "unless it approves". Round 4's R-12 acceptance is a coverage map, which by construction catches removals and replacements, not insertions.
   - So F-26's REPAIRED status is consistent with its recorded acceptance.
   - Round 4's checker held that either reading of #387's sentence is tenable if the reading is stated. Round 5 states it.
2. **The rationale must address one tension in the series' own record.**
   - F-26's mechanism lists Moriarty's "'Run' to 'Never run'" among the edits that must be caught.
   - That edit was caught only because the capital "R" of "Run" is part of the asserted phrase. The patch also replaced the purpose clause.
   - My `k5-never-run-local-checks` shows that a negation which keeps "Run" capitalised survives.
   - The F-31 ruling should say why "Never run" counted as replacing words (the asserted word "Run" changes) while "never acts at once" does not. Otherwise a reader of F-26's examples will take negation as covered.
3. **The adverse-consequence analysis holds, but its rationale should be fuller.**
   - Clause (a): #387 promises only that removal is caught. Under the stated reading, an inserted negation is the disclosed addition class, so no criterion is violated.
   - Clause (b) is the closest call. The test comment ("so an in-place inversion fails as well as a removal") and the commit message overstate what the tests catch. A maintainer who relies on that comment could accept an edit that inserts a negation because the suite is green.
   - I accept FOLLOW_UP on two grounds:
     - the blind pass, the finding's independent originator, rated it LOW FOLLOW_UP;
     - the consequence chain needs a review that relies on a test comment rather than the diff, and #387 already says that contradicting additions are not caught.
   - The fix is a one-line comment change. The user may choose to include it in this PR, and records allow a batched follow-up to be included when the user authorizes it.
4. **Disclosure omission.**
   - The overclaiming comment comes from the Agency's own round-4 Watson R-12 proposal (`../case4/evidence/watson/WATSON_REPAIRS.md` L125).
   - R-12's `new_claims` field reads "None: every phrase is copied from the head text". That missed the new factual claim in the comment, and three round-4 checker passes did not catch it.
   - F-31's record should state this origin. An erratum on R-12's `new_claims` is needed. The records require new factual claims in repair text to be checked, especially assurances.

## Merge-gate evidence (the front office reads it separately)

The `pr-state-read1.json` read (2026-12-07, around 12:38Z) does not contradict the case, because the case asserts only the Baker Street component. It does show that the gate did not yet hold at that read:

- Rust workspace, Rust native runner (macOS), Rust planning bounds and Mermaid golden diagrams were IN_PROGRESS.
- CodeRabbit was IN_PROGRESS on ac6adea.
- `reviewDecision` was CHANGES_REQUESTED, from CodeRabbit's standing reviews of 4d7c7d7 and 3c810cd.
- `mergeStateStatus` was BLOCKED.
- Review threads: 3, all resolved. Review requests: 0.

The read also raises three points for the front office:

- `COMMANDS.md` lists `pr-state-read2.json` and `pr-threads-read2.json` ("Re-read before issue"). Neither file existed when I checked. Create them or correct `COMMANDS.md` before the case cites them.
- CodeRabbit was still reviewing the head. The skill's own bot window applies: a new bot review of ac6adea could open new threads, so the gate must be re-read after it lands.
- Unlike round 4 (its RU on PR reads), round 5 has no ruling that records the merge-gate reads at ac6adea.

## Required changes before issue (none changes the decision)

1. Renumber the F-31 repair to R-14 in `notes.repairs`, in F-31's `repair` field and in P-14's rationale. The case must not carry two R-13s.
2. Add an erratum (E-18) correcting round 4's R-12 `new_claims` ("None") to record the comment's claim that inversions are caught. Add the Agency origin (Watson's R-12 proposal) to F-31's `history` or `disclosure`.
3. Extend F-31's `decision_relevance` with the "Never run" versus "never acts" distinction (point 2 of the F-31 section), citing `evidence/checker/runs/results.json`.
4. Fix the stale fields:
   - F-25 and F-26 `round5`: say they were repaired and verified this round;
   - F-24 `decision_relevance`;
   - the coverage-matrix `round5` notes and the Repository conventions outcome;
   - `notes.checker`: add this check as FRESH_AGENT, recommending "revise, then issue".
5. Make the case header list the front office's actual evidence locations (front_office replay and fo-never, prior case, PR reads, checker).
6. Record the round-5 merge-gate reads in a ruling at issue time, after CI and CodeRabbit finish. Make the read2 files exist, or remove them from `COMMANDS.md`.

Items 1 to 5 are record corrections that do not change a material conclusion if applied as worded, so they need no recheck. If the front office instead changes F-31's disposition or severity, or the decision, that needs a recheck.

## Recommendation

**Revise, then issue.** READY holds for the Baker Street component at ac6adea:

- F-25 and F-26 are repaired at the actual head, and I verified this by execution.
- F-22 and F-24 are correctly marked repaired.
- F-31 is FOLLOW_UP under a stated and tenable reading.
- No CRITICAL or HIGH finding has been raised in any round.

The merge itself still depends on the front office's re-read of CI, threads, review requests and CodeRabbit's pending review.

## Artifacts

All paths are relative to `evidence/checker/`:

- `copy/`: the scratch copy (retained);
- `golden.out`;
- `k_mutants.py`;
- `runs/results.json` and `runs/*.out`;
- `runs-stdout.txt` (sha256 7c1a7788…).

No cleanup was performed.
