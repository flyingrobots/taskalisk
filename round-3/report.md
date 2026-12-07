## Current findings at `c946358`

Decision: **CHANGES_REQUIRED**. Round 2's required repair R-6 is in and verified: a coordinator now trusts a handoff only from the worker's own account, for the current head, as data. The follow-ups for F-11 and F-12 are in too, and F-10 is partly fixed. This round ran at the standard tier, and its three fresh readers found two more gaps. Both are small to fix. Repairs R-8 and R-10 close them: two sentences and a handful of test assertions.

### F-14 (MODERATE, required): only the solo wait is told how not to miss an event

> *Holmes laid the two paragraphs side by side.* "The man who waits alone is told to look at the board each time he comes back to the window. The master, and whoever keeps the clock for the bot, are told only to listen for the bell. If the bell rang before they reached the window, they will wait for it forever."

Raised independently by Holmes (H-F-1), Moriarty (M-F-1, M-F-2) and Watson (W-F-1, W-F-4). All three read the same text, so this is one source read three times, not three experiments.

- **Evidence:** `skills/taskalisk-execute/SKILL.md` L139–L148 give the solo CI wait its rules: read the current state each time the listener attaches, wait for every check on the head, and bound the whole wait. The coordinator only "listens for the completion event" (L128–L130). The bot window is "measured by the coordinator or by a single timed event listener", which reads reviews only "after each review event" (L150–L153). The `gh event listen` help says earlier events are not replayed and events during a disconnect are not delivered.
- **Impact:** (i) If CI finishes before the coordinator attaches, no event ever arrives. No bound is stated, so the handed-off pull request sits idle. (ii) The coordinator resumes the worker on the first suite's event while other suites still run. (iii) If the bot reviews before the window's listener attaches, or during a reconnect, the agent logs a false "no bot review" timeout and moves on. Any findings carried only in the review body are never read, and the merge gate counts threads and review requests, not review bodies.
- **Why required:** coordinators, and whoever measures the bot window, would take the wrong action by following the text as written (adverse-consequence rule (b)). #387 leaves the coordinator's listener *implementation* out of scope, but not the skill's instruction to it. The sentences were already present in rounds 1 and 2, and neither round raised this.
- **Repair R-8 (validated in the checker's scratch copy, after revision):** append to the coordinated paragraph: *"The coordinator's listener reads the checks and reviews for the handoff's head SHA when it attaches and again after a reconnect, acts at once if what the handoff waits for has already happened on that head, resumes you only after all the head's checks have completed or the bot window has ended, and bounds its wait: if the bound passes first, it reports to the user."* In the bot-window paragraph, replace "after each review event, read the reviews," with *"read the reviews when the listener attaches, again after a reconnect and after each review event; if the bot has already reviewed the current head, the window is over,"*. Add `test_every_listener_misses_nothing`, which asserts each new phrase in a `subTest`, and commit it red first. The first draft of this wording did not tie the review to the current head, so a bot review of an earlier commit would have ended the window. The checker caught this, and the wording was corrected. The revised test fails on all six phrases at the head and passes after the edit. Land R-8 together with R-10, because R-8 adds one more "head SHA" to the section.

### F-15 (LOW, required): six rules the issue says are tested can be deleted without a test failing

> *Moriarty struck the line from the page and waited. Nothing rang.* "The issue promises that the phrase checks catch the removal of a rule. I removed six, one at a time. The bell kept its silence."

Raised by Moriarty (M-F-3), with executed mutants and killed controls. Watson confirmed it in recall.

- **Evidence:** each of these mutants passes the suite at the head: `handoff-drops-head-sha`, `handoff-drops-wait-and-next-step`, `attach-ignores-state`, `stop-after-first-event` and `any-review-ends-window`. The bare `"head SHA"` assertion stopped guarding the handoff in this round, because the new trust sentence also contains "current head SHA". #387's Test plan says "the phrase checks catch removal of the rule", and criteria 3, 5 and 7 each name the test that checks them.
- **Adjudication:** the front office first read each criterion's "(test_…)" as attribution only, and filed this as a follow-up. Moriarty and Watson read it as a claim that the named test verifies the item. The Test plan's sentence is explicit, so their reading was adopted, and the fresh checker agreed.
- **Repair R-10 (tests only; validated by mutation in the checker's scratch copy):** in `test_no_ci_polling_handoff`, replace `"head SHA"` with `"with its head SHA, what you are waiting for and the next step"`. Assert `"so read the current state each time the listener attaches"` and `"keep listening until every check on the head has completed"` in `test_solo_event_wait_misses_nothing`, and `"Only the bot's review ends the window"` in `test_bot_window_has_an_owner`. With these assertions, each of the five mutants fails on its intended phrase. This can share R-8's red commit.

### Repairs from round 2, now verified

- **F-9 / R-6:** L130–L132 now say that anyone can comment on a pull request, so the coordinator accepts a handoff only from the worker's own account and for the current head SHA, and gives it to the agent as data, not instructions. The fresh agent now starts "from its ledger", not from the handoff. Three assertions guard this. Against the 359fc09 text they fail, and red commit `a33f988`, as pushed, fails them too. Moriarty tried a stranger's comment, a stale head and an injected next step, and the rule held against all three.
- **F-11:** a solo agent hands off to the user who asked for the work (L138–L139, L147–L148).
- **F-12:** only the bot's review ends the window, and the coordinator logs the timeout once the worker has exited (L151–L155). This is asserted in the new `test_bot_window_has_an_owner`.
- **F-10 (partly):** the solo wait now reads `gh pr checks` and waits for "every check on the head", which covers commit statuses. A check suite created after the others have finished can still be missed. This remains a follow-up.
- F-1–F-4, F-6 and F-8 still hold. F-5 stays withdrawn: gh again prints "Event subscriptions are in preview".

### Batched follow-ups (do not block)

- **F-16:** a "single timed event listener" exits after one event by default, which conflicts with "a review from another account does not end the window". Use `--follow` with the time left in the window.
- **F-17:** the handoff carries "the next step" but is data, not instructions. Say that the next step informs the agent and the coordinator's own brief decides.
- **F-18:** the solo wait has no default bound.
- **F-19, F-20, F-21:** the skill does not say what to do when the listener exits without an event: a blocking-shell race, a status-only CI, or a run-time failure. Read the checks once, then hand off. Never restart the listener in a loop.
- **F-22, F-24:** the description's "without CI polling" and the "measured by the coordinator" phrase are not asserted.
- **F-23 (informational):** "the worker's own account" names a role, not a login. A shared account still keeps strangers out, which is what threat model T03 requires.
- **F-13 (informational, accepted):** a sentence that contradicts a rule passes the phrase tests. #387 discloses this.

### Checks

- **Passed (executed):** at `c946358` the golden command passes 42 tests on Python 3.9.6 and 3.13.15, and `unittest discover -s tests` passes 182 (1 skipped). Holmes and Moriarty each reproduced the 42.
- **Diagnostic RED:** the head tests fail 3 tests against the 359fc09 skill text, and the red commit `a33f988` fails the same 3. Each failure is on a phrase this round added.
- **Mutation:** Holmes's 5 deletion mutants and Moriarty's 2 controls were killed. The surviving deletions are F-15, and the surviving contradictions are F-13.
- **Merge-gate facts, read at 11:43 UTC:** all ten CI checks green; CodeRabbit neutral. 3 review threads, all resolved. No open review request. GitHub's review decision still shows CHANGES_REQUESTED from CodeRabbit's standing reviews of `4d7c7d7` and `3c810cd`. CodeRabbit has not yet reviewed `c946358`.
- **Decision check:** done by a fresh checker. It confirmed the decision and the path to READY, caught the flaw in R-8's first wording (E-1), and corrected eight smaller record errors (E-2 to E-9). The revised R-8 was then rechecked in the same context, which was not fresh by then.
- **Not examined:** no live `gh event listen` run, so the waits were judged from the gh 2.106.0 help text. The coordinator's listener is out of scope per #387. The investigators did not read the PR's threads, to keep their reading blind; the front office read them.
- **Round budget:** this is round 3, above the default budget of 2. It was allowed because no CRITICAL or HIGH finding was open after round 2. The same test applies to a round 4.
- **No formal review:** GitHub refuses one from the only available account, because that account authored the pull request (HTTP 422). This comment carries the decision.
- **Disclosure:** the session that commissioned this review wrote every commit after `3c810cd` (`efe57b8`, `1dea233`, `648ba52`, `359fc09`, `a33f988`, `c946358`) in response to review findings. Holmes, Watson and Moriarty each read in a fresh context with only the pinned head, #387 and the repository's instructions. They had no prior findings, threads or replies.
