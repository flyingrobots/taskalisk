# Watson recall: BS-2026-12-07-taskalisk-pr-281-r6

- Case: BS-2026-12-07-taskalisk-pr-281-r6, round 6, head 614ed9fb7bd53f1e47adf187060e27913d923878.
- Phase: Watson recall. Same context as the first deposition (a continuation), so I am its original author.
- The first deposition is frozen and unchanged: `evidence/watson/WATSON_FIRST.md`, sha256 `c1b62e6036dfd3b50e6ee69e2a2ffee363787c8c0715ce1b5719dc4b99aa846c`, checked before this recall. One correction to it appears as erratum W-E-1 below; the original stays as written.
- Written 2026-12-07 (UTC).

## Exposure and what I read and ran

- Read since the first deposition: `evidence/blind_pass/BLIND_PASS.md` and `mutants.json`; from `papers/FINDINGS_PROVISIONAL.md`, F-28 to F-38; from `papers/CASE_FILE.md`, the reckoning, RU-17 to RU-22, path to READY, batched follow-ups, probe triage, and the repair records R-12 to R-18; E-13 in `papers/ERRATA.md`; from `evidence/front_office/`, `fo-mutants/results.json`, `scripts/fo_mutants.py`, `replay/results.json` and the five re-applied replay outputs, the replay and fo-mutant sections of `COMMANDS.md`, and the tail of `red-742e8ab.txt`.
- Not read: other parts of the case file (F-1 to F-27 in full, the coverage matrix), other front-office files, earlier case directories, the evidence branch, and the pull request's comments, threads, body and CI state.
- Executed: scratch validation of the proposed repairs only. The scratch copy is `evidence/watson/recall/copy/`, made with `git -C subject archive 614ed9f | tar -x`, then `git init` and one commit with no hooks and no hook-skipping option (scratch commit `20354616afb2e0af26af24e8d99e3c35dc1ab3b1`).
  - Python 3.9.6 and 3.13.15, with `PYTHONDONTWRITEBYTECODE=1` and `-I`.
  - No network and no `gh` calls.
  - The scripts restore both files after every run; `git status --short` in the copy was empty after each run.
  - The subject worktree was not touched.

## Positions on the provisional adjudication

| Finding | Provisional | My view | Reason |
| --- | --- | --- | --- |
| F-32 | LOW, CONFIRMED, FOLLOW_UP | **Agree: FOLLOW_UP.** | Criterion 9 says "reposts the handoff and exits", and those words are asserted. The two "wait" and "poll" survivors add words after "exit". That is the addition class #387's Test plan discloses ("a later edit reintroducing a watch command"; "not addition of a contradicting one"). The third survivor drops "without waiting", which are not the criterion's words. Under E-13 none of them removes or replaces a criterion-named operative word. No audience takes a wrong action at this head. Precision note: the record says the survivors "add words after it", but `fo-drop-without-waiting` removes words; the following clause, "or words no criterion names", covers it. The repair is cheap and validated (W-R-1a), so I recommend the author take it, but it is not an obligation. |
| F-33 | MODERATE, HYPOTHESIS, FOLLOW_UP | **Agree on severity, status and FOLLOW_UP. The record's decision relevance needs one correction.** | The record says there is "No identified trigger at this head". There is a candidate trigger that needs no coordinator defect; see W-E-1. A worker waiting on the review bot is resumed after the bot window ends with no bot review, which is a correct resume under L137. It then reads the reviews, finds no bot review, and judges "still open", because nothing tells it that the window's end closes its wait. So it reposts. The coordinator attaches to the new handoff, finds the window already ended, and "acts at once" (L134-L135). The fresh bound never fires. A second candidate is a head on which every workflow is skipped, which gives zero checks for ever (F-34's persistent case). Both rest on how an agent judges its wait (F-36), so the trigger stays a HYPOTHESIS. No acceptance criterion requires an aggregate coordinated bound: criterion 8 says "are bounded", and each listener is. So the uncertainty does not bear on the scoped decision, and FOLLOW_UP rather than INVESTIGATE stands. Prevalence should read "UNKNOWN; candidate triggers identified (bot-window end without a bot review; zero checks on a skipped head)". |
| F-34 | LOW (lowered from MODERATE), HYPOTHESIS, FOLLOW_UP | **Agree with LOW.** | Taken alone, the triggered harm is an early resume, or an early undraft and bot window on a head whose checks have not run. The merge gate re-reads CI when it merges, and AGENTS.md treats "no CI" as something to report, not as green. The worse consequence, a repeating resume, belongs to F-33 and is rated there, so it should not be counted twice here. |
| R-17 | disposition INVESTIGATE | **Change to FOLLOW_UP.** | A repair's disposition follows its finding's (records: "Dispositions are the finding dispositions above"), and F-34 is FOLLOW_UP. Observing `gh pr checks` on a head with no checks is the first step of a follow-up. It is not a decision obligation, and leaving the label INVESTIGATE could make a reader think the decision waits on it. |
| F-35 | INFORMATIONAL, FOLLOW_UP | Agree. | No adverse consequence, so it cannot be required. |
| F-36 | LOW, HYPOTHESIS, FOLLOW_UP | Agree, with a cross-reference. | F-36 is the enabling condition for F-33's first candidate trigger. The record should link them, so that the two are repaired together (W-R-1). |
| F-37 | LOW, CONFIRMED, FOLLOW_UP | Agree. | Converges after one extra round through the repost rule (M-A-6). |
| F-38 | LOW, HYPOTHESIS, FOLLOW_UP | Agree. | The general no-polling rule (L120) still binds a fresh agent. |
| F-28, F-29 (R-13) | LOW, FOLLOW_UP | Agree; still open. | The round-6 text does not address a head that moves. R-13's F-28 wording, "resumes no agent on a head the handoff did not name", does not conflict with W-R-1 below. |

_Table 1. Watson's positions on the provisional round-6 dispositions._

No finding meets the adverse-consequence rule for REQUIRED_REPAIR. None is CRITICAL or HIGH. I see no decision obligation from these findings that would withhold a READY decision for the Baker Street part of the gate. The repository's merge-gate facts (threads, review requests and CI at 614ed9f) are outside what I read.

## Erratum to my first deposition

**W-E-1** (2026-12-07, recall)

- **Original** (WATSON_FIRST.md, W-O-1): "INFORMATIONAL. It needs a coordinator defect to occur."
- **Correction:** the resume, repost, resume cycle can also occur with a coordinator that follows the text exactly. The worker waits on the review bot. The window ends without a bot review, and the coordinator resumes the worker correctly. The worker judges its wait still open because no bot review exists, so it reposts. The coordinator finds the window over, acts at once, and resumes it again. That case enables an unbounded cycle; the impact is F-33's (MODERATE on impact if triggered). Its trigger is a worker's judgement that the text does not preclude (F-36).
- **Reason:** in the first deposition I judged the worker's reading "mostly clear" and did not consider the bot-wait case after the window ends.
- **Evidence:** SKILL.md L133-L139 and L157-L164 @614ed9f.
- **Affected decisions:** none. It strengthens F-33's prevalence note, not its disposition.

## Repair menu

The menu is ordered by impact and decision necessity, then by yield per effort. Every repair below has disposition FOLLOW_UP and scope FOLLOW_UP. Scope is not authorization. The author may fold R-15 and R-16 into this pull request; nothing in the rules requires it.

### W-R-1 (maps to R-16 and R-15, as one edit): bound the coordinated cycle and define the worker's judgement

| Field | Value |
| --- | --- |
| Findings | F-33 (MODERATE), F-37, F-36, F-38, F-32 |
| Type | DOC and TEST |
| Audience | Coordinators (aggregate bound, waits on both CI and the bot). Coordinated workers and fresh agents (how to judge "still open"; a window that has ended closes a wait on the bot). Maintainers (the assertions). |
| Rationale | F-33's candidate trigger exists because the worker's "still open" and the coordinator's "has happened" are not stated as one condition. The edit makes them one condition, ends a bot wait at the end of the window, covers a handoff that waits on both, and bounds the reposts. It closes F-33's trigger and its loop, F-36, F-37 and F-38. The new assertion also kills F-32's survivors. |
| Effort | About 15 minutes. Assumes no other test asserts the replaced sentence; the golden run confirms it. |
| Dependencies | None. Compatible with R-13's F-28 part. |
| Disposition / scope | FOLLOW_UP / FOLLOW_UP |

_Table 2. W-R-1, the combined skill and test edit for F-33, F-36, F-37, F-38 and F-32._

**Concrete edit to SKILL.md.** Replace L138 from "If you are resumed" through L139 with the following. The full diff is in `evidence/watson/recall/proposed/r15-r16.diff`, sha256 `bc7dc75813648ad162048a10572fd55eabcfc97edf6f4ff7896b741be0e19ba2`.

> A handoff that waits on both CI and the review bot is resumed only when both have happened. A reposted handoff for the same head keeps the first handoff's bound, and a second repost for the same head is reported to the user, not resumed. When you are resumed, or started fresh from the ledger, read the head's checks and reviews once and judge your wait by the same condition; a wait on the review bot is over once the bot window has ended, even if the bot has not reviewed. If your wait is still open, repost the handoff and exit without waiting.

**Concrete edit to the test.** In `test_resume_matches_what_the_handoff_waits_for`, replace the third phrase with these six:

- "If your wait is still open, repost the handoff and exit without waiting."
- "A handoff that waits on both CI and the review bot is resumed only when both have happened."
- "keeps the first handoff's bound"
- "second repost for the same head is reported to the user, not resumed."
- "or started fresh from the ledger, read the head's checks and reviews once"
- "a wait on the review bot is over once the bot window has ended, even if the bot has not reviewed."

**New claims in the replacement text, checked against the head:**

- "the bot window has ended, even if the bot has not reviewed" ends a bot wait. This is consistent with L162-L163: "If nothing arrives, log the timeout ... and continue".
- "read ... once" is one read, not the scheduled re-query that L120-L121 forbids.
- "keeps the first handoff's bound" inherits the bound's unstated length, which predates round 6.
- "a second repost ... is reported to the user" is a new report to the user. It can fire on a short zero-check race (F-34), and I judge that an acceptable cost.
- None of these contradicts criteria 3 or 7 to 9. Criterion 9's rule, "reposts the handoff and exits", remains in the text.

**Acceptance.**

1. The golden plan passes on Python 3.9 and 3.13.
2. Every mutant below fails `test_resume_matches_what_the_handoff_waits_for`.
3. The head's test, run against the proposed text, fails. This control shows that the test must change with the text.
4. A fresh reader check of the paragraph, done by a coordinator and a worker reader.

**Validation: VALIDATED by mutation in scratch, not integrated** (`evidence/watson/recall/validate_r15_r16_v3.py`, sha256 `2f89ed9c90a04e3af1d49b4024490b129e8b8d790b61edb69d3b309724d9f59d`; results `out3/results.json` and `out3-py313/results.json`, both sha256 `174ed9d3827c92816f2d50286dae7812cd686838aa2927057548308d36b6cb5e`).

- The golden plan passes: 47 tests OK on both versions.
- The control fails as expected.
- All 13 mutants fail, each on `test_resume_matches_what_the_handoff_waits_for`. Three are the front office's survivors, rebuilt on the new text: wait, poll, and drop "without waiting". The other ten are: drop the both-wait sentence; both-wait becomes "either"; drop the aggregate bound; repost "gets a fresh bound"; second repost "resumed again"; drop the fresh agent; drop "read ... once"; drop the window-end clause; and "only after the bot has reviewed".
- Limits: phrase-level mutants only, and a negation inserted before a phrase still survives (F-13/F-31 class). The reader check is not done, and RED is by deliberate mutation only.

### W-R-1a (R-15 minimal; use this only if W-R-1 is not taken): the assertion alone

| Field | Value |
| --- | --- |
| Findings | F-32 |
| Type | TEST |
| Audience | Maintainers who rely on criterion 9's named test |
| Edit | Extend the third phrase to "If you are resumed while your wait is still open, repost the handoff and exit without waiting." No skill change. |
| Effort | About 2 minutes |
| Acceptance | The golden plan passes; the three fo-mutants fail. |
| Validation | VALIDATED in scratch (`recall/validate_r15_min.py`, sha256 `70788ae888dacbda2e800ebb7d602650e56ca0649938cf4027311d9bcaab1c32`; `out-min/results.json`, sha256 `10c43114bb6dd1f6bfff7de07ae8f072f36ec27b258896aca0d2d081386b94ff`). Golden OK on Python 3.9.6; `fo-resumed-worker-waits`, `fo-resumed-worker-polls` and `fo-drop-without-waiting` each fail one test. Not integrated. |
| Disposition / scope | FOLLOW_UP / FOLLOW_UP |

_Table 3. W-R-1a, the test-only fallback for F-32._

### W-R-2 (R-17): establish the zero-check behaviour, then guard the predicate

| Field | Value |
| --- | --- |
| Findings | F-34; also feeds F-33's second candidate trigger |
| Type | DOC (and TEST if the text changes) |
| Audience | Coordinators and solo agents reading "all the head's checks have completed"; maintainers |
| Edit | (1) Without any subscription, record what `gh pr checks` prints and its exit status on a head with no check suites, and on a head whose workflows were all skipped. (2) If the vacuous reading holds, add to the CI predicate: "at least one check has registered on the head, or the repository has no CI for it (say so)". Add a phrase assertion and a mutant that removes the clause. |
| Effort | About 30 minutes, including the observation |
| Dependencies | W-R-1's second-repost rule already limits the loop that F-34 feeds. |
| Disposition / scope | **FOLLOW_UP** (not INVESTIGATE) / FOLLOW_UP |
| Validation | PROPOSED |

_Table 4. W-R-2 (R-17), the zero-check predicate._

### W-R-3 (R-13, the parts still open): a moved head and a coordinator that cannot listen

These parts are unchanged from round 4's recorded wording; see the R-13 record. They are still FOLLOW_UP, PROPOSED. After W-R-1 the F-28 sentence still fits: "it resumes no agent on a head the handoff did not name". W-R-1's limit on reposts applies to "the same head", so a moved head goes to R-13's report-to-user path, not to the repost path.

### W-R-4 (R-18): a pointer from Coordinator rules

F-35 is INFORMATIONAL, so this pointer is FOLLOW_UP and optional. Edit: add one bullet under "Coordinator rules": "Handoffs: accept, listen, resume and bound as 'Review and merge gate' describes; log the bot window's timeout when the worker has exited." Validation: PROPOSED. After W-R-1, the pointer covers more coordinator duties, so its yield rises a little.

### R-14

Closed: integrated at 614ed9f and verified. Nothing to do.

## Audiences: who has something to do

| Audience | Anything to do before merge? | After merge (follow-ups) |
| --- | --- | --- |
| Coordinated worker | No. The text at 614ed9f is correct when read carefully. | W-R-1 defines how to judge "still open" and ends a bot wait at the end of the window. |
| Fresh agent from the ledger | No | W-R-1 names it. |
| Coordinator | No | W-R-1 (both-wait, aggregate bound), W-R-3, W-R-4 |
| Solo agent | No. Nothing in round 6 changed for it. | W-R-2 (zero checks) |
| Maintainer | No. Criterion 9's test exists and catches removal. | W-R-1 or W-R-1a for the assertion gap; W-R-2. |
| User who asked for the work | No | Under W-R-1, receives a report on a second repost for the same head. |

_Table 5. What each audience has to do before and after the merge._

The pull request body and its `## Changelog` section are unexamined, because the case did not let me read the pull request. I cannot say whether they need anything.

## Probe triage

| ID | Origin | Intended contract | Disposition | Rationale and validation |
| --- | --- | --- | --- | --- |
| W-P-1 | Blind pass `mutants.py`: six killed (`resume-on-any-completion`, `swap-resume-wait-kinds`, `drop-repost-rule`, `bot-wait-on-any-head`, `bot-wait-drops-window-end`, `ci-wait-on-first-check`) | Criterion 9's conditions | ARCHIVE | The maintained test already expresses these. The mutants are calibration evidence, each killed for the expected assertion. Their `patch_sha256` hashes `json.dumps([old,new])`, not a patch file, so they are not runner-form records. |
| W-P-2 | Blind-pass survivors `resumed-worker-waits` and `resumed-worker-polls`; front office `fo-resumed-worker-waits`, `fo-resumed-worker-polls`, `fo-drop-without-waiting` | Criterion 9: a resumed worker exits without waiting | MINIMIZE_THEN_PROMOTE into `test_resume_matches_what_the_handoff_waits_for` (W-R-1 or W-R-1a), FOLLOW_UP scope | The oracle follows from the contract, not the implementation: the words "exit without waiting" must stay. VALIDATED in scratch: each fails once the assertion is extended, and passes at the head as a control (front-office results). Not integrated. This changes P-15's survivors part from ARCHIVE; its killed part stays ARCHIVE (W-P-1). |
| W-P-3 | Blind pass `resume-negated-prefix` | The disclosed limit (F-13, F-31) | ARCHIVE | A control. It survives, as the test comment and #387 say. Promoting it would need negation-aware assertions, which #387 excludes. |
| W-P-4 | Front-office replay of round 4's 55 mutants at 614ed9f (P-16) | Criteria 1 to 8 regression | ARCHIVE | Regression evidence. Record-precision note: `replay/results.json` records 50 KILLED and 5 APPLY_FAILED. The "55 of 55 fail" figure rests on the five re-applied outputs named in `COMMANDS.md`. Four were applied with `git apply -C1`: the same bytes with less context, each failing on `test_rules_keep_their_polarity` or `test_every_listener_misses_nothing`. One, `coordinator-bound-unreported`, was re-expressed as a text replacement, which is a different patch. Under the mutant-naming rule that one needs its own name (the `.rebased` suffix on the output, carried into a results record), and `results.json` should record all five. No effect on any finding. |
| W-P-5 | Watson's validation runs: `recall/validate_r15_r16_v2.py`/`out2` (an earlier wording), `validate_r15_r16_v3.py`/`out3` and `out3-py313` (the proposed wording), `validate_r15_min.py`/`out-min` | W-R-1 and W-R-1a calibration | ARCHIVE | Calibration of proposals, not maintained tests. |
| W-P-6 | Faulty and setup runs: `recall/validate_r15_r16.py` with `out-run1-faulty`; `out3-aborted-setup`; an aborted first `out2-py313` attempt | none | ARCHIVE (faulty) | run1: the proposed phrases contained newlines, but `section()` collapses whitespace, so the golden run failed (3 failures). Its mutant results are invalid and establish nothing; they were corrected in v2. out3-aborted-setup: an assertion on a mutant's anchor stopped the run before it finished; files were restored. The first `out2-py313` attempt failed because its output directory was missing (setup failure; files restored), then re-ran. None of these is a product result. |

_Table 6. Probe triage for the blind pass's mutants, the front office's fo-mutants, the 55-mutant replay and Watson's own runs._

## Limits

- One context wrote both the first deposition and this recall. The recall is anchored on the first deposition and on the provisional record.
- The mutants are phrase-level only. No reader check of the proposed wording has been done.
- I made no GitHub observation, so the zero-check behaviour (W-R-2) is unobserved.
- I did not read the pull request body, threads or CI. Changelog and merge-gate facts are outside this recall.
- Scratch isolation is a directory, not a sandbox. The tests were inspected first: they read files and run `git rev-parse HEAD`.
