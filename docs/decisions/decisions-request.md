# Taskalisk — Decisions Requested

This is revision 3, dated 2026-11-28. It lists the eight decisions still open about the milestone and ROADMAP views proposed in [ADR 0003](0003-milestone-and-roadmap-upkeep.md). The owner decided the four CRITICAL issues after round 1 of counsel, and they have moved to the [Decisions Ledger](decisions-ledger.md) as ADRs 0004 to 0007. None of the remaining decisions is CRITICAL. Each has its background, its options, the author's recommendation, and the alternatives that were rejected. Section numbers are unchanged from revision 2, so sections 3 to 6 are absent.

## 1. Contents and map

This section shows the open decisions before any detail. The list links to each one, and the figure groups them by area. The decided issues are in the ledger, not here.

- [2. Summary of recommendations](#2-summary-of-recommendations)
- [7. Decision 5: where the sync tool comes from in CI](#7-decision-5-where-the-sync-tool-comes-from-in-ci)
- [8. Decision 6: native GitHub milestones](#8-decision-6-native-github-milestones)
- [9. Decision 7: the board form in v1](#9-decision-7-the-board-form-in-v1)
- [10. Decision 8: the merge path for PR 147 and PR 148](#10-decision-8-the-merge-path-for-pr-147-and-pr-148)
- [11. Decision 9: whether the agent hub tracks installed skills](#11-decision-9-whether-the-agent-hub-tracks-installed-skills)
- [12. Decision 10: visibility of skill-revise-from-feedback](#12-decision-10-visibility-of-skill-revise-from-feedback)
- [13. Decision 11: three refusals to confirm](#13-decision-11-three-refusals-to-confirm)
- [14. Decision 12: three ADR design points to confirm](#14-decision-12-three-adr-design-points-to-confirm)
- [15. Appendix: glossary, prior art and references](#15-appendix-glossary-prior-art-and-references)

```mermaid
mindmap
  root((Open decisions))
    Delivery
      Sync tool source in CI
      Native milestones
      Board form
    Process
      Merge path for PRs
      Hub tracks skills
      Skill visibility
    Confirmations
      Three refusals
      Three ADR design points
```

_Figure 1.1. The eight open decisions, grouped by area. None is CRITICAL, because the four that were are decided and recorded in the ledger._

Decisions 9 and 10 concern the agent hub and a skill repository, not ADR 0003. They are kept here so the list is complete, and they can be answered separately in one line each.

## 2. Summary of recommendations

This section gives the recommendation for each open decision on one page. The column on changes refers to revision 2, which applied round 1 of counsel. Decisions 1 to 4 are no longer listed, because the owner has made them.

| Decision | Recommendation | Changed in revision 2? | Owner action |
| --- | --- | --- | --- |
| 5. Sync tool source in CI | Build the pinned revision from source, with a cache | Wording corrected | Approve building from source |
| 6. Native milestones | No writes and no mismatch diagnostics until a mapping exists | Yes. Revision 1 contradicted itself | Confirm the deferral |
| 7. Board form in v1 | A table for the board. The Mermaid dependency graph stays | Clarified | Confirm the table |
| 8. Merge path | Record the triage result on PR 147, then merge it. For PR 148: decide, revise the ADR, then run the focused review | Yes. The order changed | Authorize the PR 147 merge |
| 9. Hub tracks installed skills | Install records for repository-backed skills, tracked source for local-only ones, and a rule that reinstalling preserves local changes | Rule added | Choose on `flyingrobots/agents#2` |
| 10. Skill visibility | Private now. Publish when the owner chooses to share it and its assumptions are documented | Yes. The "second user" trigger is withdrawn | Confirm private |
| 11. Three refusals | Accept all three, with the cross-repository limit scoped to views | Scope corrected | Confirm |
| 12. Three ADR design points | Confirm the migration of school#75, the fail-closed scope, and the board column precedence | New in revision 2 | Confirm, or change, each point |

_Table 2.1. The recommendation for each of the eight open decisions. Decisions 5, 7 and 11 had all three advisors' agreement in round 1, and decision 12 has not yet been seen by counsel._

With decisions 1 to 4 made, the publisher's contract is settled: views are published to a generated comment, with the workflow token, under a narrow exemption and a classifying guard. Implementation can proceed on that basis while the eight decisions below are answered.

## 7. Decision 5: where the sync tool comes from in CI

This decision asks how the workflow gets a Taskalisk binary. The recommendation is unchanged: build the pinned revision from source, with a cache. All three advisors agree.

### 7.1 Background

Release binaries are out of scope for the cutover issue #32, and the Python compiler is frozen by decision 0001. The view writer can only live in the Rust binary, which has no release artifact.

### 7.2 Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Build the pinned revision from source, with locked dependencies and a cache | No release process is needed. The source is identifiable and auditable. | A cache miss costs a full build. The build time is UNVERIFIED. | Independence now, against build time. |
| B. Wait for release binaries | A download with a checksum. | The feature waits for a release process that is not designed. | A cleaner install later, against delay now. |
| C. Use the Python compiler | Exists today. | It cannot gain the writer. | Not a path to the feature. |

_Table 7.1. Three sources for the sync tool. Option A is the only one that needs nothing new before work starts._

Revision 1 called the pinned build reproducible. That was more than a pinned commit proves. It makes the source identifiable and auditable; it does not prove bit-for-bit identical output across build environments. The workflow must build the approved revision, never the triggering pull request's code.

### 7.3 Recommendation

If this were my project, I would choose option A, record the source commit, and file release binaries as a separate issue.

### 7.4 Alternatives considered

- **Commit a built binary to each repository.** Rejected. A binary in version control is harder to audit than pinned source.
- **Install from a branch.** Rejected. A branch moves.

Decision 5 is low-risk, and nothing waits on it except the workflow itself.

## 8. Decision 6: native GitHub milestones

This decision asks what Taskalisk does with GitHub's native milestones in v1. The recommendation is corrected in revision 2: no writes, and no mismatch diagnostics either, until a mapping exists.

### 8.1 Background

Revision 1 recommended "report mismatches only, no mapping needed". Advisor A pointed out that this contradicts itself: a mismatch is a comparison against an expected correspondence, and without the correspondence nothing can be called a mismatch. The ADR on PR 148 already says this correctly, by deferring the mismatch finding. Revision 1 regressed it.

GitHub lets an issue have one milestone. Advisor B states that this limit is real; it is UNVERIFIED here, because the search made for it returned nothing on the point.

### 8.2 Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. No writes and no mismatch diagnostics. Native metadata may be shown as observed | Honest: it claims nothing the model cannot support. | GitHub's milestone pages may differ from the graph, silently. | Accuracy, against drift nobody is told about. |
| B. Define a mapping, then report mismatches | Drift becomes visible. | The mapping must be designed first. | Visibility, at a design cost. |
| C. Mirror containers into native milestones | GitHub's pages match the graph. | Needs the mapping, and writes a second store. | Convenience, against a second authority. |

_Table 8.1. Three treatments of native milestones. Only option A needs no mapping._

### 8.3 Recommendation

If this were my project, I would choose option A for v1, and take up option B when someone needs the report.

### 8.4 Alternatives considered

- **Match by title.** Rejected. Titles change and can repeat.
- **Match by number.** Rejected. Nothing links a milestone's number to a container.

Decision 6 is the lowest-stakes decision here, and nothing is blocked by it.

## 9. Decision 7: the board form in v1

This decision is about the board only. The recommendation is a Markdown table for the board in v1. The status-coloured Mermaid dependency graph stays, and revision 2 says so explicitly, because revision 1 could be read as dropping it.

### 9.1 Background

The owner reports that GitHub renders Mermaid 12.1.0, which supports `kanban` (OWNER-REPORTED). The `kanban` type is newer than most, and the Markdown rules warn that beta syntax changes between releases.

### 9.2 Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. A Markdown table for the board | Renders everywhere and needs no diagram version. | Plainer than a board. | Reliability, against appearance. |
| B. A Mermaid `kanban` block | Looks like a board. | Depends on rendering that is not checked here. | Appearance, against an unchecked dependency. |
| C. Both | Rich when it renders, legible when it does not. | Twice the output to test. | Richness, against complexity. |

_Table 9.1. Three board forms. All three keep the dependency graph; only the board changes._

### 9.3 Recommendation

If this were my project, I would choose option A for v1, and add the kanban block as a later view version after one live render check. All three advisors agree.

### 9.4 Alternatives considered

- **Ship the kanban block unchecked.** Rejected. A block that fails to render shows nothing.
- **An image of the board.** Rejected. The writer cannot regenerate it.

Decision 7 is reversible: moving to kanban later is a new view version.

## 10. Decision 8: the merge path for PR 147 and PR 148

This decision sets how the two open pull requests reach `main`. Revision 2 changes the order for PR 148 and corrects a contradiction in revision 1 about PR 147.

### 10.1 Background

Revision 1 said in one place that PR 147's gate was satisfied, and in another that neither pull request had a `READY` decision. Advisor A caught the contradiction. The fact is this: a triage review of PR 147 at commit `9c075d3` reached `READY`, but that result exists only in the working session's report. It is not recorded on the pull request. PR 147's checks pass, it has one approval, and it has no review threads.

PR 148's Baker Street decision is `INVESTIGATION_REQUIRED`, because the focused review has not been run. Its ADR and reference page still describe body publishing, which ADRs 0004 to 0007 have superseded; both carry a notice saying so. Advisors A and B both said the focused review should follow the owner's decisions, not precede them. Advisor C said to run it now.

### 10.2 Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Record the triage result on PR 147, then merge it. For PR 148: decide, revise, then review | The gate's record is visible. The focused review examines the design the owner chose. | PR 148 waits for its revision. | One review of the right design. |
| B. Run the focused review on PR 148 now | No waiting. | It reviews a design that is about to change, so it would run twice. | Speed now, against a wasted review. |
| C. Merge PR 148 on a narrower standard | Fast. | `AGENTS.md` provides no waiver; this steps outside the gate. | Speed, by setting the rule aside. |

_Table 10.1. Three merge paths. Option A is the only one that reviews PR 148 once, in its final form._

### 10.3 Recommendation

If this were my project, I would choose option A. Revision 1 recommended running the focused review at once. Advisors A and B are right that it would review a contract about to change.

### 10.4 Alternatives considered

- **Merge PR 147 with no recorded result.** Rejected. The gate requires the decision to be recorded in the merge report, and a result nobody can find is not a record.
- **Close PR 148 and open a new one after the decisions.** Rejected. It discards the review history.

Decision 8 needs one thing from the owner: authorization to merge PR 147 once the triage result is posted. The owner's answers to decisions 1 to 4 are already in the ledger, so the revision of PR 148 can begin.

## 11. Decision 9: whether the agent hub tracks installed skills

This decision concerns `flyingrobots/agents#2`, not ADR 0003. The recommendation stands, with one rule added from advisor A: a reinstall must preserve local changes.

### 11.1 Background

`sync-agents --skill` copies a skill into the hub, and `.skill-lock.json` records installs. Revision 1 could not say whether `footprint` had its own repository. It does: its checkout's origin is `flyingrobots/footprint` (VERIFIED). Both untracked installs in the hub are therefore repository-backed.

### 11.2 Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Track installed bodies | Works with no network. | Duplicated history, large upgrade diffs. | Self-containment, against duplication. |
| B. Track the install record only | Small, and checkable by digest. | The source must be reachable. | Small, against a network dependency. |
| C. Hybrid: records for repository-backed skills, tracked source for local-only ones | Each skill is stored once. | Two rules to keep straight. | Fit, against a second rule. |

_Table 11.1. Three tracking policies. Option C stores every skill exactly once._

The record should name the source repository, the resolved commit, the skill's path and a digest of the installed content. A tag is a useful label, but the commit is the identity. A lock record establishes identity; it is not a backup.

### 11.3 Recommendation

If this were my project, I would choose option C, and add advisor A's rule: a reinstall or upgrade detects local modifications and preserves them before replacing a copy. Without that rule, an installed copy can hold the only version of someone's latest edits.

### 11.4 Alternatives considered

- **Track nothing.** Rejected. Local-only skills would be lost.
- **One archive of every skill.** Rejected. Harder to review than either rule.

Decision 9 blocks nothing in Taskalisk, and can be answered on its own issue.

## 12. Decision 10: visibility of skill-revise-from-feedback

This decision also stands apart from ADR 0003. The recommendation is to keep the repository private for now. Revision 2 withdraws the "second user" trigger and corrects an inconsistency.

### 12.1 Background

Revision 1's summary said to keep the skill private, and its section chose "public later, after a second user". Advisor B caught the mismatch. Advisor A argued the trigger is arbitrary: a second user is neither necessary nor sufficient for a repository to be ready to publish. Advisor C accepted the trigger.

### 12.2 Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Private, until the owner chooses to share it and its assumptions are documented | No obligation to outsiders. Publishing is a deliberate act. | Others cannot install it meanwhile. | Privacy, against reach. |
| B. Public now | Others can use it. | It names internal conventions that are not documented for outsiders. | Reach, against unfinished documentation. |
| C. Public when a second user appears | A clear trigger. | The trigger says nothing about readiness. | A simple rule that tests the wrong thing. |

_Table 12.1. Three visibility policies. Option A ties publishing to readiness, and option C ties it to an event._

### 12.3 Recommendation

If this were my project, I would choose option A. I proposed option C in revision 1, and advisor A's objection is right: readiness is about what the repository exposes and explains, not about who has asked.

### 12.4 Alternatives considered

- **A sanitised public copy.** Rejected. It would drift from the copy actually used.
- **A different public name.** Rejected. The same content still needs the same documentation.

Decision 10 needs one line from the owner, and nothing waits on it.

## 13. Decision 11: three refusals to confirm

This decision asks the owner to confirm three things the ADR declines: a gate task type, automatic closing of containers, and cross-repository views. The recommendation is to accept all three. Revision 2 narrows the third and corrects an overstatement.

### 13.1 Background

Revision 1 implied that each of the three would need a new format version. Advisor A corrected that. Only the gate type does, because it adds a value to the closed `.type` set. A closing policy and a rendering capability are not format changes.

The cross-repository refusal is scoped to this feature: no cross-repository view membership and no cross-repository publishing in v1. It does not remove the compiler's existing ability to follow prerequisites in other repositories. If the workflow cannot read an external prerequisite, the view must say so, and must never drop the dependency.

### 13.2 Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Accept all three | The format stays at `issue-dag/2`. Closing a milestone stays a human act. v1 publishes in one repository. | A gate is expressed through ordinary edges. | A narrow v1, against directness. |
| B. Accept some | Targets only what the owner disagrees with. | Each exception needs its own design. | Flexibility, against scope. |
| C. Reject all three | More capability sooner. | Three designs that do not exist. | Capability, against undone design. |

_Table 13.1. Three responses to the refusals. Option A needs no new design._

### 13.3 Recommendation

If this were my project, I would choose option A. All three advisors agree.

### 13.4 Alternatives considered

- **Add a gate type without a version change.** Rejected. Changing a closed set is a format change.
- **Close a container when its children close.** Rejected. Closed children do not mean the outcome was accepted.

Decision 11 costs nothing to confirm, and it keeps v1 small.

## 14. Decision 12: three ADR design points to confirm

This decision is new in revision 2. Advisor B noted that three owner-level points from the ADR's review were missing from revision 1. The ADR on PR 148 already takes a position on each, so the recommendation is to confirm those positions, and the owner may change any of them.

### 14.1 Background

The first point is school#75. It lists tasks directly, so under the ADR's definition it is a milestone and not a ROADMAP, and the School repository would start with no root. The ADR's decision 29 proposes a migration: create milestone containers, move the tasks under them, and preview the result first.

The second point is the fail-closed scope. The ADR fails the whole run when the compile is invalid or incomplete, and skips only the affected views for a local finding, such as bad markers in one body. One bad issue can therefore freeze every view until it is fixed.

The third point is the board's column precedence, which decides the column of a task that fits two. The ADR's reference page gives a first-match order of eight columns.

### 14.2 Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Confirm all three as the ADR states them | No redesign. The focused review examines a settled text. | A whole-run failure makes one bad issue visible everywhere. | Consistency, against a wide failure. |
| B. Confirm the migration and precedence, and narrow the failure scope to affected views | A bad issue freezes less. | Needs a per-view validity rule that does not exist. | Smaller failures, against new design. |
| C. Reopen all three | Full freedom. | Delays PR 148 further. | Choice, against time. |

_Table 14.1. Three ways to settle the ADR's open design points. Option A keeps the text that PR 148 already carries._

### 14.3 Recommendation

If this were my project, I would choose option A. A whole-run failure is loud, and a stale view that looks current is the failure this feature exists to prevent. I would revisit the scope only if frozen views became a practical nuisance.

### 14.4 Alternatives considered

- **Treat school#75 as the ROADMAP anyway.** Rejected. It would make "milestone" mean two things.
- **Let a task appear in two board columns.** Rejected. The counts would no longer add up.

Decision 12 exists so that nothing in the ADR is settled by silence. Each point is the owner's to change.

## 15. Appendix: glossary, prior art and references

This appendix defines the document's terms, names the earlier work it builds on, and says where the sources are. Status tags follow the review skill: VERIFIED, CITED, OWNER-REPORTED, UNVERIFIED and CONTRADICTED.

### 15.1 Glossary

| Term | Meaning |
| --- | --- |
| CRITICAL | A decision that grants authority, can lose human work, or changes what can happen without a person noticing. Only the owner decides it. |
| Container | An issue with `.kind: container`, which groups other issues through `.children` and never blocks. |
| Milestone | A container whose children are tasks. |
| ROADMAP | The root container, whose children are milestones. |
| View | Generated text that shows a milestone or the ROADMAP: a summary, a board, a graph or a table. |
| Region | Text between a pair of view markers in an issue body. |
| Generated surface | Where a view is published: a region in a body, or a designated comment. |
| Trust entry | An explicit `--trust` grant that makes a bot's body edits admissible. |
| History check | Reading GitHub's edit history after a write, to see whether a human revision was overwritten. |
| Propose-then-apply | The rule in `AGENTS.md` that issue writes are proposed and approved before they are applied. |

_Table 15.1. Terms used in this document. "Generated surface" and "history check" are new in revision 2._

### 15.2 Prior art

Taskalisk's own decisions shape this work. Decision 0001 froze the Python compiler, and decision 0002 made every output line follow a versioned schema. ADR 0003, on PR 148, proposes the views this document asks about. The School repository's milestone bodies came from a prototype for issue #68 that is not on `main`; they show the layout the owner likes, and they also show that hand-maintained views go stale. This document differs from the ADR in two places, both prompted by the advisors: it treats the comment as a first-class placement, and it replaces the flat write limit with a classification.

### 15.3 References

The sources for the decided issues are cited in ADRs 0004 to 0007 and in the round 1 appendix of the [Decisions Ledger](decisions-ledger.md). The open decisions in this revision rest on the repository's own files, which each section names.
