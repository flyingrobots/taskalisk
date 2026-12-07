# Decision recheck, case BS-2026-12-07-taskalisk-pr-281-r5

- **Reviewer basis:** same context as `DECISION_CHECK.md`, so this is a SEQUENTIAL_SELF_CHECK.
  - I proposed the record fixes I am now checking, so I cannot give an independent read of whether they were applied.
  - I did not author the subject, `case.json` or `mkcase5.py`.
- **Draft checked:** `papers/CASE_FILE.md`, case-input-sha256 `429d1fe8b21b078bce8b2e6e5cabf3fa299e5d995f2e8dd2e52f27b3f38336af`.
  - I recomputed the digest from `case.json` and it matches.
  - The first edition, `9752119e…`, is kept under `papers/versions/`.
- **Exact draft decision:** READY, with `path_to_ready` `[]`.
- **What I read:**
  - from `case.json`: F-22, F-24, F-25, F-26, F-30, F-31, E-18, E-19, RU-18, R-13, R-14, P-14, `notes.checker`, the header and the coverage matrix;
  - from `evidence/front_office/`: `pr-state-read2.json`, `pr-threads-read2.json`, `coderabbit-ac6adea.json`, `retrieved-at.txt` and `COMMANDS.md`;
  - from the subject: SKILL.md L114-L137 and L155-L162.
- **Nothing executed this time.** The PR text is treated as data.

## Required changes from the first check

| Item | Result | Evidence |
| --- | --- | --- |
| R-14 for F-31; P-14 | HOLDS | Repair IDs R-1 to R-14 are unique. F-31 has `repair: R-14`. P-14 cites R-14. |
| E-18 (R-12 `new_claims`; Agency and Watson origin) | HOLDS | E-18 keeps the original wording and corrects it. F-31's `history` names WATSON_REPAIRS.md L125 and the three round-4 checker passes. |
| E-19 (record fixes) | HOLDS | — |
| F-31's line between "Run" and "Never run" | HOLDS | `decision_relevance` gives the capital-R explanation and cites the checker's "Do not Run the" mutant. |
| F-31's clause (b) reasoning | HOLDS, minor | The sentence "no named audience is shown to take a wrong action…" is unchanged. It does not add the fuller reasoning I suggested: a maintainer who relies on the test comment, and why FOLLOW_UP is still right. That was a suggestion, not one of my required items, so this does not block. |
| F-22, F-24, F-25 and F-26: `round5` and `decision_relevance` | HOLDS | All four now say the finding was repaired and verified this round, and cite the checker k5 mutants or the replay. F-24's `round5` still contains "Remains recorded FOLLOW_UP in round 4". That is history and is accurate. |
| Coverage rows | HOLDS | Notes are now specific to each row. The Repository conventions row says F-25 and F-26 were repaired, cites the replay, and names F-31. |
| `notes.checker` | HOLDS | It records FRESH_AGENT for the first check and SEQUENTIAL_SELF_CHECK for this recheck. |
| Header `evidence_locations` and `authorized_actions` | HOLDS | They now list front_office, prior_case, checker and merge_gate_reads, and give the front office's actual authority. |

_Table 1. Results for the changes the first check required._

## New material

| Item | Result | Evidence and reasoning |
| --- | --- | --- |
| The CodeRabbit thread maps to F-30 | HOLDS | See "The CodeRabbit thread and F-30" below. |
| CodeRabbit's claim that the handoff "repeats without ending" does not change F-30's severity | HOLDS (LOW) | See "The CodeRabbit thread and F-30" below. |
| F-30 stays a HYPOTHESIS | HOLDS | A second reader of the same sentence is one more reading of one source, not a demonstration of agent behaviour. The textual fact is already in the mechanism. FOLLOW_UP follows from LOW, and no acceptance criterion is violated: criterion 8 is met as written. |
| F-30's `round5` note | HOLDS, with two additions requested | It is accurate and cites the saved thread, labelled REPORTED. It should add two things: (i) the restarted-worker point, which W-R-3 does not cover, as part of R-13's scope or as a note; (ii) the reason the cycle ends, citing the SKILL.md text that anchors the window to undrafting (L155) and the bound clause (L136-L137). |
| RU-18's merge-gate facts | HOLDS, except one claim | See "Merge-gate facts in RU-18" below. |
| READY against criterion 11 and the requested decision | UNRESOLVED as presented | See "READY against criterion 11" below. |

_Table 2. Results for the material added after the first check._

### The CodeRabbit thread and F-30

- **Mapping.** The thread is on SKILL.md L135-L136, the clause "resumes you only after all the head's checks have completed or the bot window has ended". Its claim is that the condition is not keyed to the reason for the wait, so a worker waiting only on the bot can be resumed once the checks complete. That is F-30's mechanism exactly. R-13's W-R-3 wording ("resumes you only when what the handoff waits for has happened: …if it waits on CI, or …if it waits on the review bot") is the fix CodeRabbit asks for.
- **One new element.** CodeRabbit also asks the skill to state what a restarted worker does when its wait is still open, for example re-posting its handoff without a new pass through the wait. W-R-3 does not cover that. It is a small extension of R-13, not a new mechanism.
- **"Repeats without ending" is not supported by the text.**
  - The window is anchored to undrafting, not to a handoff: "After undrafting, the review bot gets a bounded window, 10 minutes by default, measured by the coordinator" (L155-L156).
  - Once that window ends, the second disjunct ("or the bot window has ended") holds, and a resume is correct.
  - The coordinator's own wait is also bounded: "bounds its wait: if the bound passes first, it reports to the user" (L136-L137).
  - So the handoff-and-resume cycle ends when the window does, which is F-30's recorded impact.
  - One caveat: if a restarted listener restarts the window (F-16), the window can stretch, but only once per review event. That is still bounded and already recorded under F-16.
- CodeRabbit itself labels the thread "Minor". Its claim does not support raising F-30 above LOW.

### Merge-gate facts in RU-18

`pr-state-read2.json` and `pr-threads-read2.json` show, at head ac6adea:

- all 10 named checks COMPLETED SUCCESS, plus one superseded Changelog run CANCELLED;
- 0 review requests;
- 4 threads, 1 of them unresolved (CodeRabbit, not outdated);
- a CodeRabbit CHANGES_REQUESTED review of ac6adea at 12:43:35Z;
- `reviewDecision` CHANGES_REQUESTED and `mergeStateStatus` BLOCKED.

The read time is 12:52:09Z, from `retrieved-at.txt`.

One claim has no saved evidence: "main has no branch protection (HTTP 404)". No file holds that read, and `COMMANDS.md` lists neither it nor `coderabbit-ac6adea.json`. Either save the read and its command, or drop the claim. The claim is not decision-relevant, because the AGENTS.md gate does not consult branch protection.

### READY against criterion 11

The Agency's own decision stays READY on the substance:

- No finding is REQUIRED_REPAIR, INVESTIGATE, CRITICAL or HIGH.
- The thread adds no new finding.

The presentation is the problem:

- The requested decision is "Whether PR #281 is READY to merge under the repository's merge gate".
- Acceptance criterion 11 includes "no unresolved review threads".
- At the second read that criterion is unmet, and the case says so only inside RU-18.
- The paper's first line, which a public case post will repeat, reads only "Decision: READY.".
- A maintainer or a merging agent reading that line would take a wrong action: merging while the gate fails.

The remedy is to scope the decision statement, not to change the decision value. The Agency cannot satisfy criterion 11 itself: it is the merge gate, and it includes the Agency's own READY. See required change 1.

## Required changes before issue

1. **Scope the decision statement.** In the case decision statement (in `notes`, or wherever the builder renders it beside "Decision: READY"), and in the public case comment, say plainly:
   - this READY is the Baker Street component of the AGENTS.md gate at ac6adea;
   - at 12:52:09Z the repository merge gate was **not met**: there was 1 unresolved CodeRabbit thread (substance F-30, R-13), and CodeRabbit's CHANGES_REQUESTED review of ac6adea stood;
   - a merge needs that thread resolved by a fix with a test or by an answer the reviewer accepts, followed by a fresh read of the gate.

   Alternatively, restate the header's `requested_decision` and criterion 11 so that they ask only for the Baker Street component. That would be a post-hoc header change and needs an erratum, so the first option is cleaner.
2. **Save or drop the branch-protection claim.** Save its evidence (command, output, time) or remove it from RU-18. Add `coderabbit-ac6adea.json`, and the protection read if kept, to `COMMANDS.md`.
3. **Optional additions to F-30's `round5` note:** the source citations for why the cycle ends (L155-L156, L136-L137), and CodeRabbit's restarted-worker request as a recorded extension of R-13's scope.

None of these changes a material conclusion. Change 1 makes the scope of the decision visible. Applied as worded, they need no further recheck.

## Note for the user (not a case obligation)

- The thread's two routes have different costs:
  - **A fix:** R-13's W-R-3 wording plus its asserted phrase, about 15 minutes. It moves the head, so the case would need a new round.
  - **An answer:** CodeRabbit would have to accept it.
- Which route to take is the author's call. This case is not authorized to reply to the thread or resolve it.

## Recommendation

**Revise, then issue.** READY holds for the Baker Street component. Before issue, the decision statement must say that the repository merge gate is not met at ac6adea because of the unresolved CodeRabbit thread (F-30), and the branch-protection claim must be backed by saved evidence or removed.
