## Current findings at `3c810cd`

Decision: **CHANGES_REQUIRED**. Two MODERATE findings need a one-line repair each (R-1, R-2). Everything else is a batched follow-up.

### F-1 (MODERATE, required): the handoff comment goes on the issue, which *Propose, then apply* forbids without approval

> *Holmes laid two pages side by side.* "The new instruction says to post upon the issue. The older rule, which this very skill declares governs every issue write, says no such comment goes out until the person who asked for the work has approved its exact words. Both cannot be obeyed."

- Evidence: `skills/taskalisk-execute/SKILL.md` L126 ("Post a handoff comment on the issue …"); L16–L18 (the *Propose, then apply* rule "governs every issue write below"); `skills/taskalisk/SKILL.md` L702–L711 (a comment is an issue write; approval comes from the user, not a dispatching agent, word for word); `AGENTS.md` L36–L38.
- Impact: a coordinated worker either posts an unapproved issue comment, or cannot post the handoff and exits leaving nothing for the coordinator to resume. The handoff carries a head SHA, so it cannot be approved in advance.
- Repair R-1 (proposed): post the handoff on the **pull request** instead. Worker lifecycle step 6 (L69–L71) already has workers comment on the pull request after each push. Add `handoff comment on the pull request` to `test_no_ci_polling_handoff`. #387's criterion 3 names no location, so this still satisfies it.

### F-2 (MODERATE, required): the solo CI wait has no end when a check suite never completes

> *Holmes tapped the line twice.* "It bids the agent keep listening until every suite has finished, and says nothing of the hour when the clock runs out. The old sentence forbidding an endless wait has been taken away, and nothing has been put in its place."

- Evidence: L131–L139 say to wait "with `gh event listen` and a timeout" but also to "keep listening until every check suite on the head has completed", and give no action at expiry. The diff removes "never poll forever". In gh 2.106.0 the listener "prints the first event … and exits; run it again to wait for the next one", so a multi-suite wait relaunches by design.
- Impact: when a suite is stuck or queued, a solo agent that follows the text keeps relaunching timed listeners indefinitely. #387's Background names that harm, idle agents kept alive.
- Repair R-2 (proposed): after that sentence add *"Bound the whole wait, not each listener: if the timeout passes before every check suite has completed, stop waiting and hand off as a coordinated agent would."* Assert it in `test_solo_event_wait_misses_nothing`.

### Batched follow-ups (LOW; do not block)

- **F-3 / R-3:** the state is read only "once the listener has attached". The gh help says to read after *each* attach (events during a reconnect are lost), and every relaunch opens the same gap. Say "each time the listener attaches or is relaunched", or name `--follow`/`--count`.
- **F-4 / R-3:** events work only on github.com (not GHES or GHE.com), and accounts have a subscription limit. Neither is mentioned.
- **F-6 / R-3:** "no loops that re-query check status" reads, on its face, as also banning the solo path's per-event read. Qualify it as "on a timer; one read after each event is not polling".
- **F-7 / R-4:** the named tests do not assert "loops that re-query", "head SHA", "exit" or "timeout".
- **F-8 / R-5:** the PR body says 40 tests (41 run at the head), names only one new test, and describes the solo wait as "one timed `gh event listen`".
- **F-5 (withdrawn):** the "preview command" wording is supported. gh 2.106.0 prints "Event subscriptions are in preview and may not be enabled for your account."

### Checks

- **Passed (executed):** the test plan's golden command passes, 41 tests on Python 3.9.6 and 3.13.15; `unittest discover -s tests` passes, 181 tests with 1 skipped.
- **Diagnostic RED:** the head tests fail 3 against the base skill and 1 against the `4d7c7d7` skill.
- **Source:** the `gh event listen` statements match the gh 2.106.0 help text. Acceptance criteria 1, 2, 4, 5 and 6 are present.
- **Merge-gate facts, read once at 11:13 UTC:** 0 unresolved threads; no open review request; nine checks green; CodeRabbit still in progress. GitHub's review decision shows CHANGES_REQUESTED from CodeRabbit's standing review of `4d7c7d7`.
- **Not examined:** a live `gh event listen` run; the coordinator's listener (out of scope per #387); Watson and Moriarty inquiries (triage tier); a fresh checker. The decision check was a front-office self-check.
- **Disclosure:** the session that commissioned this review co-authored `d7d0161`, `91cc354` and `3c810cd` on this branch. Its conclusions were not given to the Agency. Holmes worked in a fresh context, without the bot threads or the author's replies.
