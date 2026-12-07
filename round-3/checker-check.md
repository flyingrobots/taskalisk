# Decision check: BS-2026-12-07-taskalisk-pr-281-r3

Draft checked: `case.json` at canonical SHA-256
`d919fec09ad533d067fd654f525dd62d6b806bdb00ad00adb6e6a43212f84494`. I recomputed
this digest from `case.json` (sorted keys, compact separators), and it matches
`papers/versions/d919fec0…`. Subject: `subject/` at
c9463582f23dd858617ef51ea9081728efc40dd7 (`git rev-parse HEAD`). Written
2026-12-07.

## 1. Reviewer basis and exposure

- **Actual reviewer basis:** FRESH_AGENT. This context has not seen this case or
  this series before.
- **Already in my context:** the user's global agent instructions, the
  repository's `AGENTS.md` and `CLAUDE.md`, and the titles of the user's memory
  notes, for example "Merge gate must stop on threads". I held no earlier
  testimony and no conclusions from the session that wrote the commits.
- **Author overlap:** none. I did not write the subject, the testimony or the
  draft case.

## 2. What I read and ran

### Read

- The role packet.
- `case.json` in full.
- `HOLMES.md`, `MORIARTY.md` and `WATSON_REPAIRS.md` in full, and
  `WATSON_FIRST.md` (declarations and the first perspective).
- `evidence/front_office/`: `issue-387.md`, `gh-event-listen-help.txt`,
  `COMMANDS.md` and `red-head-tests-on-359fc09-skill.txt` (failure lines only).
- The reviews list in `pr-threads-read1.json`: author, state, commit and time
  only.
- The keys of `pr-state-read2.json`.
- `../case2/case.json`: header, findings table, decision and rulings list.
- In the subject:
  - `SKILL.md` L1-L40 and L112-L165, plus a grep for coordinator, comment and
    handoff text;
  - `tests/test_taskalisk_execute_skill.py` L60-L125;
  - `docs/threat-model.md` L87 (T03).
- Moriarty's five survivor patches and the tails of their run outputs.
- Holmes's `mutants-result.json`, `scripts/mutants.py` (the mutant table) and
  the failure lines of `copy/mutants/drop-*.log`.

### Ran (EXECUTED, preserved under `evidence/checker/`)

| ID | What | Where | Result |
| --- | --- | --- | --- |
| K-X1 | `git -C subject archive c946358 \| tar -x` | `evidence/checker/work/head` | A fair copy of the head; not a git repository |
| K-X2 | `python3 -I scripts/validate.py <case dir>` (Python 3.9.6). It applies R-10's test edits, re-applies Moriarty's five survivor patches with `patch -p1`, applies R-8's test and prose edits, runs `python3 -m unittest -v tests.test_taskalisk_execute_skill` for each state, compares phrase counts, then restores both files and checks their SHA-256 | cwd `work/head` | See section 5. Restore verified (`"restored": true`) |

_Table 1. Executions performed in this check._

Artifacts:

- the script, `scripts/validate.py` (sha256 `3cff038d…02dd`);
- `runs/*.out`, one per state;
- `runs/results.json` (sha256 `5fd4bff2…6cb8`).

Isolation: none beyond a scratch copy. The network was available but unused, no
credentials were used, and nothing was deleted. The work copy remains under
`evidence/checker/work/` and is not evidence.

### Not run

- The golden command's second module, `tests.test_build_skill_release`, on the
  edited copy. It needs a git checkout with the edit committed.
- Any `gh` command.
- Any live listener.

## 3. Per-item results

### Decision obligations

**F-14 (MODERATE, REQUIRED_REPAIR): HOLDS, with a severity-rationale erratum.**

The textual gap is confirmed from source:

- The attach-time read, the all-checks rule and the bound appear only in the
  solo paragraph (L134-L148), which begins "An agent working alone may
  instead…".
- L128-L130 say only "listens for the completion event".
- L150-L153 read the reviews only "after each review event".
- The help text says earlier events are not replayed and events missed during
  a disconnect are not delivered.

The adverse-consequence rule is met under (b):

- The coordinator reads and follows this skill. "Coordinator rules" (L174 on)
  are in the same file, and the coordinator is the subject of L129-L132.
- The bot window is measured "by a single timed event listener", which a solo
  agent or a worker runs.

I checked the scope objection. #387 excludes "the coordinator's event listener
implementation … The skill describes the contract only". The finding concerns
the contract the skill states, which is in scope (#387 Scope names this
section). The bot-window half does not depend on the coordinator at all.

The consequence chain is inference from source and help text; no listener was
run. That is properly labelled.

Severity: MODERATE is supportable for the coordinator part. Handed-off work
stalls with no stated recovery, and a bot finding carried only in the review
body can pass a merge gate that counts threads and review requests (L158-L160).
Two of three investigators rated the bot part alone LOW. The rationale "because
impact (i) has no bound at all" reasons from duration, not from consequence.

#387 Risks already names the same consequence (idle work, noticed as handoff
comments with no follow-up) for a coordinator that does not listen. That
reduces the novelty of the consequence, not the defect in the instruction.

The decision is the same at LOW or MODERATE, because the disposition rests on
rule (b), not on severity.

**F-15 (LOW, REQUIRED_REPAIR via RU-4): HOLDS for the change from FOLLOW_UP;
do not revert. The record needs one consistency erratum.**

The rule (a) reading is grounded:

- Criterion 3 lists "(head SHA, what it waits for, next step)" and names
  `test_no_ci_polling_handoff`.
- #387's Test plan states "the phrase checks catch removal of the rule".

Two of the survivors are pure removals:

- `handoff-drops-head-sha` deletes "head SHA,";
- `handoff-drops-wait-and-next-step` deletes the other two items.

Both pass the suite (Moriarty `runs/*.out`, exit 0). Neither is an added
contradiction.

The head SHA vacuity was introduced by this round's own sentence: "current head
SHA" at L131-L132 now satisfies the bare "head SHA" assertion. That alone
violates the criterion-named test at this head.

The other three survivors replace the rule text and leave an asserted fragment:

- `attach-ignores-state` removes the verb "read the current state";
- `stop-after-first-event` and `any-review-ends-window` replace the rule.

Each removes the rule the criterion names, so it also refutes the Test plan
claim.

The interpretation is contestable. Watson accepts the attribution reading as
tenable, and round 1's F-7, a missing criterion-item assertion, was FOLLOW_UP.
The verification reading is still the better-supported one: the Test plan
sentence is explicit, and there is an executed refutation with killed controls.

Inconsistency in the draft: F-13's `decision_relevance` lists
`any-review-ends-window` and `stop-after-first-event` among the disclosed,
ACCEPTED contradiction class. F-15 (REQUIRED_REPAIR) and P-2 (promote) count
the same two mutants. One record must own them; see erratum K-E5.

### Material reassurances: prior findings at c946358

**F-9 repaired: HOLDS.**

- L129-L132 at the head start the fresh agent "from its ledger".
- The coordinator accepts a handoff "only from the worker's own account and for
  the pull request's current head SHA, and gives it to the agent as data, not
  instructions". This meets T03 (threat-model L87: "comments never enter a
  prompt unless their author is trusted, and then as data") for both the
  resume path and the fresh-agent path, because "gives it to the agent" covers
  both.
- No other sentence in the section makes comment text a source of
  instructions. Grep of comment and handoff lines: L22, L37, L69-L70, L100 and
  L126-L131 contain none.
- RED holds. `red-head-tests-on-359fc09-skill.txt` fails on "only from the
  worker's own account". The later phrases were not shown RED individually.
  By source count, "as data, not instructions" and "current head SHA" each
  occur 0 times at 359fc09 and once at the head, so each assertion would fail
  alone and none is vacuous.
- Holmes's `drop-owner-check` log fails on the intended phrase.
- Residual: F-23 (accounts named by role). It is INFORMATIONAL and correctly
  not blocking, because strangers are still excluded.
- Stale field: R-6 `new_claims` still ends "Unvalidated wording" while
  `validation` says VALIDATED (K-E7).

**F-1, F-2, F-3, F-4, F-6, F-8, F-11 and F-12 repaired: HOLD.** I checked the
cited lines and assertions at the head. F-12's residuals are F-14 and F-16, as
the draft says.

**F-7 closed, with the vacuity carried by F-15: HOLDS.**

**F-10 partly repaired, LOW FOLLOW_UP: HOLDS.**

**F-5 withdrawn: HOLDS.**

**F-13 ACCEPTED (INFORMATIONAL, disclosed in #387 Test plan): HOLDS, except
its mutant list (K-E5).**

### FOLLOW_UP and INFORMATIONAL findings (F-16 to F-24)

**HOLD.** Each impact ends in a safe failure (a handoff, or the safe "as data"
reading) or names no adverse consequence.

F-19 and F-20 are HYPOTHESIS with FOLLOW_UP. That is acceptable: they are not
decision-critical, and failure goes in the safe direction. Neither is
INVESTIGATE-worthy for this decision.

### Required repairs and their new claims

**R-8: FAILS as drafted. Revise before issue.**

What holds:

- Phrase compatibility. EXECUTED by me (K-X2): no existing asserted phrase
  changes its count, and every new phrase goes from 0 to 1.
- The R-8 test is diagnostic RED at the head: 6 of 6 subtests fail, each on
  its own phrase (`runs/r8r10-red-head.out`).
- It is GREEN after the prose edit (`runs/r8r10-green.out`, 16 tests OK).
- Claims about attach, reconnect, no replay and per-suite events agree with
  the gh 2.106.0 help.

The defect: the new bot-window clause "if the bot has already reviewed, the
window is over" does not bind the review to the current head.

- The saved reviews show the bot (`coderabbitai`) reviewing 4d7c7d7, 3c810cd
  and 359fc09, and no review on c946358 (`pr-threads-read1.json`; also
  RU-8: "No review yet on c946358").
- An agent that follows R-8 literally reads the reviews on attach and finds
  the bot's earlier reviews. It then closes the window at once and misses the
  bot's review of the current head.
- That is F-14 impact (iii) produced by the repair itself.
- The coordinator sentence has the same gap: "acts at once if what it waits
  for has already happened" covers reviews as well.
- The help text supports no claim either way. It says only that events are
  thin and that the changed object must be fetched.

Lesser issues:

- **"its own timeout"** presumes a coordinator timeout that the skill nowhere
  defines. The case lists this clause as part of the edit, while its
  `new_claims` calls it optional. F-14's severity rationale leans on the
  missing bound, so the case should either make the clause required, worded
  as an obligation, or drop it and amend the rationale.
- **"resumes you only after all the head's checks have completed"** applies to
  a CI handoff. For a handoff that waits on the bot, the resume trigger is the
  bot window (L150-L155), and the sentence does not say so. This is minor;
  the bot paragraph governs.

Proposed wording: see K-E1.

**R-10: HOLDS. Upgrade to VALIDATED (tests).**

EXECUTED by me (K-X2), with R-10's edits applied to the head test file:

- At the head the suite is GREEN: 15 tests OK (`runs/r10-green-head.out`).
- Each of Moriarty's five survivors now fails, each in the intended test and
  on the intended phrase (Table 2).

| Mutant | Failing test | Assertion that fails |
| --- | --- | --- |
| `handoff-drops-head-sha` | `test_no_ci_polling_handoff` | "with its head SHA, what you are waiting for and the next step" |
| `handoff-drops-wait-and-next-step` | `test_no_ci_polling_handoff` | the same phrase |
| `attach-ignores-state` | `test_solo_event_wait_misses_nothing` | "so read the current state each time the listener attaches" |
| `stop-after-first-event` | `test_solo_event_wait_misses_nothing` | "keep listening until every check on the head has completed" |
| `any-review-ends-window` | `test_bot_window_has_an_owner` | "Only the bot's review ends the window" |

_Table 2. Moriarty's survivors against R-10's tests. Each fails on its intended
phrase, so each is KILLED as mutation calibration._

The phrases stay unique after R-8, because the counts are unchanged. The new
"head SHA" phrase still leaves "for the pull request's current head SHA"
asserted separately, so the trust check keeps its own guard.

R-10 cannot have a historical RED, because its phrases exist at the head.
Mutation calibration is the correct and sufficient witness, and the draft says
so.

Limits:

- The golden command's `test_build_skill_release` was not run on the edited
  copy.
- R-10 is not yet in the PR; there is no integration claim.

**R-9 (FOLLOW_UP): not required. No new decision-relevant claims checked.**
Watson's own note that R-9e's commit-status sentence rests on a hypothesis is
correct.

### Probe dispositions

| ID | Disposition | Result |
| --- | --- | --- |
| P-1 | ARCHIVE | HOLDS |
| P-2 | MINIMIZE_THEN_PROMOTE | HOLDS. The oracle is the criterion text, not the implementation. The extracted assertions (R-10) are now validated by K-X2, not only proposed |
| P-3 | MINIMIZE_THEN_PROMOTE (FOLLOW_UP) | HOLDS. Still PROPOSED and not decision-relevant |
| P-4 | ARCHIVE | HOLDS. Consistent with F-15 once K-E5 is applied |
| P-5 | ARCHIVE | HOLDS. Faulty probe, corrected by `-v2`, and cannot establish a regression |
| P-6 | ARCHIVE | HOLDS as a disposition. Its rationale and RU-7 rest on a false fact (K-E6) |

_Table 3. Results for each probe disposition in the draft._

The fact behind P-6 and RU-7: RU-7 says Holmes "retained only exit codes" and
that the failure output "was not checked". In fact Holmes retained
`copy/mutants/drop-*.log` and says each was checked. I read the five logs:

- `drop-owner-check` fails on "only from the worker's own account";
- `drop-reconnect-read` fails on "each time the listener attaches, including
  after a reconnect";
- `drop-solo-timeout-handoff` fails on "if the timeout passes before every
  check has completed, stop waiting and hand off";
- `drop-coordinator-logs-timeout` fails on "the coordinator logs the timeout";
- `drop-local-checks` fails on "required checks locally before each push".

Each failure matches the replacement in `scripts/mutants.py`. The front office
may record KILLED.

Omission: Holmes X5, the red and green history (`redgreen-result.txt`, Watson
W-P-3), has no probe disposition. It should be added as ARCHIVE.

### Round budget (RU-1): HOLDS

- Round 3 exceeds the default budget of 2. `case2/case.json` carries no
  `round_budget` field, and the series default of 2 applies.
- In case2, F-1..F-13 are open (not WITHDRAWN) except F-5, with severities
  MODERATE, LOW or INFORMATIONAL. No CRITICAL or HIGH finding is open, so the
  round may continue.
- The case records the excess and its reason (`notes.round_budget`), and no
  user authorization is claimed.
- A fourth round after repair would again exceed the budget. It is permitted
  on the same test while no CRITICAL or HIGH finding is open.

### Decision and precedence: HOLDS

The draft decision is **CHANGES_REQUIRED**. I checked it in precedence order:

1. **BLOCKED:** no disqualifier.
2. **INVESTIGATION_REQUIRED:** no INVESTIGATE obligation, and no
   decision-critical uncertainty. F-19 and F-20 fail safe.
3. **CHANGES_REQUIRED:** two CONFIRMED REQUIRED_REPAIR findings, F-14 and F-15,
   and no open CRITICAL or HIGH finding.

`path_to_ready` [F-14 (R-8), F-15 (R-10)] is the minimal set. The merge-gate
facts in RU-8 are consistent with the saved PR state:

- all checks complete and green at 11:43Z;
- 3 threads, all resolved;
- no open review requests.

Reaching READY needs these steps:

1. R-8, as revised by K-E1, lands with a RED commit.
2. R-10 lands.
3. A fresh review of the new head returns READY.
4. CI is green on the new head.

Coverage limits are listed in `notes.coverage_limits`. Coverage matrix:

- The "Polling or retry loops" row says "EXERCISED (source only)". Holmes
  records it as NOT_EXERCISED at run time. The canonical state should be
  NOT_EXERCISED (runtime), with source analysis noted (K-E8).
- No implementation exists to run, so a runtime check is not feasible here.
- The limit must stay visible in any later READY.

### Sampling

Not performed: cross-examination was not assigned in the header.

## 4. Proposed errata (append to `case.json` errata; testimony untouched)

### K-E1 (material): revise R-8's edit

Coordinated paragraph, the appended sentence:

> The coordinator's listener reads the checks and reviews for the handoff's
> head SHA when it attaches and again after a reconnect, acts at once if what
> the handoff waits for has already happened on that head, resumes you only
> after all the head's checks have completed or the bot window has ended, and
> bounds its wait: if the bound passes first, it reports to the user.

Bot-window paragraph:

> Only the bot's review ends the window: read the reviews when the listener
> attaches, again after a reconnect and after each review event; if the bot
> has already reviewed the current head, the window is over, and a review from
> another account does not end the window.

Make R-8's test phrases match. Candidates:

- "reads the checks and reviews for the handoff's head SHA when it attaches";
- "has already happened on that head";
- "bounds its wait";
- "if the bot has already reviewed the current head, the window is over".

Before committing, re-run the phrase-count check: no existing phrase may change
its count. "current head" must not be added in a form that makes an asserted
phrase ambiguous. The existing "for the pull request's current head SHA"
contains "current head SHA", not "current head," followed by a comma.

Remove "optional" from R-8 `new_claims`, or drop the bound and amend F-14's
`severity_rationale` (K-E2).

Evidence: `pr-threads-read1.json` reviews (coderabbitai on 4d7c7d7, 3c810cd and
359fc09; none on c946358); RU-8.

### K-E2: F-14 `severity_rationale`

Replace "The front office adopts MODERATE for the mechanism because impact (i)
has no bound at all" with:

> MODERATE because following the text can stall handed-off work with no stated
> recovery and can let review-body findings pass a merge gate that counts only
> threads and review requests; the bot-window part alone would be LOW.

### K-E3: R-8 `validation` stays PROPOSED until K-E1 is applied

Add a note:

> Checker K-X2 EXECUTED the drafted wording: RED 6/6 subtests at c946358, GREEN
> after the edit (16 tests), no existing phrase count changed. The wording was
> rejected on the stale-review claim (K-E1).

### K-E4: R-10 `validation`, PROPOSED to VALIDATED

Basis: checker K-X2 mutation calibration. Each of the five survivors fails in
its intended test on its intended phrase, and the suite is GREEN at the head
with R-10 applied (`evidence/checker/runs/`).

Limits:

- `test_build_skill_release` was not run on the edited copy;
- this establishes neither integration nor a historical RED.

Update P-2 to match.

### K-E5: F-13 `decision_relevance`

Remove `any-review-ends-window` and `stop-after-first-event` from the list of
ACCEPTED contradiction-class mutants, and add:

> these two replace criterion-named rule text and are carried by F-15 (P-2)

### K-E6: RU-7 and P-6

Replace "only exit codes were retained … recorded as FAILED, not KILLED" with:

> Holmes retained `copy/mutants/drop-*.log`; each failure names the phrase the
> mutant removed (checked by the decision checker against
> `scripts/mutants.py`); recorded KILLED

Or keep FAILED if the front office prefers to make that check itself. Either
way, correct the factual statement.

### K-E7: R-6 `new_claims`

Replace the trailing "Unvalidated wording." with:

> Validated at c946358 (see note).

### K-E8: coverage matrix, "Polling or retry loops"

State `NOT_EXERCISED` (runtime; prose with no implementation, and live
subscriptions not authorized), with the source analysis named in `attempts`.

### K-E9: `probe_triage`

Add P-7:

- origin: Holmes X5 (`redgreen-result.txt`);
- disposition: ARCHIVE;
- rationale: historical RED/GREEN reproduction of the PR body's red-first
  claim; not a regression test.

## 5. Recommendation

**Revise and recheck.** The decision value **CHANGES_REQUIRED** and its path to
READY (F-14 through R-8, F-15 through R-10) are correct and should not change.

As drafted, R-8 adds a new and false guarantee: a stale bot review would end
the window. A maintainer who applied it literally would re-create F-14's
bot-window defect. The case must not issue that wording.

Apply K-E1, then recheck only:

- the revised R-8 text and test phrases (new claims and phrase counts);
- the errata K-E2 to K-E9 as recorded.

No finding count changes. No new finding is raised: the R-8 problem is a defect
in proposed repair text, not in the subject at c946358.
