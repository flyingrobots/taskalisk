# Baker Street decision

**READY for the batching change at `ecfa108f63308c74b659749fd1fc3a59fbc36d99`.** Base and merge base were `f351caa838a48a56068612aed0406288277d070c`. This exact-head decision follows a blind review and a separate repair check. The same independent checker examined the CodeRabbit delta and rechecked the earlier repairs.

- A metadata field error rejects its own alias and preserves valid siblings and their reachable prerequisites. Missing aliases verified by the GraphQL response retain the REST diagnosis. Ambiguous errors refuse the pending batch.
- The GraphQL fixture applies the same repository visibility as REST. The pagination test checks distinct requests. Its first request must contain both issues and its next request only the continuing history.
- The earlier edit-history fixes still verify: a known alias with an error leaves healthy siblings intact, and a body that changes across pages is withheld.
- The repaired head passed 610 workspace tests with 13 ignored and passed workspace Clippy. The independent repair check passed 127 targeted tests and 13 CLI capture scenarios.

## Live acceptance measurement

Both runs used the same live Taskalisk backlog, capture enabled, and no Mermaid output. The baseline matched the main tree. The candidate used the repaired head. Both exited zero and produced identical normalized result lines and 61 matching issue observations, with 13 open tasks, 10 frontier, and artifact hash `ff688ebb768589c71e93c4398f8d4e9f4ee3390bb7fad438e22f9666fed6c246`.

| Run | Wall time | Discovery interval |
| --- | ---: | ---: |
| Before, `01M8W8WN17M6R26V781SS69TDQ` | 52.644 s | 52.063 s |
| After, `01M8W8Y8EKN17X3M0734GTCSSS` | 10.146 s | 9.588 s |

The discovery interval runs from the branch-inventory event to the observation-summary event. The timings measure this repository and network session.
