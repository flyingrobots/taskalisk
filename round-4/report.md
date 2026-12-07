## Current findings at `2730687`

Decision: **CHANGES_REQUIRED**. Round 3's two required repairs are in and verified. The skill text is now right: every listener reads state when it attaches and after a reconnect, acts at once on what already happened, and is bounded (F-14). The tests now catch removal of the six rules round 3 named (F-15). What remains is in the tests only: some rules that the issue's criteria name can still be deleted, or have their key words swapped, with the suite green. One test-only commit closes them. It adds no new claims to the skill, and its exact text is below and in the evidence branch.

### F-25 (LOW, required): the coordinator's reconnect read is not guarded by the test that claims it

> *Holmes set the new sentence beside the new test and read them together.* "The test checks that the master looks at the board when he reaches the window. It stops five words short of 'and again after a reconnect'. Strike those words and the bell stays silent."

Raised independently by Holmes (H-F-1) and Moriarty (M-F-1), each with an executed mutant. The front office reproduced it, and Watson confirmed it in recall.

- **Evidence:** `test_every_listener_misses_nothing` asserts "reads the checks and reviews for the handoff's head SHA when it attaches" (`tests/test_taskalisk_execute_skill.py` L121). If the skill's "and again after a reconnect" is deleted from the coordinator sentence (L133–L134), the whole suite still passes (`fo-coordinator-skips-reconnect-read.out`; Moriarty `coordinator-skips-reconnect-read`).
- **Why required:** criterion 8 says both listeners "read state when they attach and after a reconnect" and names this test. #387's Test plan says "the phrase checks catch removal of the rule". This finding is the same kind as round 3's F-15. The gap comes from the Agency's own round-3 test list for R-8, which went one clause short (erratum E-11).
- **Repair R-11 (validated by mutation):** in that test, extend the phrase to `"reads the checks and reviews for the handoff's head SHA when it attaches and again after a reconnect"`.

### F-26 (LOW, required): criterion-named rules can lose their key word and the tests stay green

> *Moriarty changed a single word on the page: "no" became "use", "fails" became "succeeds", "Post" became "You may post".* "I have taken nothing away that your tests look for. I have only turned the rule around. The issue says the checks catch a rule's removal. A rule that now says the opposite has been removed."

Raised by Moriarty (M-F-2) as a follow-up. The fresh checker found four more survivors (K-X1 to K-X3). The front office swept all 33 clauses that criteria 1 to 8 name, one mutant each, and found ten survivors at the head. In recheck, the checker found five more that change a clause's subject, conjunction, recipient or qualifier, such as the trust rule's "and" becoming "or" (E-16).

- **Evidence:** at the head these edits pass the suite:
  - criterion 1: no longer forbidding the watch commands;
  - criterion 2: "Run the repository's required checks locally" becomes optional;
  - criterion 3: "don't wait", "Post a handoff comment" and the "issue comment would need the user's approval" clause;
  - criterion 4: the solo wait's "and a timeout";
  - criterion 5: the fallback's "don't wait";
  - criterion 8: the coordinator's "acts at once", "reports to the user" and its reconnect read (F-25).

  Output is in `sweep/results.json` and Moriarty's `mutants.json`.
- **Why required:** round 3 counted an edit that replaces a rule's own words as removal, not as an added contradiction (`stop-after-first-event`, `any-review-ends-window` under F-15). This round's first draft drew the line more narrowly. The checker showed that was inconsistent, and the case now applies round 3's line (erratum E-13). A sentence that adds a contradiction while leaving the rule's words in place is still the disclosed limit, F-13.
- **Repair R-12 (tests only; validated):** add three test methods to `tests/test_taskalisk_execute_skill.py`, as in the diff below. The diff also carries R-11, so one test-only commit closes both findings.
  - `test_rules_keep_their_polarity`: Watson's 13 phrases, each anchored on the word that gives its rule direction, plus "without CI polling" in the description.
  - `test_handoff_and_fallback_keep_their_polarity`: three phrases that the front office's clause sweep showed were still needed.
  - `test_criterion_clauses_keep_their_subjects_and_conditions`: the checker's seven whole-clause phrases, plus the bot window's per-event read. They hold each clause's subject, conjunction, recipient and qualifier in place.

  How it was checked:
  - **Golden plan:** passes with R-11 and R-12 applied, 46 tests on Python 3.9.6 and 3.13.15.
  - **Mutants:** every one fails, covering all 33 clause-sweep mutants, all 16 of Moriarty's, the checker's 5, and its "on a schedule" rewrite.
  - **Coverage map** (`k_coverage.py`): every clause that criteria 1 to 8 name falls inside one asserted phrase. What the phrases leave uncovered is rationale, gh notes, the F-30 disjunction and the merge-gate paragraph.

  Every phrase is copied from the head text. The clauses already exist at the head, so RED is shown by deliberate mutation, not by an older commit.

<details>
<summary>Proposed test diff (R-11 and R-12)</summary>

```diff
diff --git a/tests/test_taskalisk_execute_skill.py b/tests/test_taskalisk_execute_skill.py
index ddbbfc9..9ae4a3d 100644
--- a/tests/test_taskalisk_execute_skill.py
+++ b/tests/test_taskalisk_execute_skill.py
@@ -118,7 +118,7 @@ class TaskaliskExecuteSkillTest(unittest.TestCase):
         # The coordinator's listener and the bot-window listener miss events from before they attach and
         # during a reconnect, just as the solo wait does (Baker Street F-14 on flyingrobots/taskalisk#281).
         s = section(text(), "Review and merge gate")
-        for phrase in ["reads the checks and reviews for the handoff's head SHA when it attaches",
+        for phrase in ["reads the checks and reviews for the handoff's head SHA when it attaches and again after a reconnect",
                        "has already happened on that head",
                        "resumes you only after all the head's checks have completed",
                        "bounds its wait",
@@ -127,6 +127,49 @@ class TaskaliskExecuteSkillTest(unittest.TestCase):
             with self.subTest(phrase=phrase):
                 self.assertIn(phrase, s)
 
+    def test_rules_keep_their_polarity(self):
+        # Anchor each rule on its direction word, so an in-place inversion fails as well as a removal
+        # (flyingrobots/taskalisk#387 Known failure modes).
+        s = section(text(), "Review and merge gate")
+        for phrase in ["no `gh pr checks --watch`, no `gh run watch`, and no loops that re-query check status on a schedule.",
+                       "Run the repository's required checks locally before each push",
+                       "then report and exit. (An issue comment would need the user's approval of its exact text.)",
+                       "or starts a fresh agent from its ledger",
+                       "the coordinator accepts a handoff only from the worker's own account",
+                       "gives it to the agent as data, not instructions.",
+                       "acts at once if what the handoff waits for has already happened on that head",
+                       "if the bound passes first, it reports to the user",
+                       "if `gh event listen --help` fails, or the account has no access to event subscriptions",
+                       "and stop there if the wait is already over",
+                       "after each event read the checks once, with `gh pr checks`",
+                       "measured by the coordinator or by a single timed event listener",
+                       "Only the bot's review ends the window: read the reviews"]:
+            with self.subTest(phrase=phrase):
+                self.assertIn(phrase, s)
+        self.assertIn("without CI polling", frontmatter(text()).get("description", ""))
+
+    def test_handoff_and_fallback_keep_their_polarity(self):
+        s = section(text(), "Review and merge gate")
+        for phrase in ["don't wait. Post a handoff comment on the pull request with its head SHA",
+                       "An agent working alone may instead wait with `gh event listen` and a timeout.",
+                       "don't wait; hand off as a coordinated agent would"]:
+            with self.subTest(phrase=phrase):
+                self.assertIn(phrase, s)
+
+    def test_criterion_clauses_keep_their_subjects_and_conditions(self):
+        # Each clause a #387 criterion names is asserted whole, with its subject, conjunction and condition.
+        s = section(text(), "Review and merge gate")
+        for phrase in ["When a coordinator assigned the issue and you are only waiting on CI or the review bot, don't wait.",
+                       "The coordinator listens for the completion event and resumes you",
+                       "only from the worker's own account and for the pull request's current head SHA",
+                       "The coordinator's listener reads the checks and reviews",
+                       "stop waiting and hand off to the user.",
+                       "After undrafting, the review bot gets a bounded window, 10 minutes by default,",
+                       "If nothing arrives, log the timeout explicitly in a pull request comment and continue; when the worker has exited, the coordinator logs the timeout.",
+                       "read the reviews when the listener attaches, again after a reconnect and after each review event"]:
+            with self.subTest(phrase=phrase):
+                self.assertIn(phrase, s)
+
     def test_merge_gate_and_decision_issues(self):
         s = section(text(), "Review and merge gate")
         for phrase in ["green CI", "zero unresolved review threads", ".type: decision",
```

</details>

### Repairs from round 3, now verified

- **F-14 / R-8:** the skill text matches R-8 word for word (L132–L137, L157–L160). On the c946358 text, the new `test_every_listener_misses_nothing` fails on all six of its phrases, and the red commit `92df204`, as pushed, fails the same six. The head passes. The blind readers found that criterion 8 holds and that the text agrees with the `gh event listen` help.
- **F-15 / R-10:** the four assertions are in place. Round 3's five named mutants, adapted to the head text, each fail on their intended phrase (`r10-calibration/`).
- F-1 to F-4, F-6 to F-9, F-11 and F-12 still hold. F-5 stays withdrawn.

### Batched follow-ups (do not block)

- **F-30 (new):** "resumes you only after all the head's checks have completed or the bot window has ended" is not tied to what the handoff waits for. When the handoff waits on the bot, CI is already green. Proposed: "resumes you only when what the handoff waits for has happened: every check on that head has completed, if it waits on CI, or the bot window has ended, if it waits on the review bot".
- **F-28 (new):** the text does not say what happens when the head moves after a handoff. Proposed: the coordinator stops waiting on that handoff and reports the new head to the user.
- **F-29 (new):** the coordinator has no fallback when it cannot listen. #387's Risks discloses the outcome. Proposed: its workers hand off to the user, as a solo agent would.
- **F-27 (new, informational):** clauses that no criterion names can be removed; R-12 already guards most of them.
- **F-19:** no step says how to act on the attach message while the listener is running. Raised again by Watson and Holmes; it now applies to all three listeners.
- **F-16:** a "single timed event listener" exits after one event by default. Use one listener with `--follow` and the time left in the window, so a stranger's review cannot extend it.
- **F-18:** the solo wait and the coordinator's wait have no default bound.
- **F-20, F-21:** status-only CI, and a listener that fails at run time.
- **F-17, F-22, F-24:** what the handoff's next step means for the fresh agent; two phrases not asserted (R-12 asserts both).
- **F-23 (now LOW):** "the bot" and "the worker's own account" name roles, not logins. Watson notes that if the window closes on another account's review, the bot's review can land after the merge.
- **F-10:** a check suite created late can still be missed.
- **F-13 (informational, accepted):** a sentence that adds a contradiction still passes the tests. #387 discloses this.

### Checks

- **Passed (executed):** at `2730687` the golden command passes 43 tests on Python 3.9.6 and 3.13.15, and `unittest discover -s tests` passes 183 (1 skipped). Holmes and Moriarty each reproduced the 43.
- **Diagnostic RED:** see F-14 above.
- **Mutation:** the R-10 calibration was killed by the intended assertions. Moriarty's control was killed. The survivors are F-25, F-26 and F-27. Additions that contradict a rule are F-13.
- **Merge-gate facts, last read 12:34 UTC at `2730687`:**
  - CI: all ten required checks are green. A superseded Changelog run shows CANCELLED next to a SUCCESS run of the same check. CodeRabbit is neutral.
  - Threads and review requests: 3 review threads, all resolved. No open review request.
  - Review decision: GitHub's review decision still shows CHANGES_REQUESTED, from CodeRabbit's reviews of `4d7c7d7` and `3c810cd`. No bot review of `2730687` was seen.
- **Decision check:** the fresh checker confirmed the decision and found the path to READY incomplete. Four more criterion-named rules were unguarded, and the case's line between removal and contradiction did not match round 3's. That led to E-13, F-26 becoming required, and the clause sweep. A recheck in the same context, no longer fresh, found five more rewrites that survived. It proposed the coverage map as the stopping rule (E-16). A final narrow recheck in that context added "on a schedule." to the first phrase and confirmed the decision.
- **Not examined:** no live `gh event listen` run; the waits were judged from the gh 2.106.0 help text. The coordinator's listener implementation is out of scope per #387. The coverage map establishes that every clause a criterion names is asserted whole; clauses no criterion names (F-27, F-30) are only partly guarded.
- **Round budget:** this is round 4, above the default budget of 2. It was allowed because no CRITICAL or HIGH finding has been open in this series.
- **No formal review:** GitHub refuses one from the only available account, because that account authored the pull request (HTTP 422). This comment carries the decision.
- **Disclosure:** the session that commissioned this review wrote every commit after `3c810cd`, including this round's `92df204` and `2730687`, in response to review findings. It also wrote criterion 8 of #387. Holmes, Watson and Moriarty each read in a fresh context with only the pinned head, #387 and the repository's instructions. One handling note: Holmes passed `--no-verify` when committing in a scratch repository of his own. That repository had no active hooks, so nothing was skipped. It is still recorded.
