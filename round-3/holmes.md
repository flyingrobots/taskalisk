# HOLMES — initial inquiry and fresh blind code pass

Case `BS-2026-12-07-taskalisk-pr-281-r3`, round 3 of series `github:flyingrobots/taskalisk/pull/281`. Head `c9463582f23dd858617ef51ea9081728efc40dd7`, base `1aba47f7a3615f710aee62048732a34ea2bc93dc`. Written 2026-12-07, around 11:40Z.

The prose is careful and the tests pass. One paragraph learned the lesson about lost events and the next paragraph did not.

## 1. Reading and execution basis

### What I read

- My role packet: `packets/holmes.md`, in full.
- `evidence/front_office/issue-387.md` (sha256 `c53b581c2eaae5845452504ece447a4e48a6c4c7d693648c28733c1e4050b4fa`).
- `evidence/front_office/gh-event-listen-help.txt` (sha256 `9f898eac5d2761e61f489600b10a0c5423128ea77495ce74b7abd6bc99a3eae2`) and `gh-version.txt` (gh 2.106.0).
- `evidence/front_office/pr-state-read1.json`: I read only head and base OIDs, `isDraft`, `mergeable`, `reviewDecision`, the `reviewRequests` count, `statusCheckRollup` names, types and states, and `body`. That file was retrieved at 2026-12-07T11:33:47Z (`retrieved-at.txt`). I also read `prepare-header.txt`.
- The subject at the head:
  - `skills/taskalisk-execute/SKILL.md` in full (blob `8c7f4cd71a90e1ea64c3f0c72b567012a8160e99`, sha256 `9ba1ae92…ed76`).
  - `tests/test_taskalisk_execute_skill.py` in full (blob `eea563d25603497648541557dbdcd0cd34991db0`).
  - `docs/threat-model.md` §3–§5 and C1, C6–C8, C11–C14 (blob `863691da73edbc51a5ec1ef75e985a13e4acab7f`).
  - `skills/taskalisk/SKILL.md`: *Propose, then apply* (L700–L716) and Doctrine 9 (L261–L300) (blob `bc3d0bbb2404cf35cacd8c557a070fb99c72b691`).
  - `AGENTS.md` (blob `a248b1b3cd272fd0f7b28b4fc072a841bb022650`).
  - Grep hits for polling and waiting text in the repository, including `docs/decisions/0015-task-claiming.md` L18.
- Git data: `git log` and `git diff` for `1aba47f..c946358` and for the round-3 delta `359fc09..c946358`.

### What I did not read (separation)

I did not open:

- `evidence/watson`, `evidence/moriarty` or `evidence/checker`;
- `evidence/front_office/pr-threads-read1.json`, which holds review threads;
- any scratchpad directory outside `case3/subject`, `case3/evidence/front_office` and my own write directory;
- `../case` or `../case2`;
- anything named baker-street, or the branch `baker-street/pr-281`;
- the pull request's comments, reviews, threads or bot reviews.

I ran no `gh` command at all, so I did not run `gh event listen --help` either; I used the saved help text. I made no network writes and no pushes.

### Prior knowledge

I know GitHub's general model of check suites, check runs and commit statuses, and how agent shells run blocking commands. Where a finding relies on that knowledge, it is labelled INFERENCE.

### Executions (EXECUTED, preserved under `evidence/holmes/`)

| ID | Command and working directory | Result | Artifact |
| --- | --- | --- | --- |
| X1 | `git clone -q --shared ../../../subject clone; git checkout --detach c946358…` in `copy/` | clone at head, clean | `copy/clone` |
| X2 | `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` in `copy/clone` | `Ran 42 tests … OK`, exit 0 | `golden-head.out` |
| X3 | `python3 -m unittest discover -s tests` in `copy/clone` | `Ran 182 tests … OK (skipped=1)`, exit 0 | `full-suite.out` |
| X4 | `python3 -I scripts/mutants.py copy/head copy/mutants`. `copy/head` is a `git archive` of the head. | 5 deletion mutants killed, 4 contradiction mutants survived | `mutants-result.json`, `copy/mutants/*.log`, `scripts/mutants.py` |
| X5 | `git archive` of each round's red and green commit, then the skill test module on each | every red commit exits 1, every green commit exits 0 | `redgreen-result.txt`, `copy/redgreen/*.log` |

_Table 1. Executions performed in this inquiry, with their results and saved artifacts._

Environment and isolation:

- Python 3.9.6 on macOS.
- No sandbox: I ran on the host user account with network available but unused. The tests are the repository's own pure-Python structural tests; the front office reviewed them, and they read files and run local `git`.
- No credentials were used. Nothing was deleted.

## 2. Claims

The base `SKILL` below is `repo:skills/taskalisk-execute/SKILL.md@8c7f4cd71a90e1ea64c3f0c72b567012a8160e99`.

### H-C-1: acceptance criterion 1, no polling

**Proposition.** The section forbids `gh pr checks --watch`, `gh run watch` and loops that re-query check status, and `test_no_ci_polling_handoff` checks this.

**Assessment.** SUPPORTED. Basis: SOURCE and EXECUTED (X2, X4 `drop-*`).

**Evidence.** SKILL#L120-L121.

**Limits.** The prose says "loops that re-query check status *on a schedule*", which is narrower than the issue's wording. "Never poll CI or pull-request state" in L120 covers the rest. The test checks that the phrases are present, not that nothing contradicts them (see H-F-3).

### H-C-2: acceptance criterion 2, local checks before each push

**Proposition.** The section tells agents to run the repository's required checks locally before each push.

**Assessment.** SUPPORTED. Basis: SOURCE and EXECUTED (X4 `drop-local-checks` killed).

**Evidence.** SKILL#L121-L123.

### H-C-3: acceptance criterion 3, coordinated handoff

**Proposition.** A coordinated worker that is only waiting posts a handoff on the pull request, giving the head SHA, what it waits for and the next step, and then exits. It does not post on the issue.

**Assessment.** SUPPORTED. Basis: SOURCE and EXECUTED.

**Evidence.** SKILL#L125-L128. This agrees with *Propose, then apply* (`skills/taskalisk/SKILL.md#L703-L708`, where a comment is an issue write that needs approval of its exact text) and with Worker lifecycle step 6 (SKILL#L69-L71, PR comments after each push).

**Limits.** "Never on the issue" is carried by a parenthetical reason, "(An issue comment would need the user's approval…)", not by an explicit prohibition. The test is `assertNotIn("handoff comment on the issue")`, which only rejects that one phrase.

### H-C-4: acceptance criterion 3, trust in the handoff

**Proposition.** The coordinator accepts a handoff only from the worker's own account and for the current head SHA, and passes it to the agent as data (T03).

**Assessment.** SUPPORTED. Basis: SOURCE and EXECUTED (X4 `drop-owner-check` killed).

**Evidence.** SKILL#L130-L132. Threat model T03 (`docs/threat-model.md#L87`) and C12 (identity bound by login).

**Limits.** Under C14 with the ADR 0015 publisher, PR writes go out under the publisher's credential, so "the worker's own account" may be one account shared by all workers. The rule still excludes strangers, which is the threat T03 names. Telling one worker from another then rests on the pull request and its head SHA. I rate this INFORMATIONAL and raise no finding.

### H-C-5: acceptance criterion 3, the coordinator listens

**Proposition.** The coordinator listens for the completion event.

**Assessment.** SUPPORTED. Basis: SOURCE.

**Evidence.** SKILL#L128-L130.

**Limits.** The coordinator's implementation is out of scope.

### H-C-6: acceptance criterion 4, solo wait

**Proposition.** A solo agent may wait with a timed `gh event listen`.

**Assessment.** SUPPORTED. Basis: SOURCE.

**Evidence.** SKILL#L134.

### H-C-7: acceptance criterion 5, the solo CI wait misses nothing

**Proposition.** The solo wait:

- checks `gh event listen --help` and hands off on failure;
- reads state on every attach, including after a reconnect;
- keeps listening until every check on the head has completed;
- bounds the whole wait and hands off to the user on timeout.

**Assessment.** SUPPORTED as text. Basis: SOURCE, EXECUTED (X4 `drop-reconnect-read` and `drop-solo-timeout-handoff` killed) and INFERENCE.

**Evidence.** SKILL#L134-L148, checked against `gh-event-listen-help.txt`:

- events are not replayed and the stream reconnects without delivering missed events;
- a status message is printed on each attach;
- there is one event per check suite;
- `--timeout` exits with status 8.

**Limits.** How an agent actually performs the attach-time read is a hypothesis (H-F-2). Commit statuses are a hypothesis (H-F-4).

### H-C-8: the help text agrees with the skill's facts

**Proposition.** The facts the skill states about `gh event listen` agree with the gh 2.106.0 help: no replay, no delivery while disconnected, a status message on every attach, one event per check suite, github.com only, and a limited number of subscriptions.

**Assessment.** SUPPORTED. Basis: SOURCE.

**Evidence.** `gh-event-listen-help.txt`, the paragraphs on attach, reconnection, check suites and subscriptions.

### H-C-9: `gh event listen` is a preview command

**Proposition.** "It is a GitHub CLI preview command" (SKILL#L135).

**Assessment.** UNRESOLVED. Basis: NONE.

**Evidence.** The supplied help text does not say "preview".

**Limits.** The claim may be true elsewhere, for example in release notes, which I did not read. It is harmless: the `--help` probe works whether or not the command is a preview.

### H-C-10: acceptance criterion 6, the bot window

**Proposition.** The 10-minute bot-review window and its logged timeout are kept.

**Assessment.** SUPPORTED. Basis: SOURCE and EXECUTED (`test_bounded_bot_review_wait`).

**Evidence.** SKILL#L150-L155.

### H-C-11: acceptance criterion 7, ending the bot window

**Proposition.** Only the bot's review ends the window, and the coordinator logs the timeout once the worker has exited.

**Assessment.** SUPPORTED as text. Basis: SOURCE and EXECUTED (X4 `drop-coordinator-logs-timeout` killed).

**Evidence.** SKILL#L151-L155.

**Limits.** A bot review that arrives before the listener attaches is not covered (H-F-1).

### H-C-12: the golden test plan passes

**Proposition.** `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` passes 42 tests at the head, as the PR body says.

**Assessment.** SUPPORTED. Basis: EXECUTED (X2).

**Evidence.** `golden-head.out`. The full offline Python suite also passes (X3).

**Limits.** I did not run the Rust suite. The PR changes no Rust.

### H-C-13: each fix landed as a red test first

**Proposition.** Each review fix landed as a red test commit before its fix, as the PR body says.

**Assessment.** SUPPORTED. Basis: EXECUTED (X5).

**Evidence.** The red commits `91cc354`, `efe57b8`, `648ba52` and `a33f988` each exit 1 on the new assertions. Their green commits `3c810cd`, `1dea233`, `359fc09` and `c946358` each exit 0. The first commit, `4d7c7d7`, had no separate red commit.

### H-C-14: the change is limited to two files

**Proposition.** Only the skill text and its structural test change.

**Assessment.** SUPPORTED. Basis: SOURCE.

**Evidence.** `git diff --stat 1aba47f..c946358` shows two files changed, 74 insertions and 6 deletions.

### H-C-15: the PR body has a valid changelog section

**Proposition.** The PR body has a valid `## Changelog` section.

**Assessment.** SUPPORTED. Basis: SOURCE and REPORTED (CI check "Changelog section in the pull request body" SUCCESS).

**Evidence.** The `pr-state-read1.json` body contains `- Changed: … (flyingrobots/taskalisk#387).`

### H-C-16: the repository merge gate holds

**Proposition.** The repository merge gate holds at the head.

**Assessment.** UNRESOLVED. Basis: REPORTED.

**Evidence.** `pr-state-read1.json` at 11:33:47Z:

- Four check runs were `IN_PROGRESS`: Rust workspace, Rust native runner (macOS), Rust planning bounds and Mermaid golden diagrams.
- `reviewDecision` was `CHANGES_REQUESTED`.
- `reviewRequests` had 0 entries.

**Limits.** I did not read the review threads, by separation. The front office must determine the thread count and the final CI state.

### H-C-17: no other repository text contradicts the rule

**Proposition.** No other agent-facing text in the repository tells agents to poll CI or watch checks.

**Assessment.** SUPPORTED within grep scope. Basis: SOURCE.

**Evidence.** A grep for `pr checks`, `run watch`, `--watch`, `poll`, `review bot` and `event listen` across `*.md`, `*.py` and `*.yml`, excluding RFCs and the changelog.

**Limits.** ADR 0015 D3 ("Poll every 15 seconds") governs the Taskalisk executor binary, which is excluded from scope, not agents that follow the skill.

## 3. Findings

### H-F-1: the bot-review window can miss a review submitted before the listener attaches, or during a reconnect

| Field | Value |
| --- | --- |
| Related | H-C-10, H-C-11, acceptance criterion 7; the `gh event listen` contract |
| Status | CONFIRMED (the textual omission) |
| Basis | SOURCE and INFERENCE |
| Severity | MODERATE |
| Prevalence | UNKNOWN |
| Origin | INTRODUCED |
| Intentionality | NO (no stated intent) |
| Disclosure | UNDISCLOSED to maintainers and agents |
| Disposition | REQUIRED_REPAIR |

**Evidence.**

- SKILL#L150-L155: "measured by the coordinator or by a single timed event listener … after each review event, read the reviews … If nothing arrives, log the timeout explicitly in a pull request comment and continue."
- The help text: "Earlier events are not replayed … read the current state of the pull request once the message is printed", and "Events that happen while it is disconnected are not delivered."
- By contrast, the solo CI paragraph (SKILL#L139-L143) does require a read on every attach. Nothing in the bot paragraph does.

**Impact.**

- **Trigger:** the bot submits its review after the undraft and before `gh event listen` attaches, or while the stream is disconnected.
- **Affected:** a solo agent, or a worker that measures the window itself.
- **Consequence:** no review event arrives, and the listener runs to its 10-minute timeout. The agent then posts a false "bot timed out" comment and continues. Findings that live only in the review body are never fixed. They would not be caught later either: the merge gate counts unresolved threads and open review requests, not review bodies or review decisions (SKILL#L158-L160).

**Why REQUIRED_REPAIR.** The issue requires that only the bot's review ends the window. A bot review that happened but was never seen leaves the window to time out instead of ending it. That is a wrong action by a named audience (the agent posting a false log) and a violation of the issue's own aim that the wait misses nothing.

**Severity rationale.** The impairment is bounded: the agent misses findings and posts a false record, but there is no compromise.

**Prevalence.** Bots usually take longer to review than a listener takes to attach, so the race window is small. A reconnect gap, however, has no bound.

**Decision relevance.** This is a repair for this change: one sentence of skill text and one phrase assertion.

**Proposed repair (H-R-1, type DOC and TEST, scope THIS_CHANGE).** Add to the bot-window paragraph: "Read the reviews each time the listener attaches, including after a reconnect; if the bot has already reviewed, the window is over." Add `self.assertIn("read the reviews each time the listener attaches", s)` to `test_bot_window_has_an_owner`. Validation: PROPOSED.

**Next check.** Watson or Moriarty may judge whether a careful reader would carry the CI paragraph's attach rule over to the bot window. If so, the severity may drop to LOW, but the literal omission remains.

### H-F-2: the attach-time read is hard to perform with a blocking shell, so the solo CI wait can time out spuriously

| Field | Value |
| --- | --- |
| Related | H-C-7, acceptance criterion 5 |
| Status | HYPOTHESIS |
| Basis | INFERENCE (agent tool behaviour is not in the case evidence) |
| Severity | LOW |
| Prevalence | UNKNOWN |
| Origin | INTRODUCED |
| Intentionality | NO |
| Disclosure | UNDISCLOSED |
| Disposition | FOLLOW_UP |

**Evidence.** The listener prints its attach message on stderr while it blocks, and by default it exits after the first event (help text, `--count` default 1). An agent that runs it as a foreground command sees the attach message only after the command exits. The natural pattern is to read state and then start the listener, which leaves a gap between the read and the attach.

**Impact.**

- **Trigger:** the last check suite completes in that gap.
- **Affected:** a solo agent.
- **Consequence:** the agent waits for the whole timeout and hands off to the user although CI is done. This is a liveness cost only: handing off is the safe direction, and no wrong merge follows.

**Next check.** Decide whether the skill should say how to run the listener, for example in the background with the attach-time read taken when the status line appears. Alternatively, it could read state once after a timeout (exit 8) before handing off, which is not polling.

### H-F-3: the structural tests do not detect contradicting text added to the skill

| Field | Value |
| --- | --- |
| Related | H-C-1, H-C-3, H-C-4, H-C-7 |
| Status | CONFIRMED |
| Basis | EXECUTED (X4) |
| Severity | LOW |
| Prevalence | applies to every phrase check in the module |
| Origin | PRE_EXISTING (the test style) |
| Intentionality | YES |
| Disclosure | DISCLOSED to maintainers (issue #387, test plan: "the phrase checks catch removal of the rule, not addition of a contradicting one") |
| Disposition | FOLLOW_UP |

**Evidence.** Four mutants pass all 13 tests in the module, each by adding a sentence while keeping every checked phrase:

- `add-watch-instruction` adds "When in doubt, wait with `gh pr checks --watch`."
- `add-issue-handoff` also posts the handoff as an issue comment.
- `add-any-account-handoff` accepts a handoff from any account.
- `add-per-listener-timeout` gives each listener its own fresh timeout.

All five deletion mutants were killed, each by the intended assertion (`copy/mutants/drop-*.log`).

**Impact.** A later edit could reintroduce a watch command or a weaker trust rule without failing CI. The issue discloses and accepts this, so it does not affect this decision.

### H-F-4: commit statuses produce no check-suite event, so the solo wait can time out on them

| Field | Value |
| --- | --- |
| Related | H-C-7 |
| Status | HYPOTHESIS |
| Basis | INFERENCE from GitHub's model, which is outside the supplied help |
| Severity | LOW |
| Prevalence | none in this repository (every rollup entry in `pr-state-read1.json` is a `CheckRun`); the skill is generic and applies to other repositories |
| Origin | INTRODUCED |
| Intentionality | NO |
| Disclosure | UNDISCLOSED |
| Disposition | FOLLOW_UP |

**Evidence.** The skill waits on `check_suite.status.changed` events and then reads `gh pr checks`, which also lists commit statuses (SKILL#L143-L146). The help text lists no event type for commit statuses.

**Impact.**

- **Trigger:** a repository whose required check is a legacy commit status that finishes last.
- **Affected:** a solo agent.
- **Consequence:** no event wakes the listener, the wait times out, and the agent hands off spuriously. This is a liveness cost only.

### H-F-5: the skill does not say what to do when `gh event listen` itself fails at run time

| Field | Value |
| --- | --- |
| Related | H-C-7 |
| Status | CONFIRMED (the omission) |
| Basis | SOURCE |
| Severity | LOW |
| Prevalence | UNKNOWN |
| Origin | INTRODUCED |
| Intentionality | NO |
| Disclosure | UNDISCLOSED |
| Disposition | FOLLOW_UP |

**Evidence.** SKILL#L135-L139 covers two cases: `--help` fails, or the account has no access to subscriptions. It does not cover a nonzero exit other than 8 during the wait, such as the subscription limit being reached, an authentication or network error, or a non-github.com host.

**Impact.** An agent left without guidance might improvise; the no-polling rule at L120 constrains what it can do. The fix is the phrase "any other listener failure: hand off".

## 4. Stateful code review coverage

| Row | State | Notes |
| --- | --- | --- |
| Polling or retry loops | NOT_EXERCISED at run time; source analysis only | No live subscriptions were authorized. Outcomes enumerated from the help text: event, duplicate event, attach, reconnect gap, timeout (exit 8), other failure, help failure. Covered: duplicate events (harmless because state is re-read), reconnect and attach (H-C-7), timeout (H-C-7). Gaps: the bot attach read (H-F-1), other failures (H-F-5), statuses (H-F-4). The wait is prose, not code, so a controlled-clock run is not possible without an implementation, which is out of scope. |
| Saved positive evidence | EXERCISED by source | The saved handoff comment is weighed against a newer head: it is accepted only "for the pull request's current head SHA" (SKILL#L131-L132). The newer head dominates. |
| Identity and readiness decisions | EXERCISED by source | Handoff author identity checked against T03, C12 and C14 (H-C-4). Bot identity: "the bot's review", the repository's review bot, which the skill does not otherwise define (unchanged from before). |
| CLI and recovery commands | INAPPLICABLE | No generated commands or parser; the skill names fixed commands only. |
| Repository conventions | EXERCISED | Golden and full Python suites pass (X2, X3). Changelog section present (H-C-15). No machine-local paths, checked by `test_no_machine_local_paths`. The merge gate is not established (H-C-16). |

_Table 2. Coverage of the stateful code review rows for this change._

## 5. Coverage limits and next checks

- I did not examine review threads, the CI final state or the Baker Street decision for the merge gate. That is the front office's job.
- The coordinator's implementation is out of scope.
- I did not verify the "preview" claim (H-C-9).
- **Suggested next checks:**
  - confirm or contest H-F-1's severity with a second reader;
  - the front office reads the thread count and CI after the in-progress runs complete.

## 6. Handling events

None of the subject, issue or help text attempted to redirect this inquiry.
