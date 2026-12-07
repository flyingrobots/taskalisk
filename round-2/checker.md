# Decision check: case BS-2026-12-07-taskalisk-pr-281-r2

- **Reviewer basis:** SEQUENTIAL_SELF_CHECK by the front office. Triage permits it; no fresh checker was commissioned.
- **Prior exposure and author overlap:** the front office read the round-1 case and the blind pass report before this check. It did not author the subject. The commissioning session wrote the four commits after 3c810cd.
- **Draft checked:** case input sha256 a07b4ed3a514420c4cb2422f20f73b6d0dc83a9cb880e70631b16dd3270b8175 (papers/CASE_FILE.md).
- **Head checked:** 359fc090319fed405913d465e1661a5557e878b3. Before issue, the PR head was re-read and was still this commit.

## Decision obligations

| ID | Check | Result | Evidence |
| --- | --- | --- | --- |
| F-9 | CONFIRMED status, and the adverse-consequence rule is met from the evidence, not from the testimony | HOLDS | Reopened SKILL.md L125-L130 ("starts a fresh agent from the handoff"), L22-L28 (Trust gate; the threat model is binding), threat-model.md L87 (T03: "comments never enter a prompt unless their author is trusted, and then as data") and L52 (anyone can comment anywhere), AGENTS.md L99-L100. The paragraph names a PR comment as the source of a fresh agent's work and gives no author or head check. Rule (a) is met (a recorded policy) and so is rule (b) (coordinators). |
| F-9 severity | MODERATE rather than HIGH | HOLDS | The binding Trust gate and T03 already forbid the unsafe reading, so the gap is an under-specified instruction rather than a removed control. Severity is judged on impact if triggered: an injected next step reaching a fresh agent. That impact is bounded by a coordinator that applies the gate. HIGH would also be defensible on T03's own rating. Either way the decision does not change: CHANGES_REQUIRED, with the same path. |
| R-6 | The repair resolves F-9 without inventing a guarantee | HOLDS (PROPOSED, unvalidated) | The wording restates T03 for this step. It claims no mechanism the skill lacks. Limit: it does not say how the coordinator knows the worker's account; the ledger records the worker. |
| F-1..F-4, F-6..F-8 | Repaired at the head | HOLDS | Source at L120-L145. Diagnostic RED (evidence/front_office/red-head-tests-on-3c810cd-skill.txt): exit 1, two failures naming the new phrases. GREEN at head on Python 3.9 and 3.13. For R-2 the RED is masked by an earlier assertion in the same test, and the blind pass's killed mutant `drop-whole-wait-bound` supplies the calibration. The case states this. |
| F-10..F-12 | FOLLOW_UP, not REQUIRED_REPAIR | HOLDS | Each is LOW. Each acceptance criterion is met as worded. The merge gate's green-CI rule bounds F-10, and a handoff is a safe failure. |
| F-13 | ACCEPTED as INFORMATIONAL | HOLDS | The disclosure in #387's Test plan is the basis. An INFORMATIONAL finding cannot be REQUIRED_REPAIR. |

## Material reassurances

| Reassurance | Result | Evidence |
| --- | --- | --- |
| CI green at the head | HOLDS | pr-state-read2.json at 11:26Z: all ten checks COMPLETED SUCCESS; CodeRabbit NEUTRAL. |
| No unresolved threads, no open review request | HOLDS | pr-threads-read1.json: three threads, all resolved. The latest was fixed with a red test (efe57b8) and acknowledged by CodeRabbit. reviewRequests is empty. reviewDecision CHANGES_REQUESTED is recorded for the maintainer and is not part of the repository gate. |
| Test plan passes | HOLDS | Executed: 41 tests OK on two Pythons; discover 181 OK (1 skipped). |
| Every acceptance criterion of #387 present | HOLDS | Blind pass H-C-1..H-C-12, re-read by the front office against L120-L151. |

## Probe dispositions

P-1, P-2 and P-3 are ARCHIVE. HOLDS: none graduates to a maintained test. The PR already contains the maintained tests.

## Decision

- **Precedence:** there is no disqualifier and no decision-critical uncertainty. One established required repair is open (F-9), so the decision is CHANGES_REQUIRED.
- **Path to READY:** R-6 for F-9. The round that examines it should run at the standard tier (RU-8). That round is round 3, which is allowed because no CRITICAL or HIGH finding is open.
- **Coverage limits:** stated in the decision statement.
- **Recommendation:** issue as drafted.
