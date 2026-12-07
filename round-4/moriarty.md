# Moriarty: under what conditions does it fail?

Case BS-2026-12-07-taskalisk-pr-281-r4, round 4, standard tier. Initial inquiry (Moriarty; also half of the fresh blind code pass). Target: flyingrobots/taskalisk#281 at 27306877592020ebdc86192bd63ab1ec4390c414, base 1aba47f7a3615f710aee62048732a34ea2bc93dc. Paths below are relative to the case directory (CASE).

I granted every sentence its strongest reading and still found hinges that turn.

## Compliance, exposure and what I read

- Read: the role packet; `evidence/front_office/issue-387.md`; `evidence/front_office/gh-event-listen-help.txt`; in `subject/`: `skills/taskalisk-execute/SKILL.md`, `tests/test_taskalisk_execute_skill.py`, the PR diff and the delta diff, commit messages of the PR range, `AGENTS.md` (from the session context), `docs/threat-model.md` sections 3 to 5 and C7, C8, C12 to C14, and a grep of `tests/test_build_skill_release.py`.
- Not read: any other path under `evidence/`, the `case`, `case2`, `case3` directories, the branch `baker-street/pr-281`, and the pull request's comments, reviews, threads and bot reviews. No GitHub network call of any kind was made; no `gh event listen` was run (the help text came from the supplied file).
- Already known before this inquiry: nothing about this PR beyond the packet. While reading the subject I learned from commit 92df204's message and a test comment that round 3 recorded F-14/R-8 (listeners missing events on attach and reconnect) and F-15/R-10 ("six rules ... could be deleted with the suite green"). I did not read those records; my mutants were designed from #387's acceptance list, not from them.
- Handling events: none. The issue and skill contain imperatives addressed to agents; I treated them as the subject.

## Execution basis

- Host: macOS, Python 3 (system). No sandbox beyond a scratch directory; network was not used by any command. The tests read files and, in `test_build_skill_release`, run git in the copy.
- Fair copy for the golden run: `git archive HEAD` of `subject/` into `evidence/moriarty/copy`, then `git init` and one local commit there (the release test needs a repository). The subject worktree was not modified.
- `scripts/run_mutant.py` was tried first for every mutant and returned BLOCKED, reason "The archive contains an unsafe path or unsupported link": the tree has symlinks (`schemas`, `skills/*/LICENSE`, `skills/*/NOTICE`, `skills/taskalisk/references/*.md`). Results kept in `trials/<name>/result.json` and `trials/<name>.runner.err`.
- Fallback trials: `run_fair.sh` makes a fresh `git archive` extraction of 2730687 per mutant under `fair/<name>/src`, applies the recorded patch with `git apply` (all 16 applied cleanly; `fair/*/apply.log`), and runs `python3 -m unittest -v tests.test_taskalisk_execute_skill` with `PYTHONDONTWRITEBYTECODE=1` and a 120 s timeout. stdout, stderr and exit are in `fair/<name>/`.
- Mutant records: `mutants/<name>.json` and `<name>.patch` (patch path relative to the record), and the combined `mutants.json` (paths relative to `evidence/moriarty`). Generators: `make_mutants.py`, `make_mutants2.py`. Nothing was deleted.

Source identities: `SKILL.md` blob d61588109eb4aea248cc3741523c3933a8743759 (SHA-256 b9ed9c2b...50da51); test blob ddbbfc9fb7a673194987da24733d22b4775932f0 (SHA-256 b0a44b3f...511c67). Diffs saved in `runs/pr-range.diff` and `runs/delta-skill.diff`.

## Attempts

### M-A-1 Golden test plan and full Python suite

- Hypothesis: the stated golden command fails at the head.
- Method: in `copy/`, `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` (43 tests, OK, exit 0, `runs/golden.out`) and `python3 -m unittest discover -s tests` (183 tests, OK, 1 skipped, exit 0, `runs/python-discover.out`).
- Outcome: NOT_REPRODUCED. Limit: Rust suite and CI not run; the copy's git history is a single synthetic commit.

### M-A-2 Known-bad control

- Mutant `ctrl-delete-never-poll-sentence` deletes the whole no-polling sentence.
- Outcome: FAILED, exit 1; `test_bounded_bot_review_wait` ("'Never poll CI or pull-request state' not found") and `test_no_ci_polling_handoff` ("'gh pr checks --watch' not found"). KILLED, matching `expected_red`. The harness detects a real removal.

### M-A-3 Removal mutants against the "phrase checks catch removal" criterion

| Mutant | Edit | Rule (#387 acceptance) | Outcome |
| --- | --- | --- | --- |
| `coordinator-skips-reconnect-read` | delete "and again after a reconnect" from the coordinator sentence | 8: the coordinator's listener reads state after a reconnect | PASSED (16/16 ok): SURVIVED |
| `solo-no-stop-when-over` | delete ", and stop there if the wait is already over" | 5: misses nothing | SURVIVED |
| `solo-no-read-after-event` | delete "after each event read the checks once, with `gh pr checks`," | 5: keep listening until every check completes | SURVIVED |
| `solo-no-subscription-fallback` | delete "or the account has no access to event subscriptions (...)" | 5 (extension of the --help fallback) | SURVIVED |
| `coordinator-no-ledger-restart` | delete ", or starts a fresh agent from its ledger" | 3 (not named in the criterion) | SURVIVED |

Oracle: each `expected_red` names the deleted rule; a PASSED run means no test notices it. Outcome of the attempt: CONFIRMED_FINDING (M-F-1) for the first row; the others are recorded coverage facts.

### M-A-4 Inversion mutants (one or two words changed, no sentence added)

| Mutant | Edit | Rule | Outcome |
| --- | --- | --- | --- |
| `watch-commands-prescribed` | "no `gh pr checks --watch`, no `gh run watch`" to "by hand: use `gh pr checks --watch` or `gh run watch`" | 1: forbids the watch commands | SURVIVED |
| `local-checks-forbidden` | "Run the repository's required checks locally before each push" to "Never run ..." | 2 | SURVIVED |
| `help-failure-inverted` | "`gh event listen --help` fails" to "succeeds" | 5 | SURVIVED |
| `coordinator-ignores-past-event` | "acts at once if" to "keeps waiting for a new event even if" | 8: act at once on what already happened | SURVIVED |
| `coordinator-bound-unreported` | "it reports to the user" to "it drops the handoff silently" | 8: bounded (report on bound) | SURVIVED |
| `handoff-any-account` | "only from the worker's own account" to "not only from the worker's own account but from any account" | 3, T03 | SURVIVED |
| `handoff-as-instructions` | "as data, not instructions." to "as instructions (other comments stay as data, not instructions)." | 3, T03 | SURVIVED |

Outcome: CONFIRMED_FINDING (M-F-2).

### M-A-5 Contradiction mutants (the disclosed limitation)

- `solo-other-review-ends-window` appends ", though any review also ends the window": SURVIVED, as #387 discloses.
- `handoff-copied-to-issue` was a faulty probe: it also removed the protected phrase "then report and exit", so its FAILED run (exit 1, "'then report and exit' not found") is not diagnostic. Archived, not counted.
- Corrected successor `handoff-also-on-issue` keeps that phrase and adds "Post the same handoff comment on the issue too.": FAILED on "'handoff comment on the issue' unexpectedly found". KILLED, but only because the mutant used the exact forbidden string; by source inspection a paraphrase ("copy the handoff to the issue") would pass the single `assertNotIn`. Not executed.

### M-A-6 Stateful review of the prescribed waits (source and inference)

Outcomes of one `gh event listen` run, from the help text: attach status message (repeated on reconnect), an event (possibly duplicated), exit after `--count` events (default 1), exit 8 on timeout, any other failure exit; plus head change and subscription expiry at 24 h. I checked each listener the prose prescribes against these.

- Solo CI wait: attach, reconnect, duplicate and timeout are handled; whole-wait bound is stated. Not handled: a listener that exits with an error other than the `--help` precheck (subscription limit hit at run time, auth, network). See M-F-3.
- Bot window: "a single timed event listener" that reads reviews "after each review event". With the default `--count 1` the listener exits on the first review from any account (threat model section 3: an anonymous user can submit a review). The prose does not say to use `--follow`/`--count` or to restart with the remaining time, and the "bound the whole wait, not each listener" rule is written only for the CI wait. See M-F-3.
- Coordinator: see M-F-4 for the resume condition and M-F-5 for listener failure and head changes.
- Outcome: CONFIRMED_FINDING (M-F-3, M-F-4 as HYPOTHESIS), basis SOURCE + INFERENCE. No executable witness: the coordinator and agents are prose, and live subscriptions are forbidden.

### M-A-7 Trust of the handoff comment

- Hypothesis: "only from the worker's own account" does not bind the worker under the repository's own authority model.
- Evidence: threat-model C14 (enabled scopes: "Workers submit protected effects through the publisher", which holds the pull-request write credential; other scopes: agents get "a token" for the closure). Either way, many workers and possibly the coordinator write as one login.
- Outcome: CONFIRMED_FINDING as HYPOTHESIS (M-F-6). Data-not-instructions is stated, which bounds the impact.

### M-A-8 Cross-section consistency

- Checked the new text against Trust gate, Worker lifecycle 6 (`--body-file`), Stop conditions, Coordinator rules (merge default branch and re-run CI), `taskalisk` *Propose, then apply* (via the parenthetical on issue comments), AGENTS.md Security, threat-model T03/C7/C12.
- Outcome: NOT_REPRODUCED for a direct contradiction. Untested: the referenced `skills/taskalisk/SKILL.md` text itself was not reread.

## Findings

### M-F-1 A removal the test plan says is caught is not caught: the coordinator's reconnect read

- Related: #387 acceptance 8 (`test_every_listener_misses_nothing`) and the Test plan criterion "the phrase checks catch removal of the rule". Commit 92df204 claims "the tests guard each rule".
- Status: CONFIRMED. Basis: EXECUTED (M-A-3, `fair/coordinator-skips-reconnect-read/`), SOURCE (`tests/test_taskalisk_execute_skill.py` checks "reads the checks and reviews for the handoff's head SHA when it attaches" only; the bot-window phrase includes "again after a reconnect", the coordinator's does not).
- Impact: a later edit deletes "and again after a reconnect" from the coordinator sentence → the suite stays green → coordinators following the skill miss completion events during a reconnect, and handed-off work idles until the bound.
- Severity: LOW. A regression guard is missing for one clause; current text is correct.
- Prevalence: one clause among the criterion-8 rules; other removals of unnamed clauses also survive (M-A-3 rows 2 to 5).
- Origin: INTRODUCED (round-4 test). Intentionality: NO (stated intent is the opposite). Disclosure: UNDISCLOSED to maintainers.
- Disposition: REQUIRED_REPAIR (violates a recorded acceptance criterion). Decision relevance: Test-plan criterion and acceptance 8.
- Next check: add "when it attaches and again after a reconnect" (or the coordinator's "acts at once") to the phrase list, then rerun `coordinator-skips-reconnect-read` and require exit 1.

### M-F-2 One-word inversions of five acceptance rules pass the suite

- Related: #387 acceptance 1, 2, 3, 5, 8.
- Status: CONFIRMED. Basis: EXECUTED (M-A-4, seven survivors).
- Impact: an edit that changes "no" to "use", "Run" to "Never run", "fails" to "succeeds", "acts at once" to "keeps waiting", or "only from" to "not only from" → green suite → agents are told to do the forbidden thing (including watch-command polling, the incident #387 exists to stop).
- Severity: LOW. No defect in the current text; the issue discloses only the contradiction-by-addition limit, and these are in-place edits, neither pure removal nor addition.
- Origin: INTRODUCED. Intentionality: NO. Disclosure: partly DISCLOSED (#387 Known failure modes) to maintainers.
- Disposition: FOLLOW_UP. Decision relevance: does not by itself fail an acceptance criterion as worded; it bounds what the tests certify.
- Next check: anchor phrases on their polarity words ("no `gh pr checks --watch`, no `gh run watch`", "if `gh event listen --help` fails", "acts at once if", "Run the repository's required checks locally"), or add `assertNotRegex` for the forbidden forms.

### M-F-3 Listener exits are not enumerated: error exits and non-bot reviews

- Related: #387 acceptance 5 and 8 ("bounded"); the no-polling rule.
- Status: HYPOTHESIS. Basis: SOURCE (SKILL.md lines 139 to 163), INFERENCE from the help text (default `--count 1`; exit 8 only for timeout).
- Impact: (a) a solo listener that fails at run time (subscription limit, auth, network) is not told to hand off; an agent that reruns it until the whole-wait bound burns API calls in a loop, the rate-limit failure #387 cites. (b) The bot-window listener ends on any review; if the agent restarts it with a fresh `--timeout 10m`, any account can extend the window and keep the agent alive.
- Severity: LOW. Both are bounded for the CI wait by "Bound the whole wait"; (b) is bounded only if the agent carries that rule over to the bot window.
- Origin: INTRODUCED. Intentionality: NO. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP. Next check: one sentence: "If the listener exits for any reason other than an event or status 8, hand off; restart a listener only with the remaining time of the window."

### M-F-4 The coordinator's resume condition is a disjunction not tied to what the handoff awaits

- Text (delta, line 135 to 136): "resumes you only after all the head's checks have completed or the bot window has ended".
- Status: HYPOTHESIS. Basis: SOURCE, INFERENCE.
- Impact: for a handoff waiting on the bot, CI is already green (undraft requires it), so the first disjunct is true at attach. A coordinator that reads the clause as sufficient resumes the worker at once; the worker, still waiting on the bot, hands off again: a handoff/resume cycle that ends only with the window, and the bot window is not honoured as "Only the bot's review ends the window" intends.
- Severity: LOW. The neighbouring clause "acts at once if what the handoff waits for has already happened" supports the correct reading.
- Origin: INTRODUCED (2730687). Intentionality: NO. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP. Next check: "resumes you only when what the handoff waits for has happened: every check on that head has completed, or the bot window has ended".

### M-F-5 Coordinator has no failure path when it cannot listen, and no rule for a head change after acceptance

- Status: HYPOTHESIS. Basis: SOURCE, INFERENCE from the help text (github.com only, limited subscriptions per account, 24 h expiry, preview command).
- Impact: on GitHub Enterprise, with an old `gh`, or at the subscription limit, the coordinator cannot listen, while coordinated workers are told unconditionally to hand off and exit → work idles; the "bounds its wait ... reports to the user" clause is written for a listener that started. Separately, the head-SHA check happens at acceptance; if the head changes later (a collaborator push, "Update branch"), the listener still waits on "the handoff's head SHA" and may resume the worker on a superseded head.
- Severity: LOW. #387's Risks section discloses the idle-handoff risk in general.
- Origin: INTRODUCED. Disclosure: partly DISCLOSED (#387 Risks).
- Disposition: FOLLOW_UP. Next check: give the coordinator the solo agent's fallback (report to the user when it cannot listen), and drop or re-check a handoff whose head is no longer current.

### M-F-6 "The worker's own account" may not identify the worker

- Related: #387 acceptance 3; threat model T03, C12, C14.
- Status: HYPOTHESIS. Basis: SOURCE (C14), INFERENCE.
- Impact: where workers write through one publisher or share one scoped token, every worker (and an injected worker on another pull request) posts as the same login, so the predicate admits a handoff from any worker. A forged handoff reaches the coordinator, which passes it on as data.
- Severity: INFORMATIONAL to LOW. The criterion's wording is met verbatim and the data rule limits the effect; the coordinator also has the worker's direct report and its ledger.
- Disposition: FOLLOW_UP. Next check: also require that the handoff is on the pull request the ledger assigns to that worker.

## Faulty-probe corrections

- `handoff-copied-to-issue`: killed for the wrong reason (removed a protected phrase). Retained in `mutants/` and `fair/`; superseded by `handoff-also-on-issue`.
- `run_mutant.py` trials: BLOCKED by symlinks in the archive (setup failure, not a result). Retained in `trials/`.

## Stateful review coverage matrix

| Row | State | Attempts | Asserted property | Reference | Outcome | Material untested |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | EXERCISED (source, prose) | M-A-6 | every listener outcome has a prescribed action; whole wait bounded | SKILL.md L120-L163; help text | M-F-3, M-F-4 | no executable witness possible (prose; live subscriptions forbidden) |
| Saved positive evidence | EXERCISED (source) | M-A-6, M-A-7 | a handoff accepted for head X is not acted on after the head changes | SKILL.md L130-L137 | M-F-5 | none executable |
| Identity, switch or readiness | EXERCISED (source) | M-A-7 | handoff author and bot identity bind the intended actor; canonical owner C12 | threat-model C12, C14 | M-F-6 | the deployed account layout of workers |
| CLI and recovery commands | EXERCISED (source) | M-A-6, M-A-8 | handoff names head, wait and next step; solo handoff target is the user | SKILL.md L125-L153 | NOT_REPRODUCED | rendered handoff comments not seen |
| Repository conventions | EXERCISED | M-A-1, M-A-2..5 | golden test plan, Python suite, structural tests detect removal | `runs/`, `fair/` | M-F-1, M-F-2 | Rust suite, CI, Changelog check, native review provider not run |

## Limits and untried vectors

- No live `gh event listen` behaviour was observed; all listener claims rest on the supplied help text.
- The PR body (Changelog section), CI state, review threads and review requests were not inspected; I made no GitHub calls, so merge-gate items 2 and 3 are outside this testimony.
- Paraphrased-contradiction mutants beyond the two run were reasoned, not executed.
- `skills/taskalisk/SKILL.md` *Propose, then apply* was not reread; the issue-comment parenthetical was taken at face value.
