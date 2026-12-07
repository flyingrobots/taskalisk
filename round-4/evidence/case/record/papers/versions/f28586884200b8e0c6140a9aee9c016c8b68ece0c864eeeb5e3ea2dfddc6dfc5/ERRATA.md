<!-- case-input-sha256: f28586884200b8e0c6140a9aee9c016c8b68ece0c864eeeb5e3ea2dfddc6dfc5 -->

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
    "timestamp": "2026-12-07T12:40:00Z"
  },
  {
    "affected_decisions": "None",
    "correction": "Adopted as REQUIRED_REPAIR on the Test plan sentence, as in round 3's RU-4; recorded here so the conditional wording in the testimony is not read as unresolved.",
    "evidence": "evidence/holmes/HOLMES.md",
    "id": "E-12",
    "original": "Holmes H-F-1 rated REQUIRED_REPAIR 'if the front office reads the test name in AC8 as a coverage obligation'.",
    "reason": "Adjudication RU-3.",
    "timestamp": "2026-12-07T12:40:00Z"
  }
]
```
