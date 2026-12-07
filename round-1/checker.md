# Decision check: taskalisk-pr-362-r1

- **Reviewer basis:** SEQUENTIAL_SELF_CHECK by the front office (triage). The front office read the diff before commissioning Holmes, ran the executed checks, and adjudicated; this is not an independent check.
- **Draft decision checked:** CHANGES_REQUIRED.

| ID | Check | Result | Evidence |
| --- | --- | --- | --- |
| F-1 | Confirmed; meets adverse-consequence rule (a) on the natural reading of the changelog sentence | HOLDS (ambiguity recorded in RU-2) | CHANGELOG.md#L619-L623, test table L98-L105 |
| R-1 | Proposed rows pass at head and fail against the base relay; replacement adds no new false claim | HOLDS | repair-r1-green.out, repair-r1-vs-base.out |
| F-2 | Mutant forwarding the upstream case survives the test | HOLDS | mutant-verbatim-type.out |
| R-2 | Case-sensitive check passes at head, kills the mutant | HOLDS | repair-r2-green.out, repair-r2-vs-verbatim-mutant.out |
| F-3 | OWS before `;` refused with 502 at head; same code shape at base | HOLDS (base not executed for this row; source comparison) | probe-params-ows.out |
| F-4 | Withdrawn on diagnostic RED | HOLDS | mutant-old-relay.out |
| Reassurance: suite | Full workspace suite passes at head on macOS | HOLDS for the local toolchain 1.100.1, not the pinned 1.100.0 | head-workspace-test.out |
| Reassurance: CI | All CI checks pass at head | HOLDS (REPORTED by `gh pr checks`) | gh pr checks 362 |
| P-1..P-4 | Probe dispositions | HOLDS | case.json probe_triage |
| Decision | Only F-1 carries REQUIRED_REPAIR; no CRITICAL/HIGH open; no INVESTIGATE open | CHANGES_REQUIRED HOLDS | |

Incomplete checks: none decision-critical. The author's report of 8 pre-existing Windows failures was not checked (no Windows host).
