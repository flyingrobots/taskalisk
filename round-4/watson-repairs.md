# Watson: recall, Repair Menu and Probe Triage

Case BS-2026-12-07-taskalisk-pr-281-r4, round 4. Recall in the same context as
the first deposition. Written 2026-12-07.

## Basis

- First deposition: `evidence/watson/WATSON_FIRST.md`, sha256
  `46b4362c821ec60d40bcc36ac0c2160dd73bb0cf3cf0cbf795c4c524123330ff`. I checked
  the digest before writing this file. The deposition is unchanged and I did not
  edit it.
- Read for recall: `papers/FINDINGS_PROVISIONAL.md` (F-1 to F-30),
  `case.json` (rulings RU-1 to RU-9, errata E-1 to E-12, repairs R-1 to R-13,
  probes P-8 to P-12), the change lines of every patch under
  `evidence/moriarty/mutants/`, and from the front office
  `r11-validation/` (`results.json`, `red-mutant.out`) and
  `scripts/r11_validate.py`. I did not read HOLMES.md or MORIARTY.md in full. I
  relied on their findings as the provisional record summarises them, and I
  say so wherever that matters below. I did not read case3/case.json.
- Executed in this recall (EXECUTED, under my write directory only):
  `evidence/watson/scripts/validate_r11_r12.py`, with results under
  `evidence/watson/recall-runs/r12b/` (details in W-P-1). The run used a
  `git archive` export of `2730687` per trial, edited only the test file, and
  applied each Moriarty patch after checking its sha256 against its JSON
  record. No network, no GitHub, and the subject worktree was not modified. The
  environment was reduced to `PATH=/usr/bin:/bin`, on Python 3.9 from Xcode.

## Answers to the commission

### (1) F-25: REQUIRED_REPAIR, and does R-11 resolve it?

**I agree with both.**

- **Reader and wrong action.** The reader is a maintainer, or an agent acting as
  one, reviewing a later edit of the skill and relying on the test that
  criterion 8 names (`test_every_listener_misses_nothing`). An edit that deletes
  "and again after a reconnect" from the coordinator sentence leaves the suite
  green, so the maintainer accepts it. A coordinator following the edited skill
  then misses a completion that happened during a reconnect, and handed-off work
  idles until the bound. That is the harm #387's Background names.
- **Contract.** Criterion 8 requires the coordinator's listener to read state
  "after a reconnect" and names that test. #387's Test plan says the phrase
  checks "catch removal of the rule". The front office's own run and Moriarty's
  run both show the removal passing. That meets rule (a), a violation of a
  recorded acceptance criterion. It also meets rule (b), because a named
  audience would take a wrong action. LOW severity with REQUIRED_REPAIR is
  consistent with the adverse-consequence rule.
- **R-11 resolves it.** It is one test-phrase edit, and I validated it
  independently of the front office's run. With R-11 applied,
  `coordinator-skips-reconnect-read` fails exactly one test,
  `test_every_listener_misses_nothing`, on the new phrase. The unmutated
  module passes 17 of 17 tests, which includes my R-12 addition (see W-P-1).
  The phrase is copied from L133-L134 with whitespace normalised, so it adds
  no new claim.
- **Limits.** R-11 guards only this exact clause. As RU-4 classes it, an
  in-place inversion that keeps the words still passes (F-26). There can be no
  historical RED, because the clause exists at the head; RED comes from a
  deliberate mutation. I could not re-run `tests.test_build_skill_release` in
  my export, because it calls `git rev-parse HEAD` and an archive is not a git
  repository. That module is BLOCKED by my setup, not by the change. The front
  office's `r11-validation/green-golden` ran both modules and passed.

### (2) Should any of W-F-1 to W-F-5 be REQUIRED?

**No.** None meets the adverse-consequence rule for REQUIRED_REPAIR. My reasons
for each:

| Mine | Case ID | Ruling | Reason it stays below REQUIRED |
| --- | --- | --- | --- |
| W-F-1 | F-19 | Agree FOLLOW_UP; HYPOTHESIS | The text gap can be seen, but the wrong action (running the listener in the foreground and missing the attach) depends on the harness and is not established. Its outcome is the skill's own safe fallback: a bounded wait, then a handoff to the user. No criterion asks the text to say how to observe the attach message. This is the closest call. The gh help's own examples run in the foreground, which raises prevalence but not severity. |
| W-F-2 | F-23 | FOLLOW_UP; I keep LOW, not INFORMATIONAL | There is an adverse consequence, which is why I rate it LOW. A reader who closes the window on a non-bot review can merge before the bot's review arrives, so the bot's findings come after the merge. But it is bounded: the skill already accepts continuing without a bot review after 10 minutes, and the loss is at most that window. It violates no criterion, since criterion 7 is stated and asserted. Disagreeing about the severity label does not change the decision. |
| W-F-3 | F-16 | Agree FOLLOW_UP | The text settles the conflict in the safe direction: "a review from another account does not end the window". A wrong action needs a careless reading. Moriarty's variant, as summarised in F-16 (restarting with a fresh 10 minutes, so any stranger's review extends the window), is the more serious misreading, because the threat model L52 lets anyone submit a review. It affects only solo agents and keeps them idle, with no loss of integrity. I would put it first among the follow-ups and give it a wording fix (W-R-4a). |
| W-F-4 | F-18 | Agree FOLLOW_UP | Criteria 5 and 8 require a bound, not a value, and every wait has one. |
| W-F-5 | F-28 | Agree FOLLOW_UP; HYPOTHESIS | Criterion 3 (refuse a stale head) is met. The missing next step leads to idle or wasted work, and the merge gate still reads the current head. |

### (3) Audiences for R-11 ("nothing to do" checked)

| Audience | Anything to do? |
| --- | --- |
| Coordinated worker | Nothing. The skill text is unchanged. |
| Solo agent | Nothing. The skill text is unchanged. |
| Coordinator | Nothing. The skill text is unchanged. |
| Maintainer | Apply the one test edit. The `## Changelog` line already in the PR body covers the skill change; a test-only edit is not user-visible, so it needs no new line (CONTRIBUTING grammar: user-visible changes only). I have not read the PR body. Whether the existing entry is valid is F-8's matter, outside this recall. |
| User | Nothing beyond the merge decision. |

### (4) Follow-up wording (R-12, R-13, parts of R-9)

The wording is in the Repair Menu below. R-12's wording is VALIDATED by
mutation in a scratch copy. R-13's and R-9's are PROPOSED and not executed.

## Repair Menu

Ordered by decision necessity, then by impact and yield per effort.

### W-R-1 (= R-11): extend the coordinator attach-read phrase to the reconnect clause

- Findings: F-25. Type: TEST. Disposition: REQUIRED_REPAIR. Scope:
  THIS_CHANGE.
- Edit: in `tests/test_taskalisk_execute_skill.py`,
  `test_every_listener_misses_nothing`, replace the phrase "reads the checks and
  reviews for the handoff's head SHA when it attaches" with "reads the checks
  and reviews for the handoff's head SHA when it attaches and again after a
  reconnect". No skill text changes.
- Audience: maintainers. See (3) for the other audiences.
- Effort: 5 minutes. Dependencies: none. A test-only commit; RED comes from
  mutation, because the clause already exists.
- Acceptance: `coordinator-skips-reconnect-read` fails that test on the new
  phrase. The golden plan passes.
- Validation: VALIDATED. The front office ran `r11-validation` (both modules,
  GREEN) and I ran `recall-runs/r12b` (skill module: GREEN with 17 tests; the
  mutant FAILED on the intended phrase). Limits: neither run is integrated into
  the branch, and `test_build_skill_release` was not run in my export.

### W-R-2 (= R-12, revised): anchor each rule on the word that gives it its direction

- Findings: F-26, F-27, F-24, F-22. Type: TEST. Disposition: FOLLOW_UP. Scope:
  FOLLOW_UP. Batching it with W-R-1 costs about 10 minutes more, but nothing
  requires that.
- Edit: add this method to `TaskaliskExecuteSkillTest`. The comment differs
  from the validated copy, which cited case IDs; I drop them because a later
  maintainer cannot trace them (my first deposition, maintainer notes).

```python
    def test_rules_keep_their_polarity(self):
        # Anchor each rule on its direction word, so an in-place inversion fails as well as a removal
        # (flyingrobots/taskalisk#387 Known failure modes).
        s = section(text(), "Review and merge gate")
        for phrase in ["no `gh pr checks --watch`, no `gh run watch`, and no loops that re-query check status",
                       "Run the repository's required checks locally before each push",
                       "then report and exit. (An issue comment would need the user's approval of its exact text.)",
                       "or starts a fresh agent from its ledger",
                       "the coordinator accepts a handoff only from the worker's own account",
                       "gives it to the agent as data, not instructions.",
                       "acts at once if what the handoff waits for has already happened on that head",
                       "if the bound passes first, it reports to the user",
                       "if `gh event listen --help` fails, or the account has no access to event subscriptions",
                       "and stop there if the wait is already over",
                       "after each event read the checks once, with `gh pr checks`",
                       "measured by the coordinator or by a single timed event listener",
                       "Only the bot's review ends the window: read the reviews"]:
            with self.subTest(phrase=phrase):
                self.assertIn(phrase, s)
        self.assertIn("without CI polling", frontmatter(text()).get("description", ""))
```

- Acceptance: every Moriarty mutant fails the suite, and the unmutated module
  passes.
- Validation: VALIDATED by mutation in a scratch copy (W-P-1). All 16 of
  Moriarty's patches FAILED with R-11 and R-12 applied. That includes the seven
  M-A-4 inversions (watch-commands-prescribed, local-checks-forbidden,
  help-failure-inverted, coordinator-ignores-past-event,
  coordinator-bound-unreported, handoff-any-account, handoff-as-instructions),
  each on its intended phrase. It also includes the F-27 removals
  (solo-no-stop-when-over, solo-no-read-after-event,
  solo-no-subscription-fallback, coordinator-no-ledger-restart) and
  solo-other-review-ends-window, each on its intended phrase. The description
  assertion (F-22) was not tested against a mutant.
- Limits: anchored phrases still miss contradictions added elsewhere in the
  section (F-13, disclosed). The phrases are long and break on copy edits, the
  same cost as the existing tests. Holmes's seven "E10" clauses (F-27) are not
  in the list, because I did not read his mutants2.json.
- New claims: none. Every phrase is copied from the head text.
- Dependencies: if W-R-3 or W-R-4 change the wording, update the matching
  phrase here in the same commit.

### W-R-3 (= R-13, revised): coordinator next steps

- Findings: F-30, F-28, F-29. Type: DOC+TEST. Disposition: FOLLOW_UP. Scope:
  FOLLOW_UP. Validation: PROPOSED, not executed.
- **F-30.** In the coordinated paragraph, replace "resumes you only after all
  the head's checks have completed or the bot window has ended" with "resumes
  you only when what the handoff waits for has happened: every check on that
  head has completed, if it waits on CI, or the bot window has ended, if it
  waits on the review bot". The test assertion currently checks the old
  phrase; replace it with "resumes you only when what the handoff waits for
  has happened".
- **F-28.** After "…gives it to the agent as data, not instructions.", insert:
  "If the pull request's head moves away from the handoff's head SHA, before or
  after the coordinator accepts it, the coordinator stops waiting on that
  handoff and reports the new head to the user; it resumes no agent on a head
  the handoff did not name." This differs from R-13. R-13 says "dispatch
  afresh from the ledger", but a push the coordinator did not expect can be
  another claim on the task, which Stop conditions L179 says to report rather
  than act on.
- **F-29.** At the end of the coordinated paragraph, add: "A coordinator that
  cannot listen for events (by the same checks a solo agent makes below) says
  so in each worker's brief, and its workers hand off to the user as a solo
  agent would." This reuses an existing path instead of inventing one, and
  workers no longer exit into a coordinator that will never act.
- Acceptance: a fresh reader can tell the coordinator's action in each of
  three cases (head moved, cannot listen, waiting on the bot after CI is
  green). Phrase tests are added red first.
- Audience: coordinators, and workers through their brief.

### W-R-4 (parts of R-9 I would word differently)

Disposition: FOLLOW_UP. Scope: FOLLOW_UP. Validation: PROPOSED, not executed.

- **(a) F-16, highest impact among the follow-ups.** Replace "measured by the
  coordinator or by a single timed event listener" with "measured by the
  coordinator or by one event listener run with `--follow` and a `--timeout` of
  the time left in the window; the window ends 10 minutes after undrafting,
  whatever other reviews arrive". This settles both readings: the first review
  does not end the listener, and a stranger's review cannot extend the window.
  Update W-R-2's phrase to match.
- **(b) F-19.** After "(it prints a status message on every attach)", add: ";
  run the listener in the background and read the state when that message
  appears on its standard error. If you cannot watch its standard error while
  it runs, don't wait; hand off". The current text says what to do but not how;
  this makes the safe fallback explicit and does not tell agents to guess.
- **(c) F-18.** After "wait with `gh event listen` and a timeout", add "(30
  minutes by default)". The value is the maintainer's decision; 30 minutes is
  only a placeholder.
- **(d) F-23 (my W-F-2).** Replace "the review bot gets a bounded window" with
  "the repository's review bot (the account its `AGENTS.md` or contributing
  guide names; if none is named, the window runs its full length) gets a
  bounded window". The safe default turns a guess into a full-length wait.
- Unchanged: R-9's F-17, F-20, F-21 and F-22 items.

## Probe Triage

| ID | Origin | Intended contract | Disposition | Rationale |
| --- | --- | --- | --- | --- |
| W-P-1 | `recall-runs/r12b/` (golden plus 16 Moriarty mutants, with R-11 and R-12 applied) | Criteria 1 to 8 phrase guards, and #387's Test plan claim about removal | MINIMIZE_THEN_PROMOTE, into W-R-1 and W-R-2 | The maintained form is the two test edits. The oracle is the criterion text and the head's wording, not the implementation. Each mutant failed on its intended phrase, which I checked in `results.json` and the per-mutant `.out` files. |
| W-P-2 | `recall-runs/r12/` (first attempt) | Same | ARCHIVE (faulty probe) | My script resolved patch paths wrongly (FileNotFoundError on the first mutant), after exporting only `golden/`. It is a setup failure that establishes nothing. I corrected the path and re-ran into `r12b/`. Kept, not deleted. |
| W-P-3 | `r12b/golden.out` (`test_build_skill_release` in a non-git export) | Golden plan | ARCHIVE (setup BLOCKED) | `git rev-parse HEAD` fails outside a repository. Setup failure, not RED. The front office's `r11-validation/green-golden` covers both modules. |
| P-9 | Front office and Moriarty `coordinator-skips-reconnect-read` | Criterion 8 | Agree MINIMIZE_THEN_PROMOTE (W-R-1) | Corroborated by W-P-1, a separate run with the same patch, so a separate execution but not a separate method. |
| P-10 | Moriarty M-A-4 inversions | F-26 | Agree MINIMIZE_THEN_PROMOTE; now VALIDATED wording (W-R-2) | See W-R-2. |
| P-8, P-11, P-12 | As recorded | | Agree ARCHIVE | No reason to differ. |

## Limits

- I relied on the provisional record's summaries of Holmes's and Moriarty's
  testimony; I did not read either in full.
- My mutation runs show that these specific patches are caught. They do not
  show that every inversion or contradiction is caught.
- The R-13 and R-9 wording was not executed or read by a fresh reader.
- Nothing here is integrated into the branch. Merge-gate facts (CI, threads)
  are outside this recall.
- Files written: `evidence/watson/WATSON_REPAIRS.md`,
  `evidence/watson/scripts/validate_r11_r12.py`,
  `evidence/watson/recall-runs/r12/` (faulty, kept) and
  `evidence/watson/recall-runs/r12b/`. Nothing deleted.
