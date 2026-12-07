# Decision check: BS-2026-12-07-taskalisk-pr-281-r1

- Reviewer basis: SEQUENTIAL_SELF_CHECK. The front office checked its own draft in triage; no fresh checker was commissioned.
- Prior exposure: the front office read Holmes's testimony, the bot review threads and the author's replies before this check. It did not author the subject. The commissioning session co-authored d7d0161, 91cc354 and 3c810cd; its conclusions were not given to the Agency.
- Draft checked: case.json edition `2529f6bac2d5d1f2d3b1505efaae9ee8f1f71e8d3efe295a09c2999e601b2326`.
- Exact draft decision: CHANGES_REQUIRED, path to READY R-1 (F-1) and R-2 (F-2).

## Decision obligations

| ID | Check | Result | Evidence |
| --- | --- | --- | --- |
| F-1 | Is the contradiction real, and does it meet the adverse-consequence rule? | HOLDS | Reopened `skills/taskalisk/SKILL.md` L702-L711 at the head: "Every write to an issue ... a comment ... Run the edits only after the user, the person who asked for the work rather than an agent that dispatched you, explicitly approves ... word for word". `skills/taskalisk-execute/SKILL.md` L16-L18 makes that rule govern "every issue write below", and L126 tells a coordinated worker to post a handoff comment on the issue. The rule is met under (a), a recorded contract, and (b), a coordinated worker taking a wrong action. |
| F-2 | Is the omission real, and is the consequence established rather than assumed? | HOLDS, qualified | L131-L139 give "a timeout" but tell the agent to "keep listening until every check suite on the head has completed", with no action at expiry. The removed line "never poll forever" was the former bound. The gh hint says the command "prints the first event ... and exits; run it again to wait for the next one", so a multi-suite wait relaunches by design. The trigger, a suite that never completes, is conditional, and the case says so. Severity is judged on impact if triggered. |
| Decision | Do the precedence rules give CHANGES_REQUIRED? | HOLDS | No CRITICAL or HIGH finding is open. No decision-critical evidence is missing: the test plan and RED were executed, and CI was read. F-1 and F-2 are CONFIRMED REQUIRED_REPAIR, which gives CHANGES_REQUIRED. The path to READY is R-1 and R-2. |

## Material reassurances

| Claim | Result | Evidence |
| --- | --- | --- |
| The test plan's golden command passes at the head | HOLDS | Executed: 41 tests on Python 3.9.6 and 3.13.15, exit 0. The PR body says 40 (F-8). |
| The new tests are diagnostic | HOLDS | Executed: the head tests against the base skill fail 3; against the 4d7c7d7 skill they fail 1, test_solo_event_wait_misses_nothing. The failures are assertion failures, not setup errors. |
| The statements about `gh event listen` match gh 2.106.0 | HOLDS for the documented text | No replay before attach, one event per check suite, the exact event type, and preview status are all confirmed in the help text and hint. Live behaviour was not run. |
| Acceptance criteria 1, 2, 4, 5 and 6 are present in the text | HOLDS | Source; Holmes H-C claims; tests pass. AC3 is present but conflicts with the governing rule (F-1). |
| Merge-gate facts | HOLDS as read once at 11:13Z | 0 unresolved threads; no open review requests; nine checks SUCCESS; CodeRabbit IN_PROGRESS. GitHub reviewDecision is CHANGES_REQUESTED from CodeRabbit's standing review of 4d7c7d7, which the repository gate does not name. |

## Required repairs (new claims)

| ID | Result | Note |
| --- | --- | --- |
| R-1 | HOLDS | A pull request comment is not an issue write under the rule's list, and Worker lifecycle step 6 (L69-L71) already has workers comment on the pull request after each push. AC3 does not name a location. The repair invents no guarantee. |
| R-2 | HOLDS | It adds an end state that reuses the existing handoff path and keeps the no-polling rule. It does not claim the listener is reliable. |

## Probe dispositions

- P-1 ARCHIVE: HOLDS. The maintained tests already exist in the pull request, and the runs are evidence only.

## Follow-ups (do not prevent READY)

F-3, F-4, F-6, F-7 and F-8 are LOW and CONFIRMED, and none establishes a wrong action. Each is FOLLOW_UP with no active obligation, and was checked as such. F-5 is WITHDRAWN on the gh hint.

## Incomplete checks

- No fresh checker was used, and no Watson or Moriarty inquiry was made (triage). The reader-comprehension risk in F-6 is therefore unmeasured. It is not decision-critical.
- No live `gh event listen` run.

Recommendation: issue as drafted.
