# Decision check: BS-2026-12-07-taskalisk-pr-281-r4

Phase: decision check (fresh checker), standard tier, round 4. Written 2026-12-07 (UTC).

The draft decision, CHANGES_REQUIRED, holds. The path to READY does not hold: by the case's own removal-versus-contradiction line (RU-4), at least four more criterion-named rules can be removed with the suite green, and R-11 does not catch them. I recommend returning the case for adjudication.

## Reviewer basis

- Actual basis: FRESH_AGENT. This is a new context with no earlier part in this case series.
- Prior exposure: none before this check. During the check I read round 3's `case.json` and its checker record (`case3/evidence/checker/DECISION_CHECK.md`, the K-E5 and F-15 passages) to test RU-4's claim that it is consistent with round 3. My judgement was therefore exposed to the reasoning of round 3's checker.
- Author overlap: none. I wrote no commit, testimony or case record. Every role in the series, including this one, runs on the same model family, so separate contexts are not statistically independent.
- Voice: plain, as the commission asked. The header's `plain: false` does not change any fact here.

## What I read and ran

- Read: the role packet; `case.json`, whose canonical digest f28586884200b8e0c6140a9aee9c016c8b68ece0c864eeeb5e3ea2dfddc6dfc5 matches the rendered `papers/CASE_FILE.md`; `adjudication.json` through `mkcase4.py`; `HOLMES.md`, `MORIARTY.md` and the W-R-2 part of `WATSON_REPAIRS.md`. The frozen digests in `testimony-frozen.sha256` verify OK. I also read `issue-387.md`, `COMMANDS.md`, the R-10 and R-11 scripts and outputs, the two RED outputs, `pr-state-read1.json`, `pr-state-read2.json` and `pr-threads-read1.json`. From the subject at 27306877592020ebdc86192bd63ab1ec4390c414 I read `skills/taskalisk-execute/SKILL.md` (L1-L9, L105-L170), `tests/test_taskalisk_execute_skill.py` (L1-L140) and the delta diff from c946358 to 2730687. From round 3 I read the rulings, the probe triage, F-13 and F-15, `mutate.py`, and the K-E5 passage of its checker record.
- Not read: `WATSON_FIRST.md` in full, the remaining sections of the threat model, and the round-3 testimony beyond the passages named above.
- Ran (EXECUTED):
  - Setup: `git archive 2730687` extracted into `evidence/checker/copy`, followed by `git init` and one ordinary commit (6b32d54) so that `test_build_skill_release` can run `git rev-parse HEAD`. The copy has only sample hooks, and no global `core.hooksPath` is set (the lookup exits 1). No hook-skipping flag was used.
  - Runs: Python 3.13.15 with `PYTHONDONTWRITEBYTECODE=1` and `python3.13 -I`, working directory `evidence/checker`. Each mutant is an exact single-occurrence replacement in the copy's SKILL.md, and each script restored the files (`restored: true` every time).
  - Isolation: no network use, no GitHub calls and no `gh` subscription. The only isolation is the scratch directory, and the tests read files and run local git.
  - The subject worktree was not modified.

| Run | Script | Output |
| --- | --- | --- |
| K-X1: two reproductions, four new mutants, each against the head tests and the R-11 tests; golden plan with R-11 | `scripts/k_mutants.py` (sha256 7f138c1f…58fd) | `runs/` (`results.json` sha256 eed1b781…2026) |
| K-X2: the four new mutants against the R-11 plus R-12 tests (W-R-2 verbatim); golden plan with R-11 and R-12 | `scripts/k_mutants_r12.py` (sha256 06edffb1…9a1a) | `runs-r12/` (`results.json` sha256 13f13e4b…b6a) |
| K-X3: the trust-rule mutant against the head tests and the R-11 plus R-12 tests | `scripts/k_mutant_trust.py` (sha256 77e65da2…3388) | `runs-r12/coordinator-sees-handoff.*` (sha256 e97cb543…32cb) |

_Table 1. Checker runs, their scripts and their outputs._

These runs are mutation calibration, not historical reproduction. Mutant names: `coordinator-skips-reconnect-read` and `coordinator-ignores-past-event` repeat Moriarty's edits byte for byte; I compared the +/- lines of his patches. The other names are new. They are recorded as replacement strings, not as patch files.

## Results of the mutation runs

| Mutant (criterion) | Edit | Head tests | With R-11 | With R-11 and R-12 |
| --- | --- | --- | --- | --- |
| baseline | none | OK, 16 tests | OK | golden 44 tests OK |
| coordinator-skips-reconnect-read (AC8, F-25) | "when it attaches and again after a reconnect, acts at once" to "when it attaches, acts at once" | OK (survives) | FAIL on the R-11 phrase | n/a |
| coordinator-ignores-past-event (AC8, F-26) | "acts at once if" to "keeps waiting for a new event even if" | OK (survives) | OK (survives) | not run (Watson W-P-1 kills it) |
| coordinator-notes-past-event (AC8 "act at once") | "acts at once if what the handoff" to "notes whether what the handoff" | OK (survives) | OK (survives) | FAIL on "acts at once if what the handoff waits for has already happened on that head" |
| help-check-dropped-condition (AC5 "checks `--help` works and hands off when it does not") | "It is a GitHub CLI preview command: if `gh event listen --help` fails, or" to "It is a GitHub CLI preview command (see `gh event listen --help`). If" | OK (survives) | OK (survives) | FAIL on "if `gh event listen --help` fails, or the account has no access…" |
| coordinator-sees-handoff (AC3, T03) | "the coordinator accepts a handoff only from" to "the coordinator usually sees a handoff only from" | OK (survives) | not run; R-11 does not touch this phrase | FAIL on "the coordinator accepts a handoff only from the worker's own account" |
| local-checks-optional (AC2 "tells agents to run") | "Run the repository's required checks locally" to "You may run the repository's…" | OK (survives) | OK (survives) | FAIL on "Run the repository's required checks locally before each push" |
| handoff-post-optional (AC3 "posts a handoff comment") | "Post a handoff comment on the pull request" to "You may post a handoff comment on the pull request" | OK (survives) | OK (survives) | OK (survives) |

_Table 2. Each mutant against the head tests, the R-11 tests and the R-11 plus R-12 tests. AC is the issue's acceptance-criterion number._

Golden plan with R-11 alone: 43 tests OK (`runs/golden.r11.out`). This reproduces the front office's R-11 validation.

## Checked IDs

### Decision obligation: F-25 and R-11

**F-25: HOLDS.**

- The clause "and again after a reconnect" at L134 is not in any asserted phrase (test L121).
- Moriarty, the front office and K-X1 each ran the deletion mutant, and the suite stays green.
- The finding meets the adverse-consequence rule under clause (a). Criterion 8 names the reconnect read and its test, and the Test plan says that "the phrase checks catch removal of the rule".

**LOW: HOLDS.** The coordinator's bound clause survives the mutant, so the work idles only until the bound and is then reported to the user.

- Proposed erratum K-E-8: the stated rationale ("no present defect in the skill text") is a likelihood argument, which the records exclude as a basis for severity. The rationale should rest on the bounded consequence instead.

**R-11: HOLDS.**

- New claims: none. The phrase is the head text at L133-L134 with its whitespace normalised.
- It resolves F-25 as scoped. Run with R-11, the mutant fails on the new phrase and the golden plan passes with 43 tests (front office and K-X1).
- The dependency note is acceptable. A test-only strengthening cannot have a historical RED, and mutation calibration is the right evidence for it.

R-11 does not resolve the further removals in Table 2 (see "The decision and the path to READY" below).

### Material reassurances

| ID | Result | Evidence |
| --- | --- | --- |
| F-14 repaired at the head | HOLDS (skill text) | The head's L132-L137 and L156-L160 match R-8's edit word for word (delta diff). Diagnostic RED: 6 failures in 92df204 as pushed, and the same 6 on the c946358 skill text, one per new phrase. GREEN: 16 tests at the head (K-X1 baseline). The regression guard for F-14's own text is incomplete: F-25, plus coordinator-notes-past-event in Table 2. |
| F-15 repaired at the head | HOLDS for its six named items | `r10-calibration`: baseline exit 0. Each of the five mutants fails its intended test on the phrase R-10 added; I checked each `.out` file. The same class (a criterion-named rule removed while its asserted fragment survives) recurs at other clauses: F-25 and Table 2. |
| F-1 to F-4, F-6 to F-9, F-11, F-12 unchanged | HOLDS | The delta changes only the coordinator paragraph (one appended sentence; L132 rewrapped) and the bot-window sentence. F-12's text is rewritten, and the case records that correctly. For F-9 the rewrap is not a change of substance, although the generic note says "does not touch this text". |
| No CRITICAL or HIGH finding is open (RU-1, the round-budget continuation) | HOLDS | All 30 findings are MODERATE, LOW or INFORMATIONAL. The reckoning counts (MODERATE 4, LOW 23, INFORMATIONAL 3) match `case.json`. Round 3's record also has none. The new survivors in Table 2 are regression-guard gaps of F-25's class. F-9, which was the absence of the trust rule itself, was rated MODERATE, so a gap in the guard of that rule does not reach HIGH. The continuation stands. |
| Test plan golden (RU-9) | HOLDS | K-X1 baseline OK. Holmes, Moriarty and the front office each report 43 tests. |
| F-13 ACCEPTED on #387's disclosure | HOLDS for the added contradictions | The mutants are as listed. |

_Table 3. Results for each material reassurance in the draft._

### The line between FOLLOW_UP and REQUIRED in RU-4 (F-26, F-27)

**RU-4's stated line is defensible on its own terms. Its claim to be "consistent with round 3" fails, and the line is not applied completely.**

1. **The consistency claim fails.**
   - Round 3 classed two substituted contradictions as removals, not as the disclosed contradiction class:
     - `stop-after-first-event` ("keep listening until" became "stop listening after that first read");
     - `any-review-ends-window` ("Only the bot's review" became "Any review").
   - The evidence is round 3's E-5 ("replace criterion-named rule text and are carried by F-15") and F-15's mechanism ("removal or phrase-preserving inversion"). The current `case.json` still carries that F-15 text.
   - `coordinator-ignores-past-event`, which this round classes in F-26 as FOLLOW_UP, has the same structure as `stop-after-first-event`. It replaces the operative words of a criterion-named rule ("act at once") with contradicting words, while the asserted fragment ("has already happened on that head") survives.
   - F-26's statement that round 3 classed "the same substitutions" is half right:
     - `handoff-any-account` does correspond to round 3's `handoff-trust-widened`.
     - `help-failure-inverted` ("fails" became "succeeds") is not the same edit as round 3's `help-fail-falls-back-to-polling`, which inserted a polling fallback.
2. **Judged against #387 itself, as the records require**, the Test plan sentence ("catch removal of the rule, not addition of a contradicting one") does not decide in-place substitution. Either reading is tenable. The draft must state which reading it adopts and why. It must not rest that reading on a precedent that went the other way.
3. **The line is not applied completely.** RU-4 says that an edit which "replaces its words with no instruction (round 3's attach-ignores-state) is removal and must be caught". K-X1 and K-X3 show four edits of exactly that kind, each to a criterion-named rule, and each leaves the suite green both at the head and with R-11:
   - coordinator-notes-past-event (AC8);
   - help-check-dropped-condition (AC5);
   - coordinator-sees-handoff (AC3, the T03 acceptance rule);
   - local-checks-optional (AC2).

   On RU-4's own terms, each of these meets clause (a) of the adverse-consequence rule in the same way as F-25. So the path to READY that the draft states is incomplete.

   `handoff-post-optional` is weaker evidence. "don't wait" and "then report and exit" remain, but the instruction to post becomes optional, and it survives R-12 too. Whether it counts as a removal is for adjudication.
4. **F-27 as INFORMATIONAL FOLLOW_UP: HOLDS.** Its clauses ("stop there if the wait is already over", the per-event `gh pr checks` read, the subscription-access clause, "from its ledger") have no acceptance criterion that names them, so no consequence under clause (a) has been established.
5. **F-26 severity rationale: UNRESOLVED as written.** "needs a deliberate or careless edit, and review of the edit would see it" is a likelihood argument. The rationale should be restated on the impact if the edit is made. I judge that impact as bounded, at most MODERATE: T03 and the Trust gate still bind elsewhere, which is the basis on which F-9 was held MODERATE. So this does not affect the decision.

### Required repairs other than R-11

None is open. R-6, R-8 and R-10 have landed (VALIDATED), and the case records the history of each correctly. R-12 and R-13 are FOLLOW_UP.

- **R-12 validation: HOLDS, and it is now stronger.**
  - K-X2 ran the golden plan with R-11 and R-12 applied: 44 tests OK. This closes Watson's limit that `test_build_skill_release` was not run (W-P-3).
  - R-12 also kills three of the four new survivors. It does not kill handoff-post-optional.
  - New claims in the R-12 wording: none. Each phrase occurs in the head text (K-X2 baseline green).

### Probe dispositions

| ID | Disposition | Result |
| --- | --- | --- |
| P-8 | ARCHIVE | HOLDS. The RED runs are evidence, and each of their failures is an assertion on a phrase, not a setup error. |
| P-9 | MINIMIZE_THEN_PROMOTE | HOLDS. The oracle is criterion 8's text. VALIDATED by the front office and reproduced by K-X1 (control survives; R-11 kills it; golden passes). The origin omits Holmes's identical mutant `coordinator-listener-no-reconnect-read` (Holmes E9) (K-E-5). |
| P-10 | MINIMIZE_THEN_PROMOTE, "PROPOSED" | FAILS as recorded. R-12 says VALIDATED by mutation (Watson W-P-1), and K-X2 adds golden 44 OK. The probe row contradicts its own repair (K-E-4). Its scope depends on how K-E-1 and K-E-2 are adjudicated. |
| P-11 | ARCHIVE | HOLDS as a disposition. It does not name Holmes's E9 set (four added-contradiction mutants, and seven removal mutants that were killed) (K-E-5). |
| P-12 | ARCHIVE | HOLDS. The calibration exercises maintained assertions. The mutant names repeat round 3's names for edits adapted to a different base. The records require a new name when the patch differs (K-E-7). This is a records point only. |

_Table 4. Results for each probe disposition in the draft._

### Coverage matrix

- **Polling row:** NOT_EXERCISED at runtime, and visible as a coverage limit. A live `gh event listen` run was not authorized, and the coordinator's implementation is out of scope. HOLDS.
- **Repository conventions row:** its property is "criterion-named rules are guarded against removal", and its outcome lists only F-25, F-26 and F-27. That understates the gap; K-X1 to K-X3 show more (K-E-6).

### Merge-gate facts (RU-8, "FILLED AT ISSUE")

These are not relevant to a CHANGES_REQUIRED decision. They are recorded here so that the placeholder is filled from the saved reads.

- **Head and CI:** `pr-state-read2.json` (12:12:29Z) shows head 2730687, not a draft, and MERGEABLE. All ten required checks are COMPLETED SUCCESS. A superseded "Changelog section" run is CANCELLED alongside a SUCCESS run of the same check. CodeRabbit is NEUTRAL.
- **Review requests and threads:** there are no review requests. `pr-threads-read1.json` (12:00Z) shows 3 threads, all resolved and outdated.
- **reviewDecision:** CHANGES_REQUESTED, from CodeRabbit's standing reviews on 4d7c7d7 and 3c810cd. Neither saved read shows a bot review of 2730687.

## New claims in the repairs

- R-11: none.
- R-12: none.
- R-13: PROPOSED wording, and not on the path to READY. I did not execute it.
- R-13's F-28 sentence makes a claim about what the coordinator does when the head moves ("reports the new head to the user; it resumes no agent on a head the handoff did not name"). That is a new rule, and it would need its own check if it is promoted.

## Incomplete checks and their bearing on the decision

- I did not run handoff-post-optional's classification to a conclusion. It is an adjudication question, not a missing experiment.
- I did not sweep every clause of every criterion. Table 2 is a targeted sample of eight edits, so other unguarded clauses may exist.
  - This matters for the path to READY. Each of rounds 3 and 4 found one more unguarded clause after the previous check had validated a list of phrases.
  - I recommend that, before READY, the front office run a removal mutant (deletion, or replacement with no instruction) for every clause the eight criteria name. That is bounded work of about 20 to 30 edits, and it needs no new authority.
- I did not sample SUPPORTED claims, because cross-examination was not assigned.
- I did not run the Rust suite; it is unchanged, and CI reports it green.

## Exact draft decision

CHANGES_REQUIRED. Path to READY: F-25 (R-11). Batched follow-ups: F-10, F-16 to F-24, F-26 to F-30. The case's decision field is `CHANGES_REQUIRED`, and the case-input digest is f28586884200b8e0c6140a9aee9c016c8b68ece0c864eeeb5e3ea2dfddc6dfc5.

- **Decision: HOLDS.** F-25 is an established REQUIRED_REPAIR. There is no disqualifier and no open CRITICAL or HIGH finding, and the coverage limits are stated.
- **Path to READY: FAILS.** By RU-4's own line, the removals in Table 2 (AC8, AC5, AC3, AC2) are obligations of F-25's kind, and the path to READY does not name them. Completing R-11 alone would not make the case READY under its own rules.

## Recommendation

**Return for adjudication.** The front office must decide K-E-1 and K-E-2, and then recheck the path to READY.

The cheapest consistent resolution uses repairs that are already validated:

- Make R-12's phrases, or at least these four, part of THIS_CHANGE:
  - "acts at once if what the handoff waits for has already happened on that head";
  - "if `gh event listen --help` fails, or the account has no access to event subscriptions";
  - "the coordinator accepts a handoff only from the worker's own account";
  - "Run the repository's required checks locally before each push".
- Name them, together with R-11, in the path to READY.
- Run the clause sweep described under "Incomplete checks".

## Proposed errata

- **K-E-1 (RU-4).** Remove "consistent with round 3", and record that round 3 (E-5, F-15) classed `stop-after-first-event` and `any-review-ends-window`, both substituted contradictions of criterion-named rule text, as removals. Then do one of two things:
  - (a) adopt round 3's line. The criterion-named members of F-26 (`coordinator-ignores-past-event`, `help-failure-inverted`, and arguably `watch-commands-prescribed`) then become REQUIRED_REPAIR.
  - (b) keep the narrower line, stated as a reading of #387's Test plan sentence and not of the precedent.

  Correct F-26's `decision_relevance` sentence about "the same substitutions" as set out under "The line between FOLLOW_UP and REQUIRED" above.
- **K-E-2 (new finding; the front office allocates its ID).**
  - Mechanism: four criterion-named rules can be replaced by no instruction with the suite green at the head and with R-11:
    - AC8 "acts at once";
    - AC5, the `--help`-failure condition;
    - AC3, "accepts a handoff only from";
    - AC2, "Run … locally".
  - A fifth case, AC3's "Post", is weaker and should be adjudicated.
  - Status: CONFIRMED. Basis: EXECUTED (K-X1, K-X3).
  - Severity: LOW, the same class as F-25. For the T03 clause the front office may weigh MODERATE, because F-9 was MODERATE; either rating is below HIGH.
  - Disposition: REQUIRED_REPAIR on RU-4's line, under clause (a) of the adverse-consequence rule.
  - Repair: R-12's matching phrases, to be made part of THIS_CHANGE. They are VALIDATED by K-X2: each mutant fails on its phrase, and the golden plan passes with 44 tests.
- **K-E-3 (F-26).** Restate the severity rationale on the impact if the edit is made, not on likelihood.
- **K-E-4 (P-10).** Change "PROPOSED" to VALIDATED by mutation (Watson W-P-1), with golden 44 OK (checker K-X2). Its scope follows K-E-1 and K-E-2.
- **K-E-5 (P-9, P-11).** Add Holmes's E9 `coordinator-listener-no-reconnect-read` to P-9's origin. Add Holmes's E9 contradiction mutants and his killed removal mutants to P-11.
- **K-E-6 (coverage matrix, Repository conventions row).** Add K-X1 to K-X3 and the K-E-2 survivors to the row's outcome.
- **K-E-7 (mutant names).** The calibration at P-12 and Moriarty's round-4 `handoff-copied-to-issue` reuse round-3 names for different patches. Under the records' mutant naming rule they need new names, for example with a `-r4` suffix. This has no effect on the decision.
- **K-E-8 (F-25 severity rationale).** Base LOW on the bounded consequence: the bound clause survives the mutant, so the work idles only until the bound and is then reported. Do not base it on "no present defect".

Every material change made after this check needs a recheck.
