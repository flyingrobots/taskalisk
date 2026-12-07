## Current findings at `ac6adea`

Decision: **READY** for the Baker Street part of the merge gate (item 1) at `ac6adea`. **The repository merge gate is NOT met:** 1 unresolved CodeRabbit thread (F-30 / R-13) and its CHANGES_REQUESTED review stand. Resolve the thread by a fix with a test or an answer the reviewer accepts, then read the gate again before merging.

No repair is required for the Baker Street decision. Round 4's two required repairs (F-25 and F-26) are in `ac6adea`, and the test file there is byte for byte the one round 4 proposed. All 55 mutants from round 4 now fail at the actual head. The skill text is unchanged since `2730687`. A fresh blind pass found no defect that needs a repair. The follow-ups below stay batched and do not block.

**The repository's merge gate is not met yet.** CodeRabbit reviewed `ac6adea` at 12:43 UTC with CHANGES_REQUESTED and opened one thread, on `SKILL.md` L135–L136. The thread is unresolved. Its point is the existing follow-up F-30, so it does not change this decision. Under AGENTS.md the thread is resolved either by a fix with a test or by an answer the reviewer accepts. That step belongs to the author or the merging agent; this case was not authorised to reply to threads.

### Repairs from round 4, now verified

> *Holmes laid the new tests beside the list of forgeries Moriarty had left on the table last time.* "Fifty-five false orders, Watson, and the watchmen now ring at every one of them. They are the same watchmen we described, to the letter."

- **F-25 / R-11:** `test_every_listener_misses_nothing` now asserts "…when it attaches and again after a reconnect" (test L121). Two mutants delete that clause: Moriarty's `coordinator-skips-reconnect-read` and the sweep's `coord-no-reconnect`. Both now fail at `ac6adea`. The checker's own mutant also fails.
- **F-26 / R-12:** the three new test methods are in place. The front office replayed every round-4 mutant against the head as pushed, not against a scratch copy. All 55 fail: 33 clause-sweep mutants, Moriarty's 16 patches, the checker's 5 recheck mutants and the "on a schedule" mutant (`replay/results.json`). The checker confirmed that each failure is an assertion failure, not a setup error.
- **F-22 and F-24** were follow-ups. R-12 repaired both as a side effect: "without CI polling" and "measured by the coordinator or by a single timed event listener" are now asserted.
- **Checks:** the golden command passes 46 tests on Python 3.9.6 and 3.13. `unittest discover -s tests` passes 186 tests (1 skipped). The blind pass and the checker each reproduced the 46.

### F-31 (new, LOW, follow-up): an inserted "never" still passes the tests

> *Moriarty wrote a single word into three of the orders, in front of the phrases the watchmen listen for.* "I have taken nothing away. Every word they wait for is still there. But I have turned the order round, and no bell rings."

Raised by the fresh blind pass (B-F-1). The front office and the checker each reproduced it.

- **Evidence:** the comment on `test_rules_keep_their_polarity` says "an in-place inversion fails as well as a removal". If "never" is inserted before an asserted phrase, the suite stays green. Three examples: "never acts at once if…", "never keep listening until every check…", "never gives it to the agent as data, not instructions" (`fo-never/results.json`). The checker found that "Do not Run the…" also survives. Round 4's "Never run" mutant failed only because the asserted word "Run" lost its capital.
- **Why it does not block:** #387's Test plan promises only that the checks catch removal of a rule, not the addition of a contradicting one. An inserted negation leaves every asserted word in place, so it falls with the disclosed limit F-13 (round 4's line, E-13). The skill text is correct. The inaccuracy is in the test comment and in the commit message.
- **Disclosure:** the comment is the Agency's own text. Round 4's Watson wrote it in the R-12 proposal, and the case recorded no new claims for it (erratum E-18).
- **Proposed follow-up (R-14):** reword the comment to "so a removal, or an inversion that rewrites the anchored words, fails". Optionally, also assert that no "never" appears immediately before an anchored phrase. The fix is one line, and the author may include it in this pull request.

### CodeRabbit's thread at `ac6adea` is F-30

CodeRabbit says the coordinator's resume rule (L135–L136) is not tied to what the handoff waits for. A worker waiting only on the bot could therefore be resumed once CI is green. This is the round-4 follow-up F-30, and the repair is already proposed: R-13, Watson's wording, "resumes you only when what the handoff waits for has happened: every check on that head has completed, if it waits on CI, or the bot window has ended, if it waits on the review bot". CodeRabbit adds that the handoff then "repeats without ending". The case's reading is that the repetition is bounded, because the coordinator measures the bot window and the window ends. F-30 stays LOW.

### Batched follow-ups (do not block)

- **F-31 (new):** see above.
- **F-30:** the resume disjunction. It now has an open CodeRabbit thread, which the merge gate counts.
- **F-28, F-29:** the text gives no next step when the head moves after a handoff, and no fallback when the coordinator cannot listen.
- **F-16:** a "single timed event listener" exits after one event by default. The blind pass found the same gap independently (B-F-2). The fix is to say the 10 minutes is the total across listeners, or to name `--follow`.
- **F-19, F-21, F-18:** how to act on the attach message; a listener that fails at run time; no default bound for the solo and coordinator waits.
- **F-20:** status-only CI sends no event. The blind pass confirmed this (B-F-3). This repository's CI uses check suites.
- **F-10, F-17, F-23, F-27:** a late-created check suite; what the fresh agent does with the handoff's "next step"; roles rather than logins; clauses that no criterion names.
- **F-13 (informational, accepted):** a sentence that adds a contradiction still passes. #387 discloses this.

### Checks and limits

- **Merge-gate facts, last read 12:52 UTC at `ac6adea`:**
  - **CI:** all ten checks are green. A superseded Changelog run shows CANCELLED next to a SUCCESS run. CodeRabbit is green.
  - **Threads and review requests:** 4 review threads, **1 unresolved** (CodeRabbit, F-30). No open review request.
  - **Review state:** GitHub's review decision is CHANGES_REQUESTED, from CodeRabbit's review of `ac6adea`. `mergeStateStatus` is BLOCKED.
- **Basis and tier:** this is a delta review from `2730687` to `ac6adea`, with `2730687` an ancestor. The delta changes one test file (+44/−1). It was reviewed at triage tier, with a binding fresh blind pass and a fresh checker. The skill text was last examined at standard tier in round 4, and it is unchanged. There was no Watson inquiry this round.
- **Blind pass:** one fresh context, given the Holmes and Moriarty briefs together. It was given the pinned head, #387 and the repository's instructions, and no prior findings. Isolation was by instruction only. It knew the prior findings' topics from the commit messages.
- **Decision check:** done by a fresh checker. It upheld READY and required record fixes, which were applied (E-18, E-19, and renumbering the F-31 repair as R-14). A narrow recheck in the same context covered CodeRabbit's thread and RU-18.
- **Not examined:** there was no live `gh event listen` run. The coordinator's listener implementation is out of scope per #387.
- **Round budget:** this is round 5, above the default budget of 2. The round went ahead because no CRITICAL or HIGH finding has been raised in this series.
- **No formal review:** GitHub refuses one from the only available account, because that account authored the pull request (HTTP 422). This comment carries the decision.
- **Disclosure:** the session that commissioned this review wrote every commit after `3c810cd` in response to review findings. That includes `ac6adea`, which installs the Agency's own round-4 proposal. No one in this round used a hook-skipping option.
