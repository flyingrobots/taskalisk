# Watson first deposition: BS-2026-12-07-taskalisk-pr-281-r6

- Case: BS-2026-12-07-taskalisk-pr-281-r6 (round 6, delta ac6adeaf0d149c276025c1c3a6c63c7a94afe2a2..614ed9fb7bd53f1e47adf187060e27913d923878)
- Phase: Watson first deposition. A simulated reader assessment. I ran no probes and prescribe no repairs.
- Frozen when returned.

## Prior exposure and what I read

- Prior exposure: none to earlier rounds of this case. I did not read case, case2..case5, other files in case6/evidence or case6/packets, the evidence branch, or the pull request's comments, threads or bot reviews. I saw the subject's commit subjects (`git log --oneline 1aba47f..HEAD`). These name the round-6 change ("resume a worker only when what its handoff waits for has happened"). The new test's comment credits CodeRabbit on #281 as the source. I saw only that one reference to the review thread, and I did not read the thread.
- Read: case6/packets/watson.md; case6/evidence/front_office/issue-387.md; case6/evidence/front_office/gh-event-listen-help.txt; in the subject (HEAD verified as 614ed9fb7bd53f1e47adf187060e27913d923878, `git status --short` empty): the frontmatter and description of skills/taskalisk-execute/SKILL.md, plus lines 30-76 (dispatch, worker lifecycle), 112-173 (Review and merge gate) and 174-230 (stop conditions, coordinator rules); the round-6 diff of SKILL.md and tests/test_taskalisk_execute_skill.py; the T03 row of docs/threat-model.md (L87).
- Not read: the rest of the test file outside the diff hunk; tests/test_build_skill_release.py. Not run: any tests.

## Audience and available material

Readers: a coordinated worker, a solo agent, a coordinator, and a maintainer who decides the merge. Each has only the skill text. The coordinator also has the handoff comment. The maintainer also has issue #387 and the test.

The text this round changed (SKILL.md L133-L139 @614ed9f):

> The coordinator's listener reads the checks and reviews for the handoff's head SHA when it attaches and again after a reconnect, acts at once if what the handoff waits for has already happened on that head, resumes you only after all the head's checks have completed, for a wait on CI, or after the bot has reviewed that head or the bot window has ended, for a wait on the review bot, and bounds its wait: if the bound passes first, it reports to the user. If you are resumed while your wait is still open, repost the handoff and exit without waiting.

## Per-perspective answers

### Coordinator: "When do I resume the worker?"

I can tell. The resume condition depends on what the handoff waits for. A wait on CI resumes after all the head's checks have completed. A wait on the review bot resumes after the bot has reviewed that head or the window has ended. The handoff must say "what you are waiting for" (L127), and that is the field I key on. The old wording, "after all the head's checks have completed or the bot window has ended", would have let me resume a bot-waiting worker as soon as CI went green. That reading is gone, and the test asserts it stays gone (`assertNotIn("have completed or the bot window has ended", s)`).

The sentence is long: one sentence with five verbs and two trailing "for a wait on ..." qualifiers. It still parses one way only, because each qualifier comes after its own condition and is set off by commas. On a careful read I would not take the wrong action.

Two points I cannot settle from the text:

- W-F-2 (below): what a handoff that waits on both CI and the bot should do.
- The bound on my own CI wait has no value or default. The bot window has one (10 minutes, L157), but "bounds its wait" (L138) does not say how long. This text predates round 6.

### Coordinated worker: "What do I do when I am resumed?"

Mostly clear. If I am resumed and my wait is not over, I repost the handoff and exit. I do not wait. This fits the no-polling rule at L120-L123. The text does not say how I find out whether my wait is still open (W-F-1). The natural reading is one read of the checks or reviews for the head, which is not the scheduled re-query that L120-L121 forbids. A cautious worker could still ask whether that read is allowed. A careless one could skip it and carry on as though the wait were over.

Reposting the handoff is also safe on the trust side. The coordinator accepts a handoff only from the worker's own account and for the current head SHA (L130-L132). So a reposted handoff carries no more risk than the first one.

### Agent started fresh from the ledger

L129-L130 says the coordinator "resumes you, or starts a fresh agent from its ledger". The new sentence speaks only to "you" being resumed. A fresh agent that receives the handoff as data could decide the repost-and-exit rule does not cover it (W-F-3). It would most likely still check the state before acting, because the rest of the section requires green CI and the bot window before undrafting and merging.

### Solo agent: "Does this change affect me?"

No. The changed sentences sit in the coordinated-handoff paragraph and say "coordinator" and "resumed" throughout. My solo rules (L141-L155) did not change in this delta. I can follow them: check that `gh event listen --help` works, read the state on every attach, read the checks after each event, bound the whole wait, and hand off to the user on timeout. These match the help text: no replay, events lost while disconnected, a status message on every attach, one event per check suite, exit 8 on timeout. I saw no contradiction.

### Maintainer: "Does the change meet #387, and can I trust the test?"

The new acceptance line in #387 says "CI waits after all the head's checks complete, review-bot waits after the bot reviews that head or the window ends; a worker resumed while its wait is still open reposts the handoff and exits". The skill text matches it clause for clause. The new test `test_resume_matches_what_the_handoff_waits_for` has the name the acceptance line gives. It asserts three phrases and forbids the old phrase. The reworded comment in `test_rules_keep_their_polarity` now says plainly that "A negation added before an asserted phrase still passes". That matches #387's Known failure mode ("catch removal of the rule, not addition of a contradicting one"). The old comment ("an in-place inversion fails") claimed more than the test does. As a maintainer, I would now set my expectations of the test correctly.

I have not checked that the tests pass. That is outside a first deposition.

## Cited observations

| ID | Observation | Basis | Reader affected | Possible wrong action | Severity view |
| --- | --- | --- | --- | --- | --- |
| W-F-1 | "If you are resumed while your wait is still open" (L138-L139) does not say how the worker learns its wait is still open. It implies one read of the state but does not say so. | SOURCE | Coordinated worker | Carrying on without checking; or hesitating over whether one read counts as polling | LOW. The intended reading is the likely one, and the coordinator's own condition is the first guard. |
| W-F-2 | Resume conditions exist for "a wait on CI" and "a wait on the review bot". L125 frames the handoff as waiting on "CI or the review bot". A handoff that waits on both is not covered: for example, after undrafting, a pushed fix for a bot finding reruns CI while the bot may review again. | SOURCE, INFERENCE | Coordinator, worker | Resuming once one condition holds | LOW. The new repost-and-exit rule makes an early resume self-correcting, at the cost of one more handoff comment and one more agent start. The text does not say whether a new head opens a new bot window; that predates round 6. |
| W-F-3 | The repost-and-exit sentence speaks to "you" being resumed. L130 also allows "a fresh agent from its ledger", which the sentence does not name. | SOURCE | Fresh agent | Treating the rule as not its own and waiting | LOW / INFORMATIONAL. The no-polling rule at L120 still forbids waiting by polling. |
| W-O-1 | If the coordinator wrongly resumes a worker whose wait is open, the cycle "resume, repost, resume" is bounded only by the coordinator's own bound (L138). That bound has no value. | INFERENCE | Coordinator, user | None while the coordinator follows the stated condition | INFORMATIONAL. It needs a coordinator defect to occur; the coordinator implementation is out of scope per #387. |
| W-O-2 | The reworded comment in `test_rules_keep_their_polarity` drops a claim the test does not meet ("an in-place inversion fails") and states its real limit. | SOURCE | Maintainer | None: this removes a misleading reassurance | Clean. |
| W-O-3 | The coordinator rule now keys on the handoff's stated wait, which closes the reading "resume a bot-waiting worker when CI is green". | SOURCE | Coordinator | None | Clean. |

## Overall reader result

As a coordinator, I can follow the change and I know when to resume a worker. As a coordinated worker, I know to repost and exit if I am resumed early. I would infer, but am not told, that I check the state once to find out. As a solo agent, I have nothing to change. As a maintainer, I can match the text and the test to #387's new acceptance line, and the test comment no longer claims more than the test does. None of W-F-1 to W-F-3 would, on a careful read, lead a reader into an unsafe action or into polling. They are small gaps where an agent must infer the intended step.

## Limits

- This is a source reading by one reader context. It is not a usability study.
- I did not run the tests or any mutation.
- I did not read the full test file, tests/test_build_skill_release.py, or the whole threat model beyond T03.
- I took the base-to-head content before round 6 as context and did not review it in full. The observations marked as predating round 6 (the CI-wait bound and a bot window per head) are noted, not investigated.
- The separation was by instruction only. The commit subjects told me what the round-6 change set out to do.
