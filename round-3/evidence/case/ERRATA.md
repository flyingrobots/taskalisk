<!-- case-input-sha256: 05ab6260e6d234f7c68e22d7315699de87616d69095bb555b56002b6071b3b66 -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "None. F-11 remains CONFIRMED LOW FOLLOW_UP.",
    "correction": "F-11 basis includes SOURCE for the presence of the Motivation sentence at RFC line 38. NONE remains correct for a live reproduction of the historical run. The checked finding text is otherwise unchanged.",
    "evidence": "repo:docs/rfc/0020-published-read-scope.md#L38@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9; checker DECISION_CHECK.md E-C-1",
    "id": "E-1",
    "original_assertion": "F-11 basis is NONE.",
    "reason": "The decision checker proposed this record correction. It does not change the READY decision.",
    "timestamp": "2026-12-19T00:52:00-08:00"
  },
  {
    "affected_decisions": "None. F-1 remains WITHDRAWN.",
    "correction": "Record W-P-1 as ARCHIVE of the faulty C6 is amended needle search.",
    "evidence": "frozen/MORIARTY.md faulty-probe correction; moriarty/logs/inspect_docs.json",
    "id": "E-2",
    "original_assertion": "Draft probe_triage lists P-1 through P-8 only.",
    "reason": "A faulty probe cannot establish F-1 recurrence. The dedicated unlabeled check returned an empty list. The checker noted the omission does not change READY.",
    "timestamp": "2026-12-19T00:52:00-08:00"
  }
]
```
