# Holmes: BS-2026-12-07-taskalisk-pr-281-r4

The prose now says everything the issue asks; one of the tests guarding it stops a few words short.

Role: Holmes, initial inquiry, standard tier; also half of the fresh blind code pass. Written 2026-12-07 (UTC). Reviewer basis: FRESH_AGENT (new context, no prior exposure to this case series).

## Compliance and prior knowledge

- Read: the role packet; `evidence/front_office/issue-387.md`; `evidence/front_office/gh-event-listen-help.txt`; the subject worktree (whole PR diff `1aba47f..2730687`, the delta `c946358..2730687`, `skills/taskalisk-execute/SKILL.md` in full, `tests/test_taskalisk_execute_skill.py` in full, `AGENTS.md`, `docs/threat-model.md` T03 and C14 rows, `skills/taskalisk/SKILL.md` *Propose, then apply*, the import and subprocess lines of `tests/test_build_skill_release.py`, `.github/workflows/test.yml` triggers); `git grep` of the subject for competing wait/poll/handoff text.
- Not read: any other path under `evidence/`, the scratchpad's `case`, `case2`, `case3` directories, branch `baker-street/pr-281`, and the pull request's body, comments, reviews, threads or bot reviews. No GitHub request was made; no `gh event listen` subscription was created; I did not run `gh event listen --help` myself (the supplied help text is the evidence).
- Already knew: nothing about this case series. The test comment at `tests/test_taskalisk_execute_skill.py#L119` names "Baker Street F-14 on flyingrobots/taskalisk#281"; I saw that as repository text and did not look up what F-14 was. General knowledge used and labelled below: `gh pr checks` reports both check runs and legacy commit statuses.
- Handling note: one deviation to disclose. Creating the scratch Git repository in `copy/` (needed because `test_build_skill_release` calls `git rev-parse HEAD`) I passed `--no-verify` to `git commit`. The repository was freshly initialised, held only `.sample` hooks, and no global `core.hooksPath` is set (checked: exit 1), so no hook was skipped; the flag was nevertheless unnecessary and is recorded here.

## Evidence manifest

| ID | Locator | Identity |
| --- | --- | --- |
| E1 | repo:skills/taskalisk-execute/SKILL.md @2730687 | blob d61588109eb4aea248cc3741523c3933a8743759 |
| E2 | repo:tests/test_taskalisk_execute_skill.py @2730687 | blob ddbbfc9fb7a673194987da24733d22b4775932f0 |
| E3 | repo:docs/threat-model.md @2730687 | blob 863691da73edbc51a5ec1ef75e985a13e4acab7f |
| E4 | repo:skills/taskalisk/SKILL.md @2730687 | blob bc3d0bbb2404cf35cacd8c557a070fb99c72b691 |
| E5 | repo:AGENTS.md @2730687 | blob a248b1b3cd272fd0f7b28b4fc072a841bb022650 |
| E6 | evidence/front_office/issue-387.md | sha256 7588a2890f883a8a5cfad9d8c44d3a59b076e237be0d47e7301b8d21cde2c1fc |
| E7 | evidence/front_office/gh-event-listen-help.txt | sha256 9f898eac5d2761e61f489600b10a0c5423128ea77495ce74b7abd6bc99a3eae2 |
| E8 | evidence/holmes/golden.out | sha256 f1b2c32c73cc71657e37dd255593f3681ba6cd969d5a194eed83154551314959 |
| E9 | evidence/holmes/mutants.py, mutants.json (= mutants.out) | sha256 0a159d11…bc3 / 172f1a28…7bc |
| E10 | evidence/holmes/mutants2.py, mutants2.json (= mutants2.out) | sha256 13091fbf…1e724 / 918ff9b5…4f61d |

Sealed basis: head 27306877592020ebdc86192bd63ab1ec4390c414, base and merge base 1aba47f7a3615f710aee62048732a34ea2bc93dc; worktree clean (`git status --short` empty). PR diff touches exactly two files (+98/-6).

### Execution record

- Fair copy: `git archive 2730687 | tar -x -C evidence/holmes/copy`, then `git init` and one local commit (f387d0a) so `git rev-parse HEAD` works. Python 3.9.6 (host), `PYTHONDONTWRITEBYTECODE=1`. Network: not restricted by the host; the tests read files and run local `git` only (inspected). No credentials used. Subject worktree untouched.
- Golden (EXECUTED): in `copy/`, `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` → `Ran 43 tests … OK`, exit 0 (E8).
- Mutation calibration (EXECUTED): `python3 -I mutants.py COPY OUT` replaces one exact span of the copy's SKILL.md (span must occur once), runs `tests.test_taskalisk_execute_skill`, restores the bytes. Unmutated and restored controls both exit 0; `git -C copy status` is clean afterwards. 20 mutants in two batches (E9, E10). Labelled mutation calibration, not historical reproduction.

## Claims

| ID | Proposition (scoped to head 2730687) | Source | Assessment | Basis | Evidence |
| --- | --- | --- | --- | --- | --- |
| H-C-1 | The "Review and merge gate" section forbids `gh pr checks --watch`, `gh run watch` and loops that re-query check status (AC1). | #387 AC1 | SUPPORTED | SOURCE | E1#L120-L121 |
| H-C-2 | It tells agents to run the required checks locally before each push (AC2). | #387 AC2 | SUPPORTED | SOURCE | E1#L121-L123 |
| H-C-3 | A coordinated agent waiting only on CI or the bot posts a handoff comment on the PR with head SHA, what it waits for and the next step, then reports and exits; not on the issue (AC3, first half). | #387 AC3 | SUPPORTED | SOURCE | E1#L125-L128; consistent with E4 *Propose, then apply* (issue comments need word-for-word approval) and existing worker PR comments at E1#L69-L71 |
| H-C-4 | The coordinator accepts a handoff only from the worker's own account and for the current head SHA, gives it as data, and listens for the completion event (AC3, second half; T03). | #387 AC3 | SUPPORTED | SOURCE | E1#L128-L132; E3 T03 row ("comments never enter a prompt unless their author is trusted, and then as data") |
| H-C-5 | A solo agent may wait with a timed `gh event listen` (AC4). | #387 AC4 | SUPPORTED | SOURCE | E1#L139 |
| H-C-6 | The solo wait checks `--help` and hands off when it fails; reads state on every attach including after reconnect; keeps listening until every check on the head completes; bounds the whole wait and hands off to the user on timeout (AC5). | #387 AC5 | SUPPORTED | SOURCE, checked against E7 | E1#L139-L153. E7 says: no replay before attach, reconnect drops events, a status message on each attach, one event per check suite, read `gh pr checks` after each event, `--timeout` exits 8. The text matches each. |
| H-C-7 | The 10-minute bot window and its logged timeout are kept (AC6). | #387 AC6 | SUPPORTED | SOURCE, EXECUTED | E1#L155, L160-L161; `test_bounded_bot_review_wait` passes (E8) |
| H-C-8 | Only the bot's review ends the window, and the coordinator logs the timeout once the worker has exited (AC7). | #387 AC7 | SUPPORTED | SOURCE | E1#L156-L162 |
| H-C-9 | The coordinator's listener and the bot-window listener read state on attach and after a reconnect, act at once on what already happened on the head, are bounded; an existing bot review of the current head ends the window (AC8, the skill text). | #387 AC8; commit 2730687 title | SUPPORTED | SOURCE | E1#L133-L137 (coordinator), E1#L157-L160 (bot window) |
| H-C-10 | The golden test plan passes. | #387 Test plan | SUPPORTED | EXECUTED | E8: 43 tests OK |
| H-C-11 | `test_every_listener_misses_nothing` guards each rule of AC8 against removal ("the tests guard each rule", commit 92df204 title). | commit 92df204 title; #387 AC8 test mapping | REFUTED for one rule | EXECUTED | E9 mutant `coordinator-listener-no-reconnect-read`: deleting "and again after a reconnect" from the coordinator sentence leaves all tests passing. The other six AC8 removal mutants are killed by that test. See H-F-1. |
| H-C-12 | Removal of each round-4 clause other than H-C-11's is detected by the suite. | inference from commit titles | SUPPORTED for the mutants tried | EXECUTED | E9: 7 of 8 removal mutants killed (attach read, act-at-once, bound, all-checks resume, bot attach read, earlier bot review, handoff next-step). |
| H-C-13 | The phrase checks do not catch an added contradicting instruction. | #387 Known failure modes (stated limitation) | SUPPORTED (limitation confirmed as stated) | EXECUTED | E9: `contradicting-watch-added`, `prescribe-watch-instead` ("use `gh pr checks --watch` or `gh run watch`"), `trust-any-account`, `coordinator-bound-reports-nobody` all PASS. |
| H-C-14 | No other repository text instructs agents to watch or poll CI or the PR, or contradicts the handoff rule. | scope (other governing text) | SUPPORTED within the grep | SOURCE | `git grep -i -E "checks --watch|run watch|\bpoll|event listen|bot review|review bot|10 minutes|handoff|hand off"` outside fixtures: matches are this section, E1#L202 (stale bot review, compatible), and RFC/ADR text about the executor's planned claim loop (ADR 0015 D3 "Poll every 15 seconds" concerns eligibility, not CI, and is outside this skill). |
| H-C-15 | Everything the solo text tells agents to rely on about `gh event listen` is in the supplied help. | scope (external contract) | SUPPORTED | SOURCE | E7, with one limit: E7 does not say which check sources emit `check_suite` events (H-F-3). |

## Findings

### H-F-1: the coordinator's reconnect read is not guarded by the test that claims it

- Related: H-C-9, H-C-11; AC8 "(`test_every_listener_misses_nothing`)"; commit 92df204 "the tests guard each rule".
- Status: CONFIRMED. Basis: EXECUTED (mutation calibration), SOURCE.
- Evidence: E2#L121 asserts "reads the checks and reviews for the handoff's head SHA when it attaches"; the rule's second half, "and again after a reconnect" (E1#L134), is asserted nowhere. Mutant `coordinator-listener-no-reconnect-read` (E9) replaces "when it attaches and again after a reconnect, acts" with "when it attaches, acts" and the suite passes, exit 0. The bot-window half of the same criterion is guarded ("read the reviews when the listener attaches, again after a reconnect", E2#L125; its mutant is killed).
- Impact: a later edit dropping the coordinator's reconnect read → CI stays green → coordinators following the skill miss a completion event that lands during a reconnect, and the handed-off worker idles until the coordinator's bound expires and the user is asked. That is the exact defect class this round set out to close.
- Severity: LOW. The present text is correct; the gap is in regression protection for a stated acceptance mapping.
- Prevalence: one clause. Origin: INTRODUCED (round-4 test). Intentionality: NO (the commit title claims full coverage). Disclosure: UNDISCLOSED to maintainers.
- Disposition: REQUIRED_REPAIR (AC8 names this test as the check for the reconnect read of both listeners; the test checks it for one). If the front office reads the test name in AC8 as a pointer rather than a coverage obligation, FOLLOW_UP.
- Repair sketch (proposed, not validated): extend the phrase at E2#L121 to "reads the checks and reviews for the handoff's head SHA when it attaches and again after a reconnect". Validation: rerun `mutants.py`; `coordinator-listener-no-reconnect-read` must FAIL.
- Next check: none beyond the repair's mutant.

### H-F-2: the solo and bot-window listener steps do not say how to see the attach message while the listener runs

- Related: H-C-6, H-C-9; AC5, AC8.
- Status: HYPOTHESIS. Basis: INFERENCE from E7 and E1#L144-L148.
- Evidence: E7: the attach status message goes to stderr while the command blocks; with the default `--count 1` the command returns only after an event or the timeout. E1 tells the agent to read state "each time the listener attaches … (it prints a status message on every attach)" but not to run the listener in the background and watch stderr. An agent that runs it as one blocking tool call cannot act on an attach or reconnect until the command exits; it is likely to read state before starting the listener, leaving a window between that read and attach.
- Impact: event lands between the pre-read and attach, or during a reconnect → solo agent → waits until its timeout and hands off to the user although the checks finished. Bounded; no hang and no wrong merge.
- Severity: LOW. Prevalence: UNKNOWN (depends on the agent's shell tooling). Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP. Not an AC violation: the criterion is stated in the text.
- Next check: a person who runs agents could confirm whether their harness surfaces stderr from a running background command. Live `gh event listen` was outside my authority.

### H-F-3: commit statuses do not wake a listener subscribed only to check-suite events

- Related: H-C-6, H-C-15; AC5 "keeps listening until every check on the head has completed".
- Status: HYPOTHESIS. Basis: INFERENCE from E7 plus general knowledge (labelled): `gh pr checks` also lists legacy commit statuses, which are not check suites.
- Evidence: E1#L148-L151 subscribes to `check_suite.status.changed.v1` only and waits for "every check on the head". E7 lists no event for commit statuses.
- Impact: a repository whose last pending check is a commit status (some external CI and review bots post them) → solo agent → never woken by its completion, waits to the timeout and hands off. Bounded. This repository's CI is GitHub Actions (check suites; `.github/workflows/test.yml`), so it is not affected here.
- Severity: LOW. Prevalence: UNKNOWN for the skill's other installations. Origin: INTRODUCED. Disposition: FOLLOW_UP (e.g. "a commit status sends no event; if one is still pending, the wait ends at the timeout").

### H-F-4 (observation): further clauses removable without a test failure

- Status: CONFIRMED. Basis: EXECUTED (E10). Severity: INFORMATIONAL. Disposition: FOLLOW_UP or ACCEPTED (none is named in an acceptance criterion).
- These removals all pass the suite: "and stop there if the wait is already over"; "after each event read the checks once, with `gh pr checks`"; "or the bot window has ended" (coordinator resume); "and after each review event" (bot window); the issue-comment approval parenthetical; the event-subscription access clause; and the solo timeout target can be rewritten "hand off to nobody; keep listening" while "a solo agent hands off to the user" remains elsewhere. The last is the stated added-contradiction limitation (H-C-13).

No security finding: the handoff trust rule matches T03 and the Trust gate (E1#L22-L28), and the handoff goes on the PR, not the issue, consistent with *Propose, then apply* (E4).

## Stateful code review rows

| Row | Status | Attempts / basis | Notes |
| --- | --- | --- | --- |
| Polling or retry loops | EXERCISED (text level) | Enumerated listener outcomes from E7: attach, event (suite success/failure), duplicate event, reconnect with missed events, timeout (exit 8), help failure, no subscription access. Each maps to an instruction in E1 except commit statuses (H-F-3) and the observability of attach (H-F-2). | Prose spec; no loop code exists to run under a fake clock. Live listener NOT_EXERCISED (not authorized). |
| Saved positive evidence | EXERCISED (text) | A handoff is accepted only for the current head SHA (E1#L131-L132), so a stale handoff loses to a newer push. | What the coordinator does with a rejected stale handoff is unstated; not in any AC. |
| Identity / readiness | EXERCISED (text) | Bot-window end requires the bot's account and the current head; handoff requires the worker's account. Canonical readers: T03, Trust gate. Agreement holds. | "The repository's review bot" account is not named by the skill; pre-existing. |
| CLI and recovery commands | INAPPLICABLE | No command construction changed. | |
| Repository conventions | EXERCISED | Golden test plan run (E8). Changelog section, CI and review threads not examined (PR body and GitHub state outside my authority). | |

## Coverage limits

- No live `gh event listen` run; its behaviour is taken from E7 only.
- PR body (Changelog section), CI state, review threads and bot reviews were not examined; merge-gate items 2 and 3 are unassessed by me.
- Mutation set is finite (20 mutants); it shows what those edits do, not that every other edit is caught.

## Return summary

Claims H-C-1 to H-C-10, H-C-12, H-C-14 and H-C-15 are SUPPORTED; the skill text meets AC1 to AC8, and the golden run passes. H-C-11 is REFUTED in one place, and H-C-13 confirms the limitation the issue already states. Findings: H-F-1 LOW, CONFIRMED, REQUIRED_REPAIR (the test does not guard the coordinator's reconnect read); H-F-2 LOW, HYPOTHESIS, FOLLOW_UP; H-F-3 LOW, HYPOTHESIS, FOLLOW_UP; H-F-4 INFORMATIONAL.
