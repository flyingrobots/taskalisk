# Decision recheck: BS-2026-12-07-taskalisk-pr-281-r6

- Case: BS-2026-12-07-taskalisk-pr-281-r6, round 6, head `614ed9fb7bd53f1e47adf187060e27913d923878`.
- Edition checked: `case.json` canonical digest `90e4bdc2b6bbb91f1e26a9b778d33f5d16c04b112197f04ed0acfbe00d43cd5e` (recomputed here; it matches `papers/manifest.json` "current"). Rendered `papers/CASE_FILE.md` carries the new fields (L974-L979 F-32, L1046 F-34, L1292 RU-22a, L1480 notes.checker, L1491 decision_statement); `papers/ERRATA.md` carries E-21.

## Reviewer basis

SEQUENTIAL_SELF_CHECK. I am the same context that wrote `DECISION_CHECK.md` and proposed the seven fixes under recheck, so this recheck is anchored on my own proposals.

**Newly read for RU-24 and the decision statement only, as data:**

- `evidence/front_office/pr-state-read2.json` (sha256 1ab1f374...)
- `pr-threads-read2.json` (bbf94c47...): only the thread metadata (`isResolved`, `isOutdated`, `path`). I did not read the thread or review bodies.
- `coderabbit-check-614ed9f.json` (bc83b5c6...)
- `retrieved-at.txt`
- `branch-protection-main.txt` (422e6131...)

No tests were rerun. No source in the subject changed: the head is still 614ed9f, and the worktree is clean.

## Fixes 1 to 7: applied as worded?

| Fix | Result | Evidence and notes |
| --- | --- | --- |
| 1. Decision statement | HOLDS | Present (notes.decision_statement, CASE_FILE L1491). It follows the proposed wording, adds the gate facts, and keeps every coverage limit I listed. READY is scoped to "Baker Street component, merge-gate item 1, at 614ed9f". The gate facts are checked in the RU-24 table. |
| 2. notes.checker | HOLDS | Replaced with round-6 text. It names FRESH_AGENT for the first check and "same context" for this recheck, and states that the seven fixes did not change a severity, disposition or the decision. |
| 3. F-34 origin | HOLDS | INTRODUCED. The round6 note cites the absent base text and E-21. |
| 4. F-32 precision and K6-O-1 | HOLDS | Fixed as listed below. RU-22 keeps its original words with a "[superseded by RU-22a]" pointer, and RU-22a supersedes them. That preserves the original as the errata rule requires. |
| 5. P-17 rationale | HOLDS | The oracle is now attributed to the skill's rule read with #387's Outcome, "not from criterion 9's words". It cites my kpromote validation, which exists (`kpromote/results.json`, 978f4e23...). |
| 6. E-20 timestamp | HOLDS | Marked "13:24:00Z (estimate ...)", now earlier than the check. |
| 7. Evidence locations | HOLDS | `header.evidence_locations.checker` lists my artifacts, and a new `merge_gate_reads` entry lists the gate reads. |
| E-21 | HOLDS | Append-only. It lists the originals and the corrections and records "affected decisions: None", which is correct. |

_Table 1. The seven record fixes and E-21, checked against the new edition._

Fix 4 in detail:

- **Mechanism:** it now says "replacing 'without waiting' ... and removing", and adds K6-O-1 with L131-L132. The comment quote matches T#L131-L132.
- **Decision relevance:** "replace or remove 'without waiting', words criterion 9 does not name". The kills it cites (M-A-1; checker Table 2) exist.
- **Disclosure:** updated.

**New claims introduced by the fixes.** Each is checked against evidence:

- The F-32 decision relevance says "removal or replacement of 'repost', 'exit', 'still open' and the resume branches is killed". This is supported by my k6-drop-repost-sentence, k6-repost-replaced-by-wait, k6-exit-replaced-by-wait, k6-still-open-to-closed and the three branch mutants, and by the blind pass's M-A-1.
- The F-33 decision relevance now ends "..., and L135-L138 ends a bot wait when the window has ended". This is accurate: SKILL.md L136-L138 says "or the bot window has ended, for a wait on the review bot". The sentence now repeats its point. Tidying it is optional, and it is not a record defect.

None of the fixes changes a severity, a disposition, path to READY (`[]`) or the decision (READY).

## RU-24 and the decision statement against the reads

| Statement | Result | Evidence |
| --- | --- | --- |
| Read at 13:33:43Z | HOLDS | `retrieved-at.txt` line 2. |
| Ten workflow checks COMPLETED SUCCESS, named as listed | HOLDS | `statusCheckRollup` in pr-state-read2: Changelog ×2, Offline tests 3.9 and 3.13, Vendored writer provenance, Rust workspace, Rust native runner (macOS), Rust planning bounds (release), Mermaid and Graphviz golden diagrams, all COMPLETED SUCCESS. `headRefOid` is 614ed9f. |
| CodeRabbit check NEUTRAL, "Review rate limited"; CodeRabbit has not reviewed 614ed9f | HOLDS | The rollup has CodeRabbit COMPLETED NEUTRAL. The check file has conclusion neutral, title "Review rate limited", and every step Skipped. `latestReviews` has no CodeRabbit review after 12:43:35Z. |
| main has no branch protection (HTTP 404), so no check is formally required | HOLDS | `branch-protection-main.txt`: "Branch not protected", 404. |
| 4 review threads, all resolved, 0 unresolved | HOLDS | `reviewThreads.nodes`: 4, `isResolved` true ×4. All four are outdated and all on SKILL.md. |
| 0 open review requests | HOLDS | `reviewRequests: []`. |
| reviewDecision CHANGES_REQUESTED from CodeRabbit's review of ac6adea; mergeStateStatus BLOCKED; mergeable MERGEABLE | HOLDS (state fields); SUPPORTED BY INFERENCE (which head the review covers) | The fields match. `latestReviews` shows coderabbitai CHANGES_REQUESTED at 2026-12-07T12:43:35Z with no commit oid in the read. 614ed9f was committed at 12:57:55Z and ac6adea at 12:37:32Z (`git log`), so the review predates 614ed9f, which is consistent with it covering ac6adea. |
| The ac6adea thread was "replied to and resolved by the commissioning session with the fix 614ed9f and its test"; "CodeRabbit has not replied" | NOT CHECKED (REPORTED) | Settling this needs the thread bodies, which I did not read. The resolved state is verified. The reply's content and CodeRabbit's silence are the front office's report. That the fix is verified (F-30 repaired) is this case's own finding. |

_Table 2. RU-24 and the decision statement checked against the merge-gate reads._

**Decision statement scope.**

- It scopes READY to merge-gate item 1 and does not claim the repository gate is met.
- It states that GitHub reports CHANGES_REQUESTED and BLOCKED, and tells the reader to re-read the gate before merging.
- It keeps the coverage limits visible.

That satisfies the records rule.

**Optional additions to the decision statement.** Neither is required.

- It says "workflow CI green (ten checks)" without RU-24's qualifier that no check is formally required, because main has no branch protection. AGENTS.md item 3 speaks of "required" checks, so adding "(main has no branch protection; no check is formally required)" would give the reader the same basis RU-24 records.
- It could say that BLOCKED persists until CodeRabbit's stale CHANGES_REQUESTED review is superseded or dismissed. Whether and how to clear it is a merge-gate judgement for the front office and the user, not for this case.

## Recheck of the decision

Nothing in the new edition changes the findings, dispositions or path to READY that `DECISION_CHECK.md` examined. The exact draft decision still holds:

READY: the Baker Street component (merge-gate item 1) for PR flyingrobots/taskalisk#281 at `614ed9fb7bd53f1e47adf187060e27913d923878`. There are no CRITICAL or HIGH findings, no REQUIRED_REPAIR or INVESTIGATE obligations, and the path to READY is empty. 18 follow-ups are batched. The repository merge gate is not shown as met: GitHub reports reviewDecision CHANGES_REQUESTED (CodeRabbit's review predating 614ed9f) and mergeStateStatus BLOCKED as of 13:33:43Z.

## Recommendation

**Issue as drafted.** All seven fixes are applied as worded. They introduce no unsupported claim. RU-24's two thread-content statements are reported rather than verified here, and the record already attributes them to the front office's reads. The two decision-statement additions above are optional.

Limits:

- This is a sequential self-check of my own proposals.
- The thread bodies were not read.
- The merge decision itself, including how the standing CodeRabbit CHANGES_REQUESTED is handled, is outside this case.
