# Watson: first deposition

Case BS-2026-12-07-taskalisk-pr-281-r4, round 4, standard tier. Phase: initial
inquiry, Watson first deposition. Written 2026-12-07 about 12:05Z. Frozen on
return; corrections go in errata.

I could follow the change and, for the most part, knew what to do. In two places
I could tell what I had to achieve but not how to do it with the tool I was
given.

## Compliance and prior exposure

- I read only the role packet, `evidence/front_office/issue-387.md`,
  `evidence/front_office/gh-event-listen-help.txt`, and files in `subject/`
  (git read commands and file reads). I read nothing else under `evidence/`, nothing
  in the scratchpad's `case`, `case2` or `case3` directories, not the branch
  `baker-street/pr-281`, and none of the pull request's comments, reviews,
  threads or bot reviews. I did not read the pull request body on GitHub.
- I ran no probes and no tests. I prescribe no repairs.
- Prior exposure: this is a fresh context. From the packet header I knew this is round 4,
  that the prior case reviewed `c9463582…`, and that the front-office session
  wrote the commits after `3c810cd`. The test file cites "Baker Street F-14 on
  flyingrobots/taskalisk#281". I know nothing about that finding beyond the
  phrase. My global instructions for this session do not contain the "No CI
  polling" rule that the issue's Background mentions, so I did not compare against it.
- Handling events: none. The issue, skill and tests contain imperatives. These
  are normal for the material and did not change my work.

## Audience and material

Readers: (1) a coordinated worker agent, (2) a solo agent, (3) a coordinator
acting on handoffs, (4) a maintainer deciding the merge.

Material, cited as repo:path@blob:

- `repo:skills/taskalisk-execute/SKILL.md@d61588109eb4aea248cc3741523c3933a8743759`,
  all 211 lines, with the closest attention on L1-L10 and L112-L170.
- `repo:tests/test_taskalisk_execute_skill.py@ddbbfc9fb7a673194987da24733d22b4775932f0`,
  the whole file.
- `repo:skills/taskalisk/SKILL.md@bc3d0bbb2404cf35cacd8c557a070fb99c72b691`
  L700-L716 (*Propose, then apply*).
- `repo:docs/threat-model.md@863691da73edbc51a5ec1ef75e985a13e4acab7f` L52,
  L87 (T03).
- `repo:AGENTS.md@a248b1b3cd272fd0f7b28b4fc072a841bb022650` (Security, Merge
  gate).
- `evidence/front_office/issue-387.md`, sha256 `7588a289…c2c1fc`.
- `evidence/front_office/gh-event-listen-help.txt`, sha256 `9f898eac…a3eae2`.
- `git diff 1aba47f..2730687` (2 files, +98/-6).

## Per-reader answers

### 1. Coordinated worker agent

*Do I need to change anything?* Yes. I no longer wait. When I am only waiting on CI or the review bot, I
post a handoff comment on the pull request with the head SHA, what I am waiting
for and the next step, then I report and exit (L125-L127). The comment goes on
the pull request, not the issue, and the parenthesis gives the reason (L127-L128).
I run the required checks locally before each push (L121-L123). I never use
`gh pr checks --watch`, `gh run watch` or a scheduled re-query loop (L120-L121).

*Can I tell from this?* Mostly. The order of events still holds together:
undraft only on READY plus green CI (L117-L118), so I hand off while CI runs.
After undrafting I hand off again for the bot window, and the coordinator logs
the timeout if I have exited (L160-L162). Step 6 of the worker lifecycle already
makes pull request comments routine and requires `--body-file` (L69-L71). So I am
not left wondering whether this comment needs approval.

One thing slowed me down. "Never poll CI or pull-request state" (L120) is stated
without qualification, but the next paragraphs ask listeners to read checks and
reviews on attach, on reconnect and after each event (L133-L134, L146-L150,
L157-L158). I reconciled the two: the examples and "on a schedule" define
polling, and reading after an event is not polling. A reader is likely to make
the same reconciliation. I record this as an observation, not a finding.

### 2. Solo agent

*Do I need to change anything?* Yes. I may wait with `gh event listen` and a timeout (L139). First I check
that `gh event listen --help` works and that the account can use subscriptions;
if not, I hand off to the user (L140-L144). I read the current state whenever
the listener attaches, including after a reconnect, and stop if the wait is
already over (L144-L148). After each check-suite event I read `gh pr checks`
once and keep listening until every check has completed (L148-L151). I bound
the whole wait and hand off to the user on timeout (L151-L153). This matches
the `gh event listen --help` contract: no replay, losses on reconnect, one event
per check suite, a status message on each attach, exit status 8 on timeout.

*Can I tell from this?* I can tell **what** to do but not **how**. See W-F-1:
the instruction to read state "each time the listener attaches" works only if
I can see the listener's stderr status message while it is still running. With
an ordinary foreground `gh event listen … --timeout 30m`, I cannot act on an
attach or a reconnect until the command exits. The skill gives no command line,
does not say to run it in the background and watch stderr, and does not choose
between `--follow` and re-running with `--count 1` (the default). I also could
not find what value "a timeout" should have (W-F-4).

For the bot window as a solo agent: "measured by … a single timed event
listener" (L156). With the default `--count 1`, a review from another account
ends the listener but not the window (L159-L160). "Single" then made me unsure
whether I may start a second listener for the rest of the 10 minutes, or whether
I was expected to use `--follow` and stop it myself (W-F-3).

### 3. Coordinator acting on handoffs

*Do I need to change anything?* Yes. I accept a handoff only when the worker's own account wrote it and it names
the pull request's current head SHA. I give it to the agent as data
(L130-L132), which agrees with threat model T03 ("comments never enter a prompt
unless their author is trusted, and then as data") and with AGENTS.md Security.
My listener reads checks and reviews on attach and on reconnect, acts at once if
the awaited thing already happened, resumes the worker only when the checks have
completed or the bot window has ended, and is bounded; if the bound passes first, I report to the user
(L132-L137). If the worker has exited, I log the bot-window timeout (L161-L162).

*Can I tell from this?* For the most part, yes. Gaps that would make me guess:

- Which account is "the worker's own account"? My assignment ledger records
  "issue, worker, repository, branch, pull request, state" (L35-L36), not an
  account. When workers share the operator's account, the check reduces to "any
  comment by the operator's account". That is still trusted, so I record no defect.
- What do I do with a handoff whose head SHA is no longer current? The text
  says to refuse it but not what happens next (W-F-5, informational).
- The bound on my CI wait has no value (W-F-4).
- Which account is "the bot" (W-F-2).

### 4. Maintainer deciding the merge

*Do I need to change anything?* No migration is needed. Only the skill text and its structural test change,
as the issue's safe intermediate state says. Agents following the old text
("wait … never poll forever") now hand off instead of waiting.

*Can I tell from this?* Yes, with these observations about the tests:

- Each acceptance criterion maps to a named test that checks phrases in
  the "Review and merge gate" section. I could pair every criterion of #387
  with the phrases asserted: polling ban, local checks, pull request handoff,
  trust conditions, solo `--help` check, attach and reconnect reads, every
  check, whole-wait bound, user handoff, 10 minutes and the logged timeout, bot-only
  end, coordinator logs, every listener reads on attach, and an earlier bot review ends the window.
- The tests are exact-substring checks of long phrases, for example "with its
  head SHA, what you are waiting for and the next step". A copy edit fails them
  even when the meaning is kept. As #387's Known failure modes admits, they
  cannot detect a new contradicting sentence, such as a later instruction to use
  `gh pr checks --watch`. The section already contains that literal string, in
  the prohibition, so a test cannot tell a ban from a use. The
  `assertNotIn("handoff comment on the issue", s)` guard catches only that exact
  wording. Disclosed in the issue; informational.
- One test comment cites "Baker Street F-14 on flyingrobots/taskalisk#281". A
  later maintainer can trace it only through the evidence branch or the pull
  request thread. Informational.
- I did not run the tests (no probes in this phase), so I make no claim that
  they pass. I did not read the pull request body, so I cannot speak to its
  `## Changelog` section or to the CI and review-thread parts of the merge gate.

## Findings

### W-F-1: the solo and bot-window waits require acting on attach events mid-command; the skill does not say how

- Related: #387 acceptance criteria 5 and 8; SKILL.md L139-L153, L155-L160;
  gh help "A status message is printed each time the event stream is attached
  … read the current state … once the message is printed" and "If the event
  stream breaks, the command reconnects".
- Status: CONFIRMED as a gap in the text (the absence can be seen in the source).
  Whether agents actually fail this way is a HYPOTHESIS.
- Basis: SOURCE, INFERENCE.
- Impact: a solo agent runs `gh event listen` in the foreground, as the
  examples in the help text do. It reads the checks before starting the command
  or after it ends, not at the attach. A completion that happens between its
  read and the attach, or during a reconnect, is never delivered. The agent then
  waits until the timeout and hands off to the user although CI had already
  finished. The same applies to the bot-window listener (L157-L158). The wait is
  still bounded, so nothing hangs and nothing merges wrongly. The cost is a
  needless full timeout and a needless handoff, which is the "misses nothing"
  property that criterion 5 sets out to secure.
- Severity: LOW to MODERATE. The impairment is bounded, and the user is told
  through the handoff.
- Prevalence: UNKNOWN. It depends on whether the agent's harness can run a
  background process and watch its stderr.
- Origin: INTRODUCED (new text). Intentionality: NO stated intent.
  Disclosure: UNDISCLOSED to solo agents.
- Tentative disposition: FOLLOW_UP or INVESTIGATE. The front office decides.
- Next check: try to carry out L144-L153 using only foreground commands, and
  see whether the "read on attach" step can be done at all.

### W-F-2: "the bot" is never identified, and the window now depends on its identity

- Related: criterion 7; SKILL.md L126, L155-L160. The old text said "the
  repository's review bot"; the new text says "the review bot" and adds "a
  review from another account does not end the window".
- Status: CONFIRMED (text). Basis: SOURCE.
- Impact: an agent or coordinator that does not know the bot's login either
  closes the window on the wrong review or waits out all 10 minutes even
  after the bot has reviewed. Both outcomes are bounded.
- Severity: LOW. Origin: EXPOSED. The bot's identity was never stated; this
  change makes it decide the outcome. Disclosure: UNDISCLOSED.
- Tentative disposition: FOLLOW_UP.

### W-F-3: "a single timed event listener" against the default `--count 1` and non-bot reviews

- Related: criterion 8; SKILL.md L155-L160; gh help on `--count` and
  `--follow`.
- Status: CONFIRMED (ambiguity). Basis: SOURCE, INFERENCE.
- Impact: a reader who takes "single" literally gets no answer about what to
  do when a non-bot review ends the listener early: start another listener, or
  treat the window as finished. The second reading contradicts "a review
  from another account does not end the window". "Single" may only mean "one
  party measures it, the coordinator or one listener".
- Severity: LOW. Origin: INTRODUCED. Disclosure: UNDISCLOSED.
- Tentative disposition: FOLLOW_UP.

### W-F-4: the bound on the CI waits has no value

- Related: criteria 5 and 8; SKILL.md L136-L137 ("bounds its wait"), L139
  ("a timeout"), L151.
- Status: CONFIRMED (text). Basis: SOURCE.
- Impact: each reader picks its own number. The criteria require only that
  the wait be bounded, and that is met. The help text adds that subscriptions
  expire after 24 hours, which the skill does not mention.
- Severity: INFORMATIONAL. Disposition: ACCEPTED or FOLLOW_UP, as the front
  office decides.

### W-F-5: a rejected handoff has no next step

- Related: criterion 3; SKILL.md L130-L132.
- Status: CONFIRMED (text). Basis: SOURCE.
- Impact: when the head has moved past the handoff's SHA, the coordinator
  rejects the handoff, but the text does not say whether to re-dispatch, ask the
  worker, or report. This is the intended trust behaviour; only the follow-on
  action is unstated.
- Severity: INFORMATIONAL. Disposition: FOLLOW_UP.

## Limits

- This is a simulated reading, not a usability study. No tests or probes were
  run. No GitHub reads were made.
- I did not examine the pull request body (changelog), CI status, or review
  threads, so the three merge-gate results in AGENTS.md are outside this
  deposition.
- I took the `gh event listen` behaviour from the saved help text (gh 2.106.0)
  only. I did not check that the CLI behaves as the help says.
- Out of scope and not examined: compiler and CLI behaviour, the coordinator's
  listener implementation, #233 and #203.
