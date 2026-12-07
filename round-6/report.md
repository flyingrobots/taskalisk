## Current findings at `614ed9f`

Decision: **READY** for the Baker Street part of the merge gate (item 1) at `614ed9f`. No finding is CRITICAL or HIGH, none requires a repair, and none needs investigation before merge. Eighteen follow-ups stay batched and do not block.

**Merge-gate facts, read at 13:33 UTC at `614ed9f`.** All ten workflow checks are green. There are 4 review threads, and all are resolved. No review is requested. CodeRabbit did not review `614ed9f`: its check reports "Review rate limited". Its CHANGES_REQUESTED review of `ac6adea` still stands, so GitHub reports `reviewDecision` CHANGES_REQUESTED and `mergeStateStatus` BLOCKED. Read the gate again before merging.

### Repairs from round 5, now verified

> *Holmes set the red commit beside the green one.* "The old order woke every man when the yard bell rang, whatever his errand. The new one asks first what he was waiting for, and the watchmen now object if anyone tampers with that question."

- **F-30 / R-13 (CodeRabbit's thread on L135–L136):** the coordinator now resumes a worker waiting on CI after all the head's checks have completed, and a worker waiting on the review bot after the bot has reviewed that head or the bot window has ended (SKILL.md L135–L138). A worker resumed while its wait is still open reposts the handoff and exits without waiting (L138–L139).
  - **RED:** at the red commit `742e8ab`, the new test `test_resume_matches_what_the_handoff_waits_for` fails on four assertion failures, with no setup errors. The front office and the checker each reproduced this.
  - **GREEN:** the golden plan passes 47 tests on Python 3.9.6 and 3.13. `unittest discover -s tests` passes 187 tests (1 skipped).
  - **Mutants:** the blind pass killed six mutants of the new text, and the checker killed seven more on its own. The old "completed or the bot window has ended" wording is rejected by `assertNotIn`.
  - This also covers CodeRabbit's extension, which asked what a restarted worker does while its wait is still open. R-13's parts for F-28 and F-29 remain follow-ups.
- **F-31 / R-14:** the comment in `test_rules_keep_their_polarity` now says a removal or an edit to the anchored words fails, and that a negation added before an asserted phrase still passes. This matches the tests and #387's Known failure modes.
- **F-25, F-26:** still repaired. Every one of round 4's 55 mutants fails at `614ed9f`. Fifty apply as before. Five no longer applied because round 6 changed their context lines: four were re-applied with less context, and one was re-expressed under a new name (`replay/results-supplement.json`).

### F-32 (new, LOW, follow-up): "without waiting" is not asserted

> *Moriarty altered the last three words of the new order and listened at the door.* "The man still pins up his note and still goes home. I have only let him linger first. No bell rang."

This was raised by the fresh blind pass. The front office and the checker each reproduced it.

- **Evidence:** the test asserts "…repost the handoff and exit", which stops short of "without waiting". Three edits pass the suite: "exit after waiting for it to close", "exit, or re-query check status until it closes", and "exit." on its own (`fo-mutants/results.json`). The test's own comment says a resumed worker "must not wait again", which the assertions do not enforce.
- **Why it does not block:** every word that criterion 9 uses ("reposts the handoff and exits") is asserted. The surviving edits replace or remove only words that the criterion does not name. Under the series' line (E-13), that is not a removal of the rule, and the text that results would still meet criterion 9 as written. The skill text is correct, and L120 still forbids polling.
- **Proposed follow-up (R-15):** extend the asserted phrase to "…repost the handoff and exit without waiting.". Watson and the checker each confirmed, in scratch copies, that the three survivors then fail.

### F-33 (new, MODERATE, hypothesis, follow-up): nothing bounds repeated reposts

> *Moriarty traced the order round twice with his pencil.* "Each wake-up has its hour. But a man sent home and woken again starts a fresh hour each time, and no clerk counts the visits."

The blind pass raised this. Watson's reading reached the same cycle on its own.

- **Evidence:** each coordinator wait is bounded (L137–L138), but a reposted handoff starts a fresh bound, and nothing limits how many reposts there can be. The solo path bounds "the whole wait, not each listener" (L153), and the coordinated path has no counterpart.
- **Trigger, a hypothesis:** the worker and the coordinator would have to judge the same head differently. For example, the bot window ends with no review, and the worker still thinks its wait is open. The text the worker reads says the window's end closes the wait (L135–L138), and the coordinator logs the timeout on the pull request (L162–L164).
- **Why it does not block:** no criterion asks for an overall bound on the coordinated path. Criterion 8 is met per listener. A hypothesis cannot carry a required repair.
- **Proposed follow-up (R-16, with F-37):** a reposted handoff for the same head keeps the first handoff's bound, and a second repost reports to the user. Also say how a handoff that waits on both CI and the bot is resumed.

### Other new follow-ups

- **F-34 (LOW, hypothesis):** "all the head's checks have completed" is true when no checks exist at all. Before any check suite registers, a CI wait could therefore end early. The merge gate still reads CI again. R-17: find out what `gh pr checks` reports when there are no checks.
- **F-35 (informational):** the coordinator's handoff duties appear only in the section addressed to workers. R-18: add a pointer from "Coordinator rules".
- **F-36, F-38 (LOW, hypothesis):** the text does not say how a resumed worker learns that its wait is still open (one read is implied). It also does not name a fresh agent started from the ledger. Both are covered by R-15.
- **F-37 (LOW):** there is no branch for a handoff that waits on both CI and the bot. This converges after one extra repost. It is covered by R-16.

### Batched follow-ups (do not block)

- **F-32 to F-38:** new this round; see above.
- **F-28, F-29:** the text gives no next step when the head moves after a handoff, and no fallback when the coordinator cannot listen (the open parts of R-13).
- **F-16, F-19, F-21, F-18:** the single listener's default of one event, how to act on the attach message, a listener that fails at run time, and no default bound for the solo and coordinator waits.
- **F-10, F-17, F-20, F-23, F-27:** a late-created check suite, the "next step" given to a fresh agent, CI that reports only commit statuses, roles named rather than logins, and clauses that no criterion names.
- **F-13 (informational, accepted):** an added contradicting sentence still passes. #387 discloses this.

### Checks and limits

- **Basis and tier:** this was a delta review from `ac6adea` to `614ed9f`, with `ac6adea` an ancestor. It ran at focused tier: Watson's first reading and recall, a fresh blind pass combining the Holmes and Moriarty briefs, and a fresh decision checker. The checker's seven record fixes were applied, and a recheck covered them.
- **Not examined:**
  - No live `gh event listen` or `gh pr checks` run, so F-34's trigger was not observed.
  - The coordinator's implementation is out of scope.
  - Nobody observed agent behaviour for F-33, F-36 or F-38.
  - Separation was by instruction only. One context played two roles in the blind pass.
- **Round budget:** this is round 6, above the default budget of 2. The round went ahead because no CRITICAL or HIGH finding is open, and none has been raised in this series.
- **No formal review:** GitHub refuses one from the only available account, because that account authored the pull request (HTTP 422). This comment carries the decision.
- **Disclosure:** the session that commissioned this review wrote every commit after `3c810cd`, including `742e8ab` and `614ed9f`. That session also replied to CodeRabbit's thread on L135–L136 and resolved it. No one in this round used a hook-skipping option.
