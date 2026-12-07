<!-- case-input-sha256: 90e4bdc2b6bbb91f1e26a9b778d33f5d16c04b112197f04ed0acfbe00d43cd5e -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "R-8 wording; decision unchanged",
    "correction": "Bound both reads to the head; bound clause made mandatory; test phrases revised (K-E1).",
    "evidence": "evidence/checker/DECISION_CHECK.md K-E1; evidence/front_office/pr-threads-read1.json",
    "id": "E-1",
    "original": "R-8 edit (Watson recall wording): bot window 'if the bot has already reviewed, the window is over'; coordinator 'acts at once if what it waits for has already happened'; optional bound clause.",
    "reason": "A stale bot review on an earlier head would end the window, re-creating F-14's bot-window defect.",
    "timestamp": "2026-12-07T12:05:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "MODERATE because following the text can stall handed-off work with no stated recovery and can let review-body findings pass a merge gate that counts only threads and review requests; the bot-window part alone would be LOW.",
    "evidence": "DECISION_CHECK.md K-E2",
    "id": "E-2",
    "original": "F-14 severity_rationale: 'MODERATE ... because impact (i) has no bound at all'.",
    "reason": "Duration is not consequence (K-E2).",
    "timestamp": "2026-12-07T12:05:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "Note added: checker K-X2 executed the drafted wording; rejected on the stale-review claim.",
    "evidence": "evidence/checker/runs",
    "id": "E-3",
    "original": "R-8 validation PROPOSED with no execution note.",
    "reason": "Record the executed check (K-E3).",
    "timestamp": "2026-12-07T12:05:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "VALIDATED (tests, mutation calibration), with limits.",
    "evidence": "evidence/checker/runs",
    "id": "E-4",
    "original": "R-10 validation PROPOSED.",
    "reason": "Checker K-X2 executed it (K-E4).",
    "timestamp": "2026-12-07T12:05:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "Those two replace criterion-named rule text and are carried by F-15 (P-2).",
    "evidence": "DECISION_CHECK.md K-E5",
    "id": "E-5",
    "original": "F-13 decision_relevance listed any-review-ends-window and stop-after-first-event as ACCEPTED contradiction-class mutants.",
    "reason": "One record must own each mutant (K-E5).",
    "timestamp": "2026-12-07T12:05:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "Holmes retained drop-*.log files naming the removed phrase; recorded KILLED.",
    "evidence": "evidence/holmes/copy/mutants/drop-*.log (not archived: inside copy/); DECISION_CHECK.md K-E6",
    "id": "E-6",
    "original": "RU-7 / P-6: Holmes retained only exit codes; recorded FAILED, not KILLED.",
    "reason": "False factual statement (K-E6).",
    "timestamp": "2026-12-07T12:05:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "Validated at c946358 (see note).",
    "evidence": "DECISION_CHECK.md K-E7",
    "id": "E-7",
    "original": "R-6 new_claims ends 'Unvalidated wording.'",
    "reason": "Stale field (K-E7).",
    "timestamp": "2026-12-07T12:05:00Z"
  },
  {
    "affected_decisions": "Coverage limit stays visible",
    "correction": "NOT_EXERCISED at runtime, with source analysis named.",
    "evidence": "DECISION_CHECK.md K-E8",
    "id": "E-8",
    "original": "Coverage matrix polling row: 'EXERCISED (source only)'.",
    "reason": "Canonical state (K-E8).",
    "timestamp": "2026-12-07T12:05:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "P-7 ARCHIVE added.",
    "evidence": "DECISION_CHECK.md K-E9",
    "id": "E-9",
    "original": "Probe triage lacked Holmes X5.",
    "reason": "Omission (K-E9).",
    "timestamp": "2026-12-07T12:05:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "Cites checker K-X3; validation VALIDATED (scratch copy) with limits; dependency on R-10 recorded.",
    "evidence": "evidence/checker/DECISION_RECHECK.md; evidence/checker/runs-recheck/",
    "id": "E-10",
    "original": "R-8 acceptance cited Watson's phrase-count check of the rejected wording; validation PROPOSED.",
    "reason": "Stale field after E-1 (checker recheck).",
    "timestamp": "2026-12-07T12:20:00Z"
  },
  {
    "affected_decisions": "Round 3's decision (CHANGES_REQUIRED) is unchanged; round 4's path to READY adds R-11.",
    "correction": "R-8's test phrase list asserts the coordinator's attach read but not its reconnect read; RED on each new phrase did not show that removing each clause of the new sentence fails a test. The skill wording was correct; the test list was one clause short (F-25, repaired by R-11).",
    "evidence": "evidence/front_office/fo-coordinator-skips-reconnect-read.out; evidence/moriarty/mutants/coordinator-skips-reconnect-read.patch",
    "id": "E-11",
    "original": "Round 3, R-8 acceptance: 'RED: the new test fails on the c946358 text on each of its six phrases' and validation 'VALIDATED (scratch copy, checker K-X3/K-X4 ...)'.",
    "reason": "Holmes H-F-1 and Moriarty M-F-1 (executed), confirmed by the front office's own mutant run.",
    "timestamp": "2026-12-07T12:12:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "Adopted as REQUIRED_REPAIR on the Test plan sentence, as in round 3's RU-4; recorded here so the conditional wording in the testimony is not read as unresolved.",
    "evidence": "evidence/holmes/HOLMES.md",
    "id": "E-12",
    "original": "Holmes H-F-1 rated REQUIRED_REPAIR 'if the front office reads the test name in AC8 as a coverage obligation'.",
    "reason": "Adjudication RU-3.",
    "timestamp": "2026-12-07T12:12:00Z"
  },
  {
    "affected_decisions": "Path to READY now F-25 and F-26 (R-11, R-12); decision unchanged.",
    "correction": "Round 3 (its E-5 and F-15) treated stop-after-first-event and any-review-ends-window, which replace a criterion-named rule's operative words with contradicting words, as removals. Line adopted, as round 3 drew it: an edit that removes or replaces the operative words of a rule a criterion names, whether with no instruction or a contradicting one, is removal and must be caught; an addition that leaves those words in place is the disclosed contradiction class (F-13). F-26 becomes REQUIRED_REPAIR.",
    "evidence": "evidence/checker/DECISION_CHECK.md; ../case3/case.json (E-5, F-15)",
    "id": "E-13",
    "original": "RU-4 (first edition): substitutions of a contradicting instruction are the disclosed class, 'consistent with round 3'; F-26 FOLLOW_UP.",
    "reason": "Decision check K-E-1 and K-E-2.",
    "timestamp": "2026-12-07T12:22:00Z"
  },
  {
    "affected_decisions": "None beyond E-13.",
    "correction": "Path to READY F-25, F-26. P-10 VALIDATED. Holmes's coordinator-listener-no-reconnect-read added to P-9 and his E9 mutants to P-11. Coverage row adds the checker's K-X1..K-X3 survivors and the 33-mutant clause sweep. F-25 LOW rests on the bounded consequence (the coordinator's bound clause survives, so work idles only until the bound and is then reported). F-26 LOW rests on impact: the loss of a regression guard for one clause, while the edited rule stays visible in the pull request diff that the repository's Baker Street gate reviews.",
    "evidence": "evidence/checker/DECISION_CHECK.md",
    "id": "E-14",
    "original": "Path to READY: F-25 (R-11) only; P-10 PROPOSED; P-9/P-11 origins without Holmes's E9 mutants; coverage row listing F-25..F-27 only; F-25 rationale 'no present defect'; F-26 rationale on likelihood.",
    "reason": "K-E-3..K-E-6, K-E-8.",
    "timestamp": "2026-12-07T12:22:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "Record aliases: round-4 calibration mutants are handoff-drops-head-sha-r4, handoff-drops-wait-and-next-step-r4, attach-ignores-state-r4, stop-after-first-event-r4, any-review-ends-window-r4 (files keep their original names in r10-calibration/); Moriarty's round-4 handoff-copied-to-issue is handoff-copied-to-issue-r4. Clause-sweep mutants are named sweep-r4-*.",
    "evidence": "evidence/front_office/r10-calibration; evidence/moriarty/mutants",
    "id": "E-15",
    "original": "P-12 and Moriarty's handoff-copied-to-issue use round-3 mutant names for different patches.",
    "reason": "K-E-7; records' mutant naming rule.",
    "timestamp": "2026-12-07T12:22:00Z"
  },
  {
    "affected_decisions": "R-12 wording and acceptance; decision unchanged.",
    "correction": "The recheck found five more criterion-named rewrites surviving (subjects, conjunctions, recipients, qualifiers: trust 'and' to 'or', 'The worker listens', 'hand off to the coordinator', 'at least 10 minutes', 'even while the worker runs'). R-12 adds the checker's seven whole-clause phrases and one more for the bot window's per-event read; acceptance is the coverage map, not mutant sampling. F-26's mechanism covers every survivor class: an edit to the operative words, subject, conjunction, recipient or qualifier of a criterion-named clause. F-26 stays LOW on impact: what is lost is an automated guard; the trust clause most at stake is backed by the asserted 'as data, not instructions' rule, the Trust gate and threat model T03, so a weakened acceptance check still cannot make a handoff an instruction. The checker suggested weighing MODERATE for the trust part; the front office adjudicates LOW for that reason. The coverage row says criterion-named clauses are verified by the coverage map.",
    "evidence": "evidence/checker/DECISION_RECHECK.md; evidence/front_office/final-validation-3",
    "id": "E-16",
    "original": "R-12 (E-13/RU-11 edition): Watson's 13 phrases plus three sweep phrases close F-26; the 33-mutant sweep establishes it; F-26 mechanism lists single-word inversions; F-26 rationale relies on the PR diff showing the edit; coverage row 'untested: clauses no criterion names beyond those swept'.",
    "reason": "Decision recheck K-R-1..K-R-4.",
    "timestamp": "2026-12-07T12:28:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "R-12 extended per K-R2-1 (final-validation-4). F-26 severity_rationale replaced with E-16's impact basis. Coverage row outcome names the coverage map and the checker's recheck mutants.",
    "evidence": "evidence/checker/DECISION_RECHECK2.md; evidence/front_office/final-validation-4",
    "id": "E-17",
    "original": "R-12 at final-validation-3; F-26 severity_rationale (E-14 text); coverage row outcome.",
    "reason": "Final narrow recheck K-R2-1, K-R2-2, which covers these changes as worded.",
    "timestamp": "2026-12-07T12:34:00Z"
  },
  {
    "affected_decisions": "None: F-31 is FOLLOW_UP; round 4's decision stands as issued.",
    "correction": "R-12 also added a factual claim in a test comment: 'so an in-place inversion fails as well as a removal'. That claim is refuted for inserted negations (F-31).",
    "evidence": "evidence/blind_pass/BLIND_PASS.md; evidence/checker/DECISION_CHECK.md",
    "id": "E-18",
    "original": "Round 4, R-12 new_claims: 'None: every phrase is copied from the head text (baseline green).'",
    "reason": "Round-5 blind pass B-F-1 and checker K5; records require new claims in repair text to be checked.",
    "timestamp": "2026-12-07T13:00:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "F-31's repair is R-14; fields updated as listed by the checker.",
    "evidence": "evidence/checker/DECISION_CHECK.md",
    "id": "E-19",
    "original": "Round-5 first edition: F-31's repair numbered R-13 (duplicating round 4's R-13); stale round5 notes on F-25, F-26; F-24 decision_relevance; header copied from the blind pass; notes.checker from round 4.",
    "reason": "Decision check (record consistency).",
    "timestamp": "2026-12-07T13:00:00Z"
  },
  {
    "affected_decisions": "None: dispositions unchanged except R-17's label.",
    "correction": "F-33 names Watson's candidate triggers (still HYPOTHESIS, FOLLOW_UP); survivors are P-17 MINIMIZE_THEN_PROMOTE; R-17 FOLLOW_UP; replay/results-supplement.json records the five re-applications and renames the rebased mutant coordinator-bound-unreported-r6-text; F-32 distinguishes the removal of 'without waiting'.",
    "evidence": "evidence/watson/WATSON_REPAIRS.md",
    "id": "E-20",
    "original": "Round-6 first edition: F-33 decision_relevance 'No identified trigger at this head'; P-15 archived the survivors; R-17 disposition INVESTIGATE; P-16 '55 of 55' resting on outputs not in results.json; F-32 said every survivor adds words.",
    "reason": "Watson recall (WATSON_REPAIRS.md) and its erratum W-E-1.",
    "timestamp": "2026-12-07T13:24:00Z (estimate: written after Watson's recall at about 13:23Z, before the decision check)"
  },
  {
    "affected_decisions": "None.",
    "correction": "Applied the decision check's seven record fixes as worded (evidence/checker/DECISION_CHECK.md), with merge-gate facts read at 13:33:43Z added to the decision statement; K6-O-1 folded into F-32.",
    "evidence": "evidence/checker/DECISION_CHECK.md",
    "id": "E-21",
    "original": "Round-6 edition 2: no decision statement; notes.checker carried round 5's text; F-34 origin PRE_EXISTING; F-32 and RU-22 said the survivors add words; P-17 attributed its oracle to criterion 9; E-20's timestamp later than the check; checker artifacts not in evidence locations.",
    "reason": "Decision check (FRESH_AGENT).",
    "timestamp": "2026-12-07T13:40:00Z"
  }
]
```
