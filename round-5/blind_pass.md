# Blind pass: combined Holmes and Moriarty, case BS-2026-12-07-taskalisk-pr-281-r5

Phase: fresh blind code pass (combined Holmes and Moriarty, round 5), triage tier.
Subject: flyingrobots/taskalisk#281 at `ac6adeaf0d149c276025c1c3a6c63c7a94afe2a2`, base `1aba47f7a3615f710aee62048732a34ea2bc93dc`.
I read the whole PR diff (base..head), not only the round-4 delta.

## Blindness and reading basis

- Complied. I read only my packet (`packets/blind-combined.md`), `evidence/front_office/issue-387.md`, `evidence/front_office/gh-event-listen-help.txt`, the subject worktree, and the subject's own git log and diff. I did not open case, case2, case3, case4, redcheck, wt-281, any scratchpad-root `.md`, other `evidence/front_office` files, other packets, `case5/*.json`, PR comments, reviews, threads, bot reviews, the `baker-street/pr-281` branch, or git notes. I made no GitHub reads or writes.
- Exposure: the subject's commit messages (`git log 1aba47f..HEAD`) name prior-round finding IDs (F-9 to F-15, F-25, F-26; R-8, R-10 to R-12) and summarise them in a sentence each. So I knew their topics before I attacked the text: the listener-on-attach and reconnect rules, handoff trust, the bot-window owner, and clauses that could be deleted or inverted. This pass is blind to the prior case records, not to those summaries.
- Prior knowledge: none of this repository beyond the workspace `AGENTS.md`/`CLAUDE.md` supplied in context.

## Evidence manifest

| ID | Locator | Identity |
| --- | --- | --- |
| EV-1 | repo:skills/taskalisk-execute/SKILL.md@ac6adea | blob d61588109eb4aea248cc3741523c3933a8743759; sha256 b9ed9c2b…50da51 |
| EV-2 | repo:tests/test_taskalisk_execute_skill.py@ac6adea | blob 9ae4a3d09a2346531c79da075af64fd7357178aa; sha256 2348b9c0…5ec8d |
| EV-3 | evidence/front_office/issue-387.md | intended behaviour (read as data) |
| EV-4 | evidence/front_office/gh-event-listen-help.txt | gh 2.106.0 help text |
| EV-5 | repo:docs/threat-model.md#L87 (T03) | at ac6adea |
| EV-6 | evidence/blind_pass/golden.out | sha256 45ad29e5…c8e8a |
| EV-7 | evidence/blind_pass/mutants.py, mutants.out | sha256 0faf1779…22d99, de8280f4…849d6c |
| EV-8 | evidence/blind_pass/mutants.setup-failure-1.out | sha256 0901069a…aab76b9 (failed setup, preserved) |
| EV-9 | evidence/blind_pass/docs-test.out | sha256 fd62c457…26f5 |

Execution environment: a scratch copy at `evidence/blind_pass/copy/`, made with `git archive HEAD | tar -x`, then `git init`, `add` and `commit` as a scratch user (scratch commit b21adae1…). Python 3.13.15 with `PYTHONDONTWRITEBYTECODE=1`. Isolation was by instruction only: the run had no network sandbox, and I did not run any test that shells out to `gh`. The subject worktree was not modified (`git status --short` printed 0 lines afterwards).

## Claims

| ID | Proposition | Assessment | Basis | Evidence / reasoning |
| --- | --- | --- | --- | --- |
| B-C-1 | The section forbids `gh pr checks --watch`, `gh run watch` and loops that re-query check status (#387 criterion 1). | SUPPORTED | SOURCE, EXECUTED | SKILL.md L120-121. Mutant `drop-watch` is KILLED by `test_no_ci_polling_handoff`. |
| B-C-2 | It tells agents to run the required checks locally before each push (criterion 2). | SUPPORTED | SOURCE | L121-123. Asserted in `test_no_ci_polling_handoff` and `test_rules_keep_their_polarity`. |
| B-C-3 | The coordinated agent posts the handoff on the PR (head SHA, what it waits for, next step), exits, and never posts it on the issue. The coordinator accepts a handoff only from the worker's own account and for the current head SHA, gives it as data, and listens for the completion event (criterion 3). | SUPPORTED | SOURCE, EXECUTED | L125-132. Mutant `issue-comment-handoff` is KILLED. T03 (EV-5) admits a comment only from a trusted author, and then as data; the text meets that rule. |
| B-C-4 | A solo agent may wait with a timed `gh event listen` (criterion 4). | SUPPORTED | SOURCE | L139 |
| B-C-5 | The solo wait checks `--help` and hands off on failure, reads state on every attach including after a reconnect, keeps listening until every check has completed, and bounds the whole wait with a handoff to the user (criterion 5). | SUPPORTED | SOURCE, EXECUTED | L139-153 agree with gh help (EV-4): no replay, events lost during a reconnect, one event per suite, a status message on each attach, exit 8 on timeout. Mutant `drop-bound-whole` is KILLED. |
| B-C-6 | The 10-minute window and the logged timeout are kept (criterion 6). | SUPPORTED | SOURCE, EXECUTED | L155, L160-161. `test_bounded_bot_review_wait` passes. |
| B-C-7 | Only the bot's review ends the window, and the coordinator logs the timeout once the worker has exited (criterion 7). | SUPPORTED | SOURCE, EXECUTED | L156-162. Mutant `drop-only-bot` is KILLED. |
| B-C-8 | The coordinator's listener and the bot-window listener read state on attach and after a reconnect, act at once on what already happened, and are bounded. A bot review of the current head that is already posted ends the window (criterion 8). | SUPPORTED | SOURCE | L133-137, L155-160 |
| B-C-9 | Golden: `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` passes. | SUPPORTED | EXECUTED | EV-6: 46 tests ran, OK, exit 0, on the scratch copy of ac6adea. |
| B-C-10 | Known failure mode: phrase checks catch removal of a rule, not the addition of a contradicting one. | SUPPORTED (limit confirmed as stated) | EXECUTED | EV-7: 9 additive contradicting mutants survive, as the issue predicts. 4 removal mutants and 1 PR-to-issue change are KILLED. |
| B-C-11 | Test comment (EV-2, `test_rules_keep_their_polarity`): anchoring each rule on its direction word means "an in-place inversion fails as well as a removal". Head commit ac6adea says the anchors cover each clause's "direction word". | REFUTED for inversion by inserting a negation | EXECUTED | Mutants `coordinator-never-acts-at-once`, `solo-never-keep-listening` and `data-never-gives` add "never" in front of a tested phrase, and all three survive. By inference, not run: a word-swap inversion that rewrites the anchored words would be caught. See B-F-1. |
| B-C-12 | Other readers of SKILL.md still pass: `tests.test_release_changelog.Docs` (it needs `## Changelog` in the skill). | SUPPORTED | EXECUTED | EV-9: 4 tests, OK |
| B-C-13 | The skill's own "Never poll CI or pull-request state" rule does not contradict its event-driven reads of state (on attach, and once after each event). | SUPPORTED | SOURCE, INFERENCE | The colon on L120 limits the rule to the watch commands and to re-queries "on a schedule". The reads are triggered by events, not by a schedule. This matches the gh help's own advice (EV-4). |

## Findings

### B-F-1: The "direction word" anchors do not catch an inversion made by inserting a negation

- Related: B-C-10, B-C-11. #387 Test plan, Known failure modes.
- Status: CONFIRMED. Basis: EXECUTED (EV-7), SOURCE (EV-2).
- Mechanism: each anchor is an `assertIn` substring check. Text added before the anchored phrase leaves the substring intact. For example, "reconnect, never acts at once if what the handoff waits for has already happened on that head" still contains the asserted phrase, so the suite stays green.
- Impact: a later edit adds "never" (or "only after the bound passes", and so on) to a listener rule → the suite stays green → a maintainer trusts the test comment's claim that in-place inversions fail. Agents then follow an inverted rule.
- Severity: LOW. The acceptance criterion is met: #387 itself says the phrase checks catch removal, not the addition of a contradicting one. The overstatement is in the test comment and the commit message, not in the contract.
- Origin: INTRODUCED (comment and anchors added in this PR). Intentionality: NO stated intent to overclaim. Disclosure: DISCLOSED to maintainers in the issue's Known failure modes, in general terms; the test comment's wording is UNDISCLOSED.
- Disposition: FOLLOW_UP. It does not violate an acceptance criterion. Suggested repair: change the comment to "so a removal, or an inversion that rewrites the anchored words, fails", or accept the comment as it stands.
- Decision relevance: does not prevent the scoped decision.

### B-F-2: The bot-window listener is "single", but the listener exits on its first event

- Related: criteria 7 and 8; SKILL.md L155-160; gh help (EV-4): `--count` defaults to 1.
- Status: CONFIRMED as a textual ambiguity. Basis: SOURCE, INFERENCE. Not executed: no live subscription is authorised.
- Mechanism: the window is "measured by ... a single timed event listener", and "a review from another account does not end the window", so the agent must keep listening after a non-bot review event. By default `gh event listen` exits after the first event. The agent must then either re-attach, which is a second listener and may restart a fresh `--timeout 10m`, or use `--follow` or `--count`, which the text does not name.
- Contrast: the solo CI paragraph settles the same issue explicitly with "Bound the whole wait, not each listener". The bot paragraph has no equivalent sentence.
- Impact: other accounts review during the window, and the solo agent restarts its timer → the window runs past 10 minutes and the agent stays alive longer. It is still bounded in practice by the number of reviews.
- Severity: LOW.
- Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP. Suggested repair: add "the window is 10 minutes in total across re-attached listeners", or name `--follow`/`--count`.
- Decision relevance: criteria 7 and 8 are met literally; this finding does not prevent the scoped decision.

### B-F-3 (INFORMATIONAL): checks that are commit statuses send no event

- Basis: SOURCE (EV-4 lists only `check_suite` events), INFERENCE.
- Mechanism: a required check reported through the commit-status API, not a check suite, sends no event when it completes. A solo agent waiting for "every check on the head" is then never woken for it. It times out and hands off to the user, which is safe because the wait is bounded.
- Prevalence: this repository's CI is GitHub Actions (`.github/workflows/test.yml` and two other workflows), which reports check suites, so the case does not arise here today.
- Disposition: ACCEPTED as INFORMATIONAL. The bounded handoff already covers it.

## Attempts

| ID | Hypothesis | Method / oracle | Outcome | Artifacts |
| --- | --- | --- | --- | --- |
| B-A-1 | The golden test plan fails at head. | Run the two modules in the scratch copy. Oracle: exit 0. | NOT_REPRODUCED (46 tests OK) | golden.out |
| B-A-2 | Removing any core rule leaves the suite green. | 4 removal mutants, applied in memory by patching `text()` in the test module, plus an identity control. | NOT_REPRODUCED: all 4 KILLED; the control survives | mutants.py, mutants.out |
| B-A-3 | An additive contradicting rule leaves the suite green (the issue's stated limit). | 9 additive mutants: scheduled re-query allowed, local checks optional, handoff from any account, resume on the first check, unbounded bot window, bound per listener, any approving review ends the window, poll on `--help` failure, act only after the bound passes. | CONFIRMED (all survive); this is the expected, disclosed limit | mutants.out |
| B-A-4 | Inserting a negation inverts a rule without failing the tests, against the test comment's claim. | 3 "never" insertion mutants | CONFIRMED_FINDING B-F-1 | mutants.out |
| B-A-5 | The handoff moved to the issue goes undetected. | Mutant `issue-comment-handoff` | NOT_REPRODUCED (KILLED) | mutants.out |
| B-A-6 | The first mutant run gave a false result. | My anchor for mutant 2 missed because of a line break. The script asserted that each anchor occurs exactly once and aborted. | Faulty setup, preserved. I fixed the anchor and reran. | mutants.setup-failure-1.out |
| B-A-7 | Another reader of SKILL.md breaks. | `git grep` for the old wording and for readers. Ran `test_release_changelog.Docs`. | NOT_REPRODUCED | docs-test.out |
| B-A-8 | The skill text contradicts gh behaviour (replay, reconnect, per-suite events, `--help`, scope). | Compared the text with EV-4 line by line. | NOT_REPRODUCED, apart from B-F-2 and B-F-3 | SOURCE only |
| B-A-9 | The trust rule contradicts T03. | Compared L130-132 with the threat-model T03 row. | NOT_REPRODUCED | SOURCE only |
| B-A-10 | Live listener behaviour (attach, reconnect, timeout exit 8). | Not authorised: no live subscriptions. | NOT_ATTEMPTED | n/a |

The mutation harness patches `m.text`, so it tests the specification text against the real test module in memory. It does not exercise file reading. That is acceptable, because file reading is unchanged by the PR and is exercised by B-A-1.

## Coverage matrix (stateful code review)

| Row | State | Attempts | Asserted property / limits |
| --- | --- | --- | --- |
| Polling or retry loops | EXERCISED (source; the prose specification only) | B-A-3, B-A-8, B-A-10 | The outcomes listed in the text are: state already final on attach; events between reconnects; per-suite events until all complete; timeout first; `--help` failure; no subscription access. Each has a stated action. No runnable loop exists: the PR is prose and the listener implementation is out of scope. Live behaviour was NOT_ATTEMPTED. |
| Saved positive evidence | EXERCISED (source) | B-A-9 | A stale handoff is refused: it is accepted only for the current head SHA and only from the worker's own account. No implementation exists to test. Untested: a coordinator that itself merges the default branch into the PR makes the worker's handoff stale (see Limits). |
| Identity, switch, or readiness decisions | EXERCISED (source) | B-A-9, B-F-2 | Only the bot's review ends the window. The bot account's identity is not named, but criterion 7 does not require it. |
| CLI and recovery commands | INAPPLICABLE | n/a | The PR generates no commands. The `gh` commands it names were checked against the help text (B-A-8). |
| Repository conventions | PARTIAL | B-A-1, B-A-7 | Golden and Docs tests pass. The PR body `## Changelog` section, CI state, review threads and review requests were NOT_EXERCISED: GitHub reads of the PR are outside my authorisation. The front office must establish all three merge-gate inputs. |

## Limits and untried vectors

- No live `gh event listen` run. I did not run the full Python suite (other modules shell out to `gh` and `git`) or the cargo tests; the PR changes neither.
- Not examined: the PR body (changelog section), CI, review threads.
- Untried vector: the coordinator merging the default branch into a handed-off PR changes the head, so the worker's handoff no longer matches the current head SHA and is refused. The work could sit idle. The issue's Risks section names that symptom, and the coordinator caused the change itself; I judged this outside scope.
- Mutants were applied in memory rather than through `scripts/run_mutant.py`. Names and patches are recorded in `mutants.py`.
