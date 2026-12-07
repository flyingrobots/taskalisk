# HOLMES — BS-2026-12-07-taskalisk-pr-281-r1 (triage, initial inquiry)

The text is careful about the event stream. It is less careful about the rule it sits under.

## Reading basis

- Basis: SOURCE inspection and INFERENCE only. Nothing was executed: no tests, no `gh`, no network. The subject worktree was not modified.
- Read in full: the packet (shared rules, records, Holmes brief, case header); `git diff 1aba47f..3c810cd`; `git log --oneline 1aba47f..3c810cd` (4d7c7d7, d7d0161 merge of main, 91cc354, 3c810cd); `skills/taskalisk-execute/SKILL.md` and `tests/test_taskalisk_execute_skill.py` at head.
- Read in part: `skills/taskalisk/SKILL.md` (the *Propose, then apply* rule at L702-L711 and other mentions); `AGENTS.md`; `CONTRIBUTING.md` L13, L55, L62; `tests/test_build_skill_release.py` (lines mentioning the skill).
- Searched with `git grep` across the repository (excluding fixtures) for: never poll, poll forever, poll/polling, gh pr checks, gh run watch, --watch, event listen, 10 minutes, review bot, bot review, handoff, hand off, CI is green, wait for the bot, bounded wait. The only workflow hits are in the changed section and its test. The `poll`/`handoff` hits in docs/decisions, docs/rfc and the threat model concern the executor's claim protocol (out of scope) and do not contradict the change.
- External evidence, by SHA-256:
  - `case/evidence/front_office/issue-387.md`: 4432f13cddeef1754c0957c10e92e85936e801d3d679869b4ad97e31f8476588
  - `case/evidence/front_office/gh-event-listen-help.txt` (gh 2.106.0): b3fe06fe5813847c1b451a00618347fa2032143755c59bca46316b4a5ecfc592
- Not read: the other files in `case/evidence/front_office/` (the front office's test-run outputs). They were not assigned to me, and I make no claim about test results.
- Prior knowledge: general familiarity with the GitHub CLI. I did not rely on it for any assessment below. Where the saved help text is silent, the claim is UNRESOLVED.

Citations use `repo:path#Lstart-Lend@3c810cd10207880b169d856383696601a30b682b`, abbreviated below as `@HEAD`. Help text lines are quoted from the saved file named above.

## Claims

### Claims in the skill prose

**H-C-1.** The section forbids `gh pr checks --watch`, `gh run watch` and loops that re-query check status.
- Source: the skill; issue AC1. Assessment: SUPPORTED. Basis: SOURCE.
- Evidence: repo:skills/taskalisk-execute/SKILL.md#L120-L121@HEAD.
- Limits: the test guards the two command names but not the "loops" clause (see H-C-12).

**H-C-2.** Agents run the repository's required checks locally before each push.
- Source: the skill; AC2. Assessment: SUPPORTED. Basis: SOURCE.
- Evidence: SKILL.md#L121-L123@HEAD. This agrees with the existing Worker lifecycle step 5 (SKILL.md#L65-L68@HEAD).

**H-C-3.** A coordinated agent that is only waiting on CI or the bot posts a handoff comment naming the PR, the head SHA, what it waits for and the next step, and then exits. The coordinator listens for the completion event.
- Source: the skill; AC3. Assessment: SUPPORTED as text. Basis: SOURCE.
- Evidence: SKILL.md#L125-L129@HEAD.
- Limits: the comment is placed "on the issue", which conflicts with *Propose, then apply* (H-F-1). The Coordinator rules section (SKILL.md#L163-L193@HEAD) does not mention listening for handoffs. The issue scopes the listener out ("contract only") and discloses the risk of idle handoffs, so this is disclosed and not a finding.

**H-C-4.** An agent working alone may wait with `gh event listen` and a timeout.
- Source: the skill; AC4. Assessment: SUPPORTED. Basis: SOURCE.
- Evidence: SKILL.md#L131@HEAD. The help text documents `--timeout` and its exit status 8.
- Limits: the skill does not say what to do when the timeout fires during a CI wait (H-F-2).

**H-C-5.** "It is a GitHub CLI preview command."
- Source: the skill (SKILL.md#L132@HEAD); the test comment (tests/test_taskalisk_execute_skill.py#L85-L86@HEAD, "a preview command that older GitHub CLIs lack"), and the test asserts the word "preview" (L88).
- Assessment: UNRESOLVED. Basis: SOURCE (the help text is silent).
- Reasoning: the saved gh 2.106.0 help text never says "preview", "beta" or "experimental". It does say that events are only available on github.com. The evidence neither supports nor refutes the claim. See H-F-5.

**H-C-6.** If `gh event listen --help` fails, or the account has no access to event subscriptions, the agent does not wait and hands off.
- Source: the skill; AC5 part (a). Assessment: SUPPORTED as text. Basis: SOURCE.
- Evidence: SKILL.md#L132-L134@HEAD.
- Limits: the help text names two more ways the command can fail after `--help` succeeds. First, "Events are only available for pull requests on github.com, not on GitHub Enterprise Server or GHE.com". Second, "each account can have a limited number of [subscriptions]". Neither is named. "No access to event subscriptions" covers them only loosely (H-F-4).

**H-C-7.** "The listener does not replay events from before it attached."
- Assessment: SUPPORTED. Basis: SOURCE.
- Evidence: the help text says "Earlier events are not replayed: only events that happen after that are delivered".

**H-C-8.** The agent reads the current state once the listener has attached, and stops there if the wait is already over.
- Source: the skill; AC5 part (b). Assessment: SUPPORTED for the first attach. Basis: SOURCE.
- Evidence: SKILL.md#L135-L136@HEAD. The help text: "A status message is printed each time the event stream is attached … read the current state of the pull request once the message is printed".
- Limits: the help requires this read after *each* attach ("If the event stream breaks, the command reconnects. Events that happen while it is disconnected are not delivered."). The skill's singular "once the listener has attached" does not cover reconnects, or a listener that is relaunched (H-F-3).

**H-C-9.** "Each check suite sends its own `com.github.pull_request.check_suite.status.changed.v1` event."
- Assessment: SUPPORTED. Basis: SOURCE.
- Evidence: the help text: "each one sends its own event when it completes". The event type string matches the help text exactly.

**H-C-10.** After each event the agent reads the checks once, and keeps listening until every check suite on the head has completed.
- Source: the skill; AC5 part (c). Assessment: SUPPORTED as text, and consistent with the help text's advice ("read the pull request checks after each event"). Basis: SOURCE.
- Evidence: SKILL.md#L137-L139@HEAD.
- Limits:
  - With no bound or timeout action, this clause can wait indefinitely (H-F-2).
  - On its face, "read the checks once after each event, keep listening" is a loop that re-queries check status, and L121 forbids exactly that (H-F-6).
  - By default `gh event listen` exits after the first event ("--count int … (default 1)"). The skill names neither `--follow` nor `--count`, so "keep listening" means relaunching, which connects to H-F-3.

**H-C-11.** The bot gets a bounded window, 10 minutes by default, measured by the coordinator or by a single timed listener. If nothing arrives, the timeout is logged in a PR comment and the agent continues.
- Source: the skill; AC6. Assessment: SUPPORTED. Basis: SOURCE.
- Evidence: SKILL.md#L141-L145@HEAD.
- Limits: when the coordinator measures the window, the text does not say who posts the timeout comment (presumably the coordinator). Whether a bot's output reaches the listener depends on it arriving as a submitted review: the help text lists no PR-comment event. That is an unverified bot-behaviour question, recorded as a next check.

### Claims in the tests and the test plan

**H-C-12.** `test_no_ci_polling_handoff` guards AC1 to AC4.
- Assessment: partly SUPPORTED. Basis: SOURCE.
- Evidence: tests/test_taskalisk_execute_skill.py#L78-L82@HEAD asserts the phrases `gh pr checks --watch`, `gh run watch`, `required checks locally before each push`, `handoff comment`, `listens for the completion event` and `gh event listen`.
- Not guarded:
  - AC1's "loops that re-query check status".
  - AC3's head SHA, PR, next step, and "exit".
  - AC4's "timed" (no `timeout` assertion).
- The issue's test plan discloses that phrase checks catch removal of the rule, not contradictions.

**H-C-13.** `test_solo_event_wait_misses_nothing` guards AC5.
- Assessment: SUPPORTED for the three named parts (`gh event listen --help`, `hand off as a coordinated agent`, `once the listener has attached`, `every check suite on the head`). Basis: SOURCE.
- Evidence: tests/test_taskalisk_execute_skill.py#L84-L92@HEAD. It also asserts `preview` and the event type string, and asserts the absence of the old phrase "read the result once, after the event".
- Limits: the test name asserts "misses nothing". It checks the presence of phrases, not the reconnect or relaunch property (H-F-3).

**H-C-14.** `test_bounded_bot_review_wait` keeps AC6.
- Assessment: SUPPORTED. Basis: SOURCE.
- Evidence: tests/test_taskalisk_execute_skill.py#L72-L76@HEAD asserts "10 minutes" and the logged-timeout regex, and replaces "never poll forever" with "Never poll CI or pull-request state".

**H-C-15.** The release test is unaffected by the change.
- Assessment: SUPPORTED by inspection. Basis: SOURCE/INFERENCE.
- Evidence: `tests/test_build_skill_release.py` builds its own fixture skill text (L61-L66) and does not read the real SKILL.md wording.
- Limits: I did not run either test. Whether the test plan's golden command passes is not assessed here.

**H-C-16.** No other repository file states the old "wait for the bot … never poll forever" workflow, or a CI-watch instruction, that now contradicts the change.
- Assessment: SUPPORTED within the search terms listed above. Basis: SOURCE.
- Evidence: the `git grep` results. AGENTS.md "Merge gate" (L82-L94) and CONTRIBUTING.md L62 state the same three-part gate as SKILL.md#L147-L152@HEAD.

## Findings

### H-F-1. The handoff comment "on the issue" contradicts *Propose, then apply*

- Related: H-C-3; AC3; the *Propose, then apply* contract.
- Status: CONFIRMED. Basis: SOURCE.
- Evidence:
  - SKILL.md#L126-L128@HEAD: "Post a handoff comment on the issue … then report and exit."
  - SKILL.md#L16-L18@HEAD: "read its *Propose, then apply* rule first, because it governs every issue write below."
  - repo:skills/taskalisk/SKILL.md#L702-L711@HEAD: every write to an issue, including "a comment", runs "only after the user, the person who asked for the work rather than an agent that dispatched you, explicitly approves", and the approval covers the exact text.
  - repo:AGENTS.md#L36-L38@HEAD makes the same rule binding for issue writes.
- Impact: a coordinated worker is waiting on CI. It either posts an unapproved issue comment, breaking a binding repository rule, or it cannot post the handoff it is told to post. The handoff text contains a head SHA known only at that moment, so it cannot have been approved word for word in advance. The agent then stalls or exits with no handoff, and the coordinator has nothing to resume from. The audiences are coordinated workers and coordinators.
- Severity: MODERATE. The impairment is meaningful but bounded: a rule violation on a public write, or a lost handoff.
- Prevalence: every coordinated wait on CI or the bot.
- Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED to maintainers and agents.
- Disposition: REQUIRED_REPAIR. The impact chain names (a) a contract violation and (b) a named audience taking a wrong action.
- Decision relevance: AC3 is satisfied in letter, but its text forces a breach of the skill's governing rule.
- Next check: confirm the intended location. A PR comment is already sanctioned by Worker lifecycle step 6 (SKILL.md#L69-L71@HEAD). The alternative is to state that the handoff goes in the worker's report to the coordinator, or to exempt handoff comments explicitly in *Propose, then apply*.

### H-F-2. The solo CI wait has no overall bound or timeout action

- Related: H-C-4; H-C-10; the issue Background (idle agents kept alive).
- Status: CONFIRMED that the text omits it. The trigger is a HYPOTHESIS about when it occurs. Basis: SOURCE/INFERENCE.
- Evidence:
  - SKILL.md#L131 and L138-L139@HEAD: "wait with `gh event listen` and a timeout … keep listening until every check suite on the head has completed".
  - Nothing says what to do on exit status 8, or whether to relaunch.
  - The old bound "never poll forever" was removed (diff). The 10-minute bound at L141-L143 applies only to the bot window.
  - The help text's default `--count 1` forces relaunches for multiple suites. Each relaunch can carry a fresh timeout.
- Trigger: a check suite never completes. CONTRIBUTING.md#L55@HEAD gives one real case: workflow runs that await maintainer approval. Queued or stuck runners are another.
- Impact: a solo agent that follows "keep listening until every check suite … has completed" literally keeps listening, or keeps relaunching timed listeners, without end. That keeps an idle agent alive, which is the harm the issue sets out to remove. Alternatively, the agent improvises an undefined action at the timeout. The audience is solo agents.
- Severity: MODERATE. Prevalence: UNKNOWN, conditional on a stuck suite.
- Origin: INTRODUCED. Intentionality: NO (the issue's intent is the opposite). Disclosure: UNDISCLOSED.
- Disposition: REQUIRED_REPAIR, under criterion (b): a named audience takes a wrong action, indefinite waiting.
- Decision relevance: bears on AC4 ("timed") and on the issue Outcome.
- Repair sketch: say what the timeout ends. For example: "When the timeout passes, stop waiting: post the handoff and stop, as a coordinated agent would."

### H-F-3. "Misses nothing" does not hold across reconnects and relaunches

- Related: H-C-8; H-C-10; H-C-13; AC5.
- Status: CONFIRMED gap between the skill and the help text. Basis: SOURCE/INFERENCE.
- Evidence: the help text says the status message "is printed each time the event stream is attached"; "If the event stream breaks, the command reconnects. Events that happen while it is disconnected are not delivered"; and "read the current state … once the message is printed". SKILL.md#L135-L136@HEAD says to read state "once the listener has attached", singular. Relaunching after the default single event creates a new gap of the same kind.
- Impact: the last check suite completes during a disconnect or between relaunches. Its event is lost, and no later event triggers a re-read. The agent waits until the timeout and then (H-F-2) does something undefined, despite the claim that nothing is missed. The audience is solo agents.
- Severity: LOW. Each later event's re-read recovers, and the timeout bounds a single listener.
- Prevalence: UNKNOWN (depends on how often the stream drops).
- Origin: INTRODUCED. Intentionality: NO. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP.
- Decision relevance: does not by itself prevent READY. It qualifies AC5's "misses nothing".
- Repair sketch: "each time the listener attaches or reattaches", and name `--follow` or `--count` for multiple suites.

### H-F-4. The skill omits the github.com-only limit and the subscription limit

- Related: H-C-6.
- Status: CONFIRMED omission. Basis: SOURCE.
- Evidence: the help text says "Events are only available for pull requests on github.com, not on GitHub Enterprise Server or GHE.com" and "each account can have a limited number of them at a time". SKILL.md#L132-L134@HEAD tests only `--help` and "no access".
- Impact: on GHES, `--help` succeeds and the listener fails or never delivers. The agent may misread that as "no events yet". The skill is distributed for use in other repositories, so this can happen.
- Severity: LOW. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP.

### H-F-5. The "preview command" claim rests on no supplied evidence, and a test enforces it

- Related: H-C-5.
- Status: HYPOTHESIS that the claim may be inaccurate. Basis: SOURCE.
- Evidence: the help text has no preview, beta or experimental marker. The test asserts "preview" (tests/test_taskalisk_execute_skill.py#L88@HEAD).
- Impact if wrong: a factual error in agent instructions, which the test then makes hard to correct. The behaviour it drives (check `--help`, then hand off) remains reasonable either way.
- Severity: LOW. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNKNOWN.
- Disposition: INVESTIGATE.
- Next check: the gh release notes or changelog for `gh event`, or the help text's command group annotation.

### H-F-6. The absolute polling ban reads, on its face, as forbidding the solo event loop

- Related: H-C-1; H-C-10.
- Status: CONFIRMED wording tension. Basis: SOURCE.
- Evidence: SKILL.md#L120-L121@HEAD says "no loops that re-query check status". SKILL.md#L137-L139@HEAD says "after each event read the checks once, and keep listening".
- Impact: a strictly literal agent may decline to re-read checks after each event, which the help text says is needed for multiple suites, and so wait out the timeout. A reviewer could also cite L121 against the solo path. Most readers will see that the ban targets loops driven by elapsed time rather than by events.
- Severity: LOW. Origin: INTRODUCED. Intentionality: NO. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP.
- Repair sketch: "no loops that re-query check status on a timer; a read after each event is not polling".

### H-F-7. The named tests do not guard several acceptance details

- Related: H-C-12; AC1, AC3, AC4.
- Status: CONFIRMED. Basis: SOURCE.
- Evidence: tests/test_taskalisk_execute_skill.py#L78-L82@HEAD. There is no assertion for "loops", "head SHA", "exit" or "timeout".
- Impact: these clauses can be removed without failing a test. The issue discloses the general limit of phrase checks, but not these specific gaps.
- Severity: LOW. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: partly DISCLOSED to maintainers (the issue test plan, "Known failure modes").
- Disposition: FOLLOW_UP.

## Coverage limits

- Triage source inspection only. I did not run the test plan's golden command or any test, so test pass or fail is not established here.
- The `gh event listen` contract is judged only against the saved gh 2.106.0 help text. No live behaviour was checked: how failures and reconnects behave, how `--help` behaves on CLIs without the command, and whether GHES rejects the command or stays silent.
- Excluded by the header: the coordinator's listener implementation, the compiler and CLI, and how Taskalisk observes CI.
- The merge-gate conditions (Baker Street decision, threads, CI state) are outside this inquiry.
- I did not read the front office's test-output files.
- A pre-existing tension outside the changed wording was noted but not pursued: CONTRIBUTING.md#L13@HEAD says to open PRs ready, while the skill says to open them as drafts.

## Next checks

1. Front office: decide the location of the H-F-1 handoff (PR comment, report to the coordinator, or an explicit *Propose, then apply* exemption), and add a timeout action for H-F-2. Re-run the test plan's golden command after any wording change.
2. H-F-5: confirm or remove "preview" from the gh release notes.
3. H-C-11: check whether the repository's review bot submits a PR review (`review.submitted`) or only issue comments. If it only comments, the timed listener never fires and the timeout is logged falsely.
4. Optional: tighten `test_no_ci_polling_handoff` for "head SHA", "exit" and "timeout" (H-F-7).

The wording about events is sound. The handoff comment's location is where the wording slips.
