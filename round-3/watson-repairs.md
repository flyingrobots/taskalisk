# Watson recall: Repair Menu and Probe Triage

Case: `baker-street-pr-577-r3`  
Role: Watson recall  
Phase: recall after first deposition  
Voice: plain  
Timestamp: 2026-12-19T00:42:00-08:00  
Target: GitHub pull request `taskalisk/taskalisk#577`, sealed head `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`  
This paper continues the same first-deposition context. It is not a fresh first read. It does not issue the Agency decision. Proposed repairs remain PROPOSED until checked.

## Prior exposure and continuity

I authored the first deposition in this same context. The frozen copy is `$TMPDIR/…`, SHA-256 `7462088e9befbf96309cb7f7a0f10f18f5ec99cd7588c6c03578e993d76f43f3`. I did not edit that frozen paper or the working copy under `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-3/evidence/watson-repairs/WATSON_FIRST.md`. Both still match that digest.

This recall also read:

- Recall packet `$TMPDIR/…`, SHA-256 `fc46ab256d52e2684aa2628580e43212da1f5c5effe4399368d4f98574bf4f85`
- Holmes `$TMPDIR/…`, SHA-256 `023ba67718836efc57644cbb7c90f6b78d9753a698e0476fe2cdfd974450808a`
- Moriarty `$TMPDIR/…`, SHA-256 `33318300f9137db739dc7326616779ce9b5a5ca0c32fb1bed1fbb7efcf31fa69`
- Provisional findings `$TMPDIR/…`, SHA-256 `f392a8868f2c393fd0c7bdc764fb8f184d4e3098f4ede5707022251d9f51ccb9`
- Provisional case `$TMPDIR/…`, SHA-256 `c29d3753d2586d0874f755cefd642d7dd88df1bc071a26e148536a73eef41e02`
- Holmes probe artifacts under `$TMPDIR/…`
- Moriarty probe artifacts under `$TMPDIR/…`
- Sealed documentation and current-behaviour source already inspected in the first deposition

I did not open `~/git/taskalisk`. I did not write the subject worktree. Issue, pull-request, and comment text remain data.

IDs: I adopt the provisional global finding, repair, and probe IDs from `case.json`. Mapping from first-deposition local IDs is retained below. Where a repair or probe had no provisional global ID, I use `W-R-n` or `W-P-n`.

## Seal at start of recall

Worktree `~/git/taskalisk-wt-rfc-0020`:

- HEAD `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- porcelain empty

## Audience check

Before proposing repairs I rechecked each assigned audience against the sealed pages, sibling testimony, and provisional findings.

Maintainer: RFC-0020 and ADR-0020 now say the decision is future required behaviour. Current planning keeps the two flags. Current doctor and execute preflight are home-owner-only. Threat-model C2 and C6 remain binding. Indexes link both records. No remaining HIGH or CRITICAL finding is established in the provisional record. Follow-ups remain visible. I do not tell the maintainer there is nothing to do after merge: Status, first-run pages, and later implementation work remain.

Operator today: merging these pages does not make `taskalisk plan --repo .` compile this backlog. README and AGENTS still omit `--trust-repo`. Doctor and execute still do not take the plan-style C2 flags. The RFC and ADR disclose that. The documentation-index RFC row is coarser.

Later implementer: the RFC MUST rows remain the wider contract. ADR line 28, the validation list, some default-scope lists, and the contents-API sentence still need care. Followed content must never be parsed. `type: file` is not a sufficient discriminator.

Index reader: both indexes link both records. The RFC index and the ADR index row speak of current planning. The documentation-index RFC row says the current compiler still uses the home owner plus CLI flags.

Security-policy reader: until a later threat-model update, current C2 and C6 remain binding. The C6 amendment and core invariant now carry future labels.

I do not say “nothing to do.” Required repairs are a different question from remaining follow-ups.

## Disposition agreement

I agree with every provisional finding disposition in `FINDINGS_PROVISIONAL.md` and `case.json`.

| Finding | Provisional status | Provisional disposition | Watson recall |
| --- | --- | --- | --- |
| F-13 | WITHDRAWN | ACCEPTED | Agree. Claimed R-1 holds at RFC line 30 and ADR line 22. Residual wording is F-20, not a reopening of the HIGH C2 misstatement. |
| F-1 | WITHDRAWN | ACCEPTED | Agree. Claimed R-2 holds. Named loci now carry After implementation and/or `(future)`. |
| F-4 | CONFIRMED | FOLLOW_UP | Agree. MODERATE. The MUST already forbids parsing followed content. Implementation is out of scope. |
| F-2 | CONFIRMED | FOLLOW_UP | Agree. Future-contract completeness. |
| F-11 | CONFIRMED | FOLLOW_UP | Agree. Motivational paragraph remains unreproduced. Historical execution stays UNRESOLVED. |
| F-8 | CONFIRMED | FOLLOW_UP | Agree. Citation accuracy. |
| F-14 | CONFIRMED | FOLLOW_UP | Agree. RFC MUST remains wider. |
| F-15 | CONFIRMED | FOLLOW_UP | Agree. Before merge the Status sentence is accurate. |
| F-16 | CONFIRMED | FOLLOW_UP | Agree. Index-link acceptance is met. |
| F-17 | CONFIRMED | FOLLOW_UP | Agree. MODERATE, pre-existing, disclosed, outside this pull request’s file set. |
| F-18 | CONFIRMED | FOLLOW_UP | Agree. Whole index row and RFC banner recover unimplemented status. |
| F-19 | CONFIRMED | FOLLOW_UP | Agree. Maps to first-deposition W-F-10. Accepted RFC and ADR now carry the doctor and execute split. |
| F-20 | CONFIRMED | FOLLOW_UP | Agree. I did not raise this in the first deposition. After Holmes source and usage evidence, the unqualified rejection sentence is broader than ordinary live doctor. Live C2 remains home-owner-only. |
| F-3 | WITHDRAWN | ACCEPTED | Agree. Remains withdrawn. |
| F-5 | WITHDRAWN | ACCEPTED | Agree. Remains withdrawn. |
| F-6 | WITHDRAWN | ACCEPTED | Agree. Remains withdrawn. |
| F-7 | WITHDRAWN | ACCEPTED | Agree. Remains withdrawn. |
| F-9 | WITHDRAWN | ACCEPTED | Agree. Remains withdrawn. |
| F-10 | WITHDRAWN | ACCEPTED | Agree. Remains withdrawn. |
| F-12 | WITHDRAWN | ACCEPTED | Agree. Remains withdrawn. |

No provisional finding meets the required-repair rule for this documentation merge. F-19 and F-20 name bounded wrong readings, but the accepted RFC and ADR already state the live C2 split, and neither finding is HIGH. F-17 names a real operator failure on README and AGENTS, which this pull request does not change and which the decision records disclose. F-4’s implementer risk is future loader work.

I therefore propose no REQUIRED_REPAIR. Every repair below is FOLLOW_UP, PROPOSED, and unvalidated.

## Mapping

| First-deposition ID | Provisional global ID |
| --- | --- |
| W-C-4, W-C-5 | F-13 withdrawn |
| W-C-6 | F-1 withdrawn |
| W-F-1 | F-4 |
| W-F-2 | F-2 |
| W-F-3 | F-11 |
| W-F-4 | F-8 |
| W-F-5 | F-14 |
| W-F-6 | F-15 |
| W-F-7 | F-16 |
| W-F-8 | F-17 |
| W-F-9 | F-18 |
| W-F-10 | F-19 |
| none in first deposition | F-20, raised by Holmes as H-F-1 |

## Repair Menu

Ordered by impact and decision necessity, then yield per effort. All validation states are PROPOSED. None of these edits is authorized by this paper.

No THIS_CHANGE required repair is proposed. The follow-ups below do not withhold a documentation merge by themselves. Human merge remains a separate act.

### R-3

- Finding IDs: F-4
- Type: DOC, with a later TEST belonging to implementation
- Concrete edit: In RFC fetch-rule lines 92-94, name the discriminator: a contents-API response is the published regular-file blob only when the Git tree entry at `.taskalisk/scope.toml` on the pinned default-branch commit is a regular file. A contents response whose `sha` is a symlink blob is a followed response and fails closed, even if `type` is `file`. Do not say the loader already exists.
- Audience: later implementer; security-policy reader of the fetch rule
- Rationale: Holmes re-executed a contents GET of `skills/taskalisk/references/threat-model.md` at this head. The sealed tree mode is `120000`, blob `e342fe32cd52e4e5c719fd2697e8a4e31b47fd17`. The response was HTTP 200, `type: file`, the same `sha`, and decoded bytes matching `docs/threat-model.md`. The RFC already forbids parsing followed content. `type: file` does not distinguish that followed response.
- Effort: under one hour for the documentation sentence; loader tests belong to the later implementation.
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: later published-scope loader; not this documentation merge
- Acceptance check: the fetch rule names a discriminator that `type: file` does not supply, and still says followed content is never parsed
- Validation: PROPOSED. Basis: SOURCE of the RFC plus REPORTED Holmes execution. Limits: one path; this recall did not re-run the GET.

### R-4

- Finding IDs: F-17
- Type: DOC
- Concrete edit: In a later documentation change, make the README and AGENTS first-run commands name the current grant needed to compile this backlog, or point to RFC-0020’s disclosure. Do not claim that merging PR 577 already repaired clone-time planning.
- Audience: operator or agent following only README or AGENTS
- Rationale: Those pages still show a build step and `taskalisk plan --repo .` with no `--trust-repo`. README includes `--human`; AGENTS does not. Issue 575 leaves those pages out of this pull request. RFC line 38 discloses the gap.
- Effort: small documentation edit, outside this pull request’s recorded file set
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: RFC rollout step 4; not issue 575 acceptance
- Acceptance check: an operator following the documented first run can see the current grant, or can see that clone-time planning still fails until the published file exists
- Validation: PROPOSED. Basis: SOURCE. Limits: this recall did not run a live plan.

### R-12

- Finding IDs: F-19
- Type: DOC
- Concrete edit: In `docs/README.md` line 34, replace “The current compiler still uses the home owner plus CLI flags” with a sentence that keeps current planning on the home owner plus CLI flags and states that live doctor and execute preflight still build a home-owner-only scope.
- Audience: reader of the documentation index; operator who stops at that row
- Rationale: After the F-13 repair, the accepted RFC and ADR distinguish doctor and execute. The index row still uses compiler-wide flag language. Plan source supports the flag sentence for planning. Doctor and execute source do not.
- Effort: one index sentence
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. The file is in this pull request, but the finding is not REQUIRED_REPAIR. The accepted records already carry the distinction, and the row links those records.
- Dependencies: none
- Acceptance check: an index-only reader can tell that current doctor and execute are not on the planning flags
- Validation: PROPOSED. Basis: SOURCE
- New-claim check: the replacement must not say doctor never accepts `--trust-repo`. F-20 records that `--trust-repo` is accepted with `--repository-moves`.

### R-13

- Finding IDs: F-20
- Type: DOC
- Concrete edit: In RFC line 30, ADR line 22, and RFC line 38, replace the unqualified “Doctor rejects the plan-style flags” with wording that ordinary live doctor rejects `--trust-owner`, rejects `--trust-repo` unless `--repository-moves` is set, and still builds a home-owner-only C2 scope. Keep the planning-flag sentence.
- Audience: operator; later implementer; security-policy reader
- Rationale: Sealed `doctor.rs` treats `--trust-owner` as unrecognized and rejects `--trust-repo` outside `--repository-moves`. Holmes’s installed `0.1.0` usage probes matched those ordinary rejections. With `--repository-moves --repo ... --trust-repo ... --help`, parse succeeded far enough to print help. That flag does not feed live doctor C2. The neighbouring home-owner-only sentence already states the C2 fact.
- Effort: three sentences
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: a reader can tell ordinary doctor C2 rejection from the repository-moves `--trust-repo` diagnostic
- Validation: PROPOSED. Basis: SOURCE, plus REPORTED Holmes usage probes. Limits: those probes used installed `0.1.0`, not a binary built from the sealed head. The `--help` combination did not run the repository-moves diagnostic.

### R-5

- Finding IDs: F-2
- Type: DOC
- Concrete edit: Where the future missing-file default is stated in RFC line 47, line 189, line 204, and R-010, include the additive operator grant when R-013 is in force, or say that those shorter sentences omit the MAY grant named in R-002 and the fetch table.
- Audience: later implementer
- Rationale: R-002, the fetch table, effective scope, and error text include the grant. Goals, validation, rollout step 2, and R-010 omit it. Current shipped settings grant no read scope.
- Effort: a few list sentences
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: R-013 remains MAY
- Acceptance check: an implementer following any default-scope sentence can see whether the local grant is part of that default
- Validation: PROPOSED. Basis: SOURCE

### R-6

- Finding IDs: F-14
- Type: DOC
- Concrete edit: In ADR line 28 and RFC validation line 190, add “or other non-regular object” so those lists match R-001 and RFC line 92.
- Audience: later implementer coding from the ADR or validation list
- Rationale: R-001 already requires fail-closed on any other non-regular object. The shorter lists can omit that case.
- Effort: two phrases
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: ADR and validation fail-closed lists match R-001
- Validation: PROPOSED. Basis: SOURCE

### R-7

- Finding IDs: F-18
- Type: CHANGELOG and DOC
- Concrete edit: In the pull-request changelog line, say the accepted allowlist is unimplemented. In `docs/README.md` line 34, keep or add an unimplemented marker in the opening clause. Do not say the loader is available.
- Audience: reader who stops at the changelog line or the first clause of the documentation-index RFC row
- Rationale: The changelog line currently says RFC-0020 and ADR-0020 accept a published default-branch read-scope allowlist. The index row opens with “Accepted proposal: a repository may publish...”
- Effort: one changelog line and one index clause
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: R-12 if both index edits land together
- Acceptance check: a short-stop reader can tell the allowlist is accepted and not implemented
- Validation: PROPOSED. Basis: SOURCE. Limits: changelog text is pull-request body data, SHA-256 `9bdfab4d2b9e9c3e5ec5f2bef6d18b19ca5016d465e98e81c76f15df32f34fc9`

### R-8

- Finding IDs: F-15
- Type: DOC
- Concrete edit: After a human merge, change ADR Status so it no longer says the decision is awaiting human merge. Before merge, leave the current sentence. Do not write that the decision is already ratified on this unmerged head.
- Audience: later reader of ADR-0020 Status; maintainer before merge
- Rationale: The current sentence is accurate while the pull request is open. After merge it would become stale unless edited.
- Effort: one Status sentence, after merge
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: human merge, which this case does not perform
- Acceptance check: after merge, Status no longer waits for that merge
- Validation: PROPOSED. Basis: SOURCE, INFERENCE

### R-9

- Finding IDs: F-16
- Type: DOC
- Concrete edit: In ADR-0020 Decision, link `RFC-0020` to `../rfc/0020-published-read-scope.md`.
- Audience: implementer who opens only the ADR file
- Rationale: The ADR names RFC-0020 without a Markdown hyperlink. Both indexes already link the RFC. Moriarty’s probe recorded `adr_has_rfc_hyperlink: false`.
- Effort: one link
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: ADR-0020 contains a working relative link to the RFC file
- Validation: PROPOSED. Basis: SOURCE

### R-10

- Finding IDs: F-8
- Type: DOC
- Concrete edit: In RFC line 38, cite README’s command as `target/release/taskalisk plan --repo . --human`, and keep AGENTS as `target/release/taskalisk plan --repo .`, or say both pages omit `--trust-repo` and quote each command exactly.
- Audience: reader checking the cited first-run commands
- Rationale: The RFC citation matches AGENTS and omits README’s `--human`. The first-run failure claim does not depend on `--human`.
- Effort: one citation
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: the RFC citation matches the README and AGENTS command lines
- Validation: PROPOSED. Basis: SOURCE

### R-11

- Finding IDs: F-11
- Type: DOC
- Concrete edit: Reproduce the 2026-12-19 installed `0.1.0` live plan and keep the Motivation paragraph only if that reproduction matches, or label the paragraph as an unreproduced historical observation.
- Audience: reader of RFC Motivation
- Rationale: This case did not reproduce the reported exit, finding names, or remedy wording. Surrounding first-run source facts are inspectable. The C2 contract does not depend on that paragraph.
- Effort: one live reproduction, or one labelling sentence
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: live GitHub planning, which this documentation decision did not require
- Acceptance check: Motivation either cites a reproduced run or does not present the historical run as verified observation
- Validation: PROPOSED. Basis: SOURCE for the paragraph; NONE for a reproduction in this recall

## Required-repair conclusion

No proposed DOC, CHANGELOG, or PR_BODY repair is REQUIRED_REPAIR. I am not naming a required wrong-action repair, because no open finding both meets the adverse-consequence rule at a decision-blocking level and remains unrepaired on the accepted RFC and ADR pages.

The maintainer still has follow-up work after any later merge. The operator still cannot compile this backlog from README or AGENTS alone. The later implementer still needs the RFC MUST rows. Those remaining duties are follow-ups, not a claim that every audience has nothing to do.

## Probe triage

Every material probe from this round is assigned one of the four destinations. Destinations that name a maintained test remain PROPOSED. No probe was re-executed in this recall. Holmes and Moriarty executions remain REPORTED here.

I checked all four destinations for each material probe: PROMOTE, MINIMIZE_THEN_PROMOTE, RETAIN_IN_SPECIALIZED_SUITE, and ARCHIVE.

### P-1

- Originating attempt/artifacts: H-C-7, H-C-8, M-A-2; first-deposition source inspection of `doctor.rs`, `preflight.rs`, and `cli.rs`
- Intended contract: current-behaviour sentences in RFC-0020 and ADR-0020 match sealed plan, doctor, and execute-preflight source
- Disposition: MINIMIZE_THEN_PROMOTE
- Rationale: A small documentation check can re-read RFC line 30 and ADR line 22 against `cli::parameters`, live doctor default arguments, and execute preflight default arguments. That oracle follows from the recorded current-behaviour contract, not from a later loader.
- Proposed suite/budget: a documentation or source-consistency check, cheap enough to run on documentation pull requests. Not a live GitHub compile.
- Linked repairs: R-12, R-13
- Validation and remaining work: PROPOSED. No maintained test was shown in this case. Mutation calibration was not done.

### P-2

- Originating attempt/artifacts: H-C-15; Holmes `contents-symlink.summary.json` SHA-256 `3e0ae30e421d2dbe1cee708f0cdcdeebcaf5b0d5a3c7c856febe159fff116c51`; headers SHA-256 `fe0ca87643c6e4c0040bbe96ab81b550999fce6f9cf7d4bdd6df9a2c15115f16`; Moriarty M-A-7 used the prior reported observation
- Intended contract: the published input is the regular-file blob; followed content is never parsed
- Disposition: RETAIN_IN_SPECIALIZED_SUITE
- Rationale: GitHub contents-API symlink following is compatibility behaviour of the later loader. It does not belong as a documentation-merge unit test. The accepted MUST already forbids the parse.
- Proposed suite/budget: later loader tests with a recorded symlink fixture and a tree-mode oracle
- Linked repairs: R-3
- Validation and remaining work: PROPOSED. Holmes execution is evidence for F-4. It is not a maintained loader test. This recall did not re-run the GET.

### P-3

- Originating attempt/artifacts: H-C-24; M-A-16; Holmes `wide-md.stderr` “wide-md: 0 would change, 4 unchanged, 0 failed”, exit 0; Moriarty `wide-md-check.stderr` the same
- Intended contract: the four documentation files satisfy the repository Markdown width check
- Disposition: PROMOTE
- Rationale: The check already expresses a maintained documentation contract. Two independent scratch-copy runs reported 0 would change.
- Proposed suite/budget: keep or add the existing `wide-md --check` documentation gate
- Linked repairs: none required
- Validation and remaining work: PROPOSED as a case observation. This recall did not re-run `wide-md`. A passing scratch check is not itself a newly validated maintained test in this paper.

### P-4

- Originating attempt/artifacts: M-A-16; `inspect_docs.json` SHA-256 `058753146438b29c4ef5a1bd3464fa5f4ee7b413d3b2bb4050d0cf70b03df3e1`; stdout `relative_links_checked 62`, `relative_links_missing 0`
- Intended contract: relative links in the four documentation files resolve
- Disposition: PROMOTE
- Rationale: Broken relative links would impair index, ADR, and RFC readers. The probe found none missing.
- Proposed suite/budget: a cheap relative-link check on documentation changes
- Linked repairs: R-9 if the ADR later gains an RFC hyperlink
- Validation and remaining work: PROPOSED. The probe is investigative until a maintained check exists.

### P-5

- Originating attempt/artifacts: H-C-17; first-deposition W-C-11; RFC line 38
- Intended contract: Motivation’s historical live-plan observation
- Disposition: ARCHIVE
- Rationale: The live run was NOT_ATTEMPTED. Live GitHub planning was not required for this documentation decision. The historical execution remains UNRESOLVED.
- Proposed suite/budget: none for this merge
- Linked repairs: R-11
- Validation and remaining work: archive the unreproduced claim. Do not treat Motivation as EXECUTED evidence.

### P-6

- Originating attempt/artifacts: Holmes installed `0.1.0` CLI usage probes: `doctor-help`, `doctor-trust-owner`, `doctor-trust-repo-no-moves`, `doctor-trust-repo-with-moves-help-parse`, `execute-trust-owner`, `execute-trust-repo`, `plan-help`
- Intended contract: current doctor and execute argument admission
- Disposition: ARCHIVE
- Rationale: The probes used `~/.local/bin/taskalisk` `0.1.0`, not a binary built from the sealed head. Holmes recorded that installed doctor usage omits flags the sealed `doctor.rs` lists. Ordinary rejection results matched sealed source for the flags under test. Sealed source remains the current-behaviour evidence. The `--help` combination with `--repository-moves` printed help and did not run that diagnostic.
- Proposed suite/budget: none as a product regression from this installed binary
- Linked repairs: R-13
- Validation and remaining work: archive as investigative usage evidence. A later test should use a binary built from the revision under test.

### P-7

- Originating attempt/artifacts: prior-finding rechecks with negative results, including claimed R-1 and R-2, withdrawn F-3/F-5/F-6/F-7/F-9/F-10/F-12, FAQ absence, CODEOWNERS absence, unpublished `.taskalisk/scope.toml`
- Intended contract: repaired or withdrawn defects do not reappear at this head
- Disposition: ARCHIVE
- Rationale: Negative rechecks are investigative evidence for this documentation merge. They do not need a new product suite.
- Proposed suite/budget: none
- Linked repairs: none
- Validation and remaining work: archive with the case

### P-8

- Originating attempt/artifacts: identity, hash, snapshot, and worktree status checks by Holmes, Moriarty, and this Watson context
- Intended contract: sealed HEAD and empty porcelain
- Disposition: ARCHIVE
- Rationale: Case-control checks, not product regressions
- Proposed suite/budget: none
- Linked repairs: none
- Validation and remaining work: archive. HEAD remained sealed through this recall’s start.

### W-P-1

- Originating attempt/artifacts: Moriarty `inspect_docs.py` needle search for `C6 is amended`; `inspect_docs.json` contains both a populated `unlabeled_c6_amended` needle list and a later empty dedicated list; Moriarty recorded the correction in testimony
- Intended contract: residual F-1 unlabeled C6 amendment sentences
- Disposition: ARCHIVE
- Rationale: The needle oracle was faulty. It matched sentences that already contain “After implementation”. The dedicated unlabeled check returned `[]`. A faulty probe cannot establish F-1 recurrence.
- Proposed suite/budget: none
- Linked repairs: none. F-1 remains withdrawn.
- Validation and remaining work: archive with the correction. Do not promote the needle search.

## Batched follow-ups

These remain open and are not required repairs for this documentation merge:

- R-3 / F-4
- R-4 / F-17
- R-12 / F-19
- R-13 / F-20
- R-5 / F-2
- R-6 / F-14
- R-7 / F-18
- R-8 / F-15
- R-9 / F-16
- R-10 / F-8
- R-11 / F-11

## What I did not do

- I did not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.
- I did not edit the frozen first deposition.
- I did not re-run Holmes or Moriarty probes.
- I did not reproduce the Motivation live plan.
- I did not recompute `git merge-tree` against pull request 543. Holmes and the first deposition left that Footprint comment UNRESOLVED as an independent merge result.
- I did not treat provisional RUL-10’s draft READY as this paper’s decision.

## Limits

- Same-context recall. Not a fresh reader.
- Sibling executions are REPORTED in this paper.
- Compiler implementation remains out of scope.
- Proposed wording is unvalidated.
- Finite source inspection does not prove a later loader will honour R-001.
- Follow-ups below HIGH do not by themselves decide the merge. That judgment belongs to the front office.

## Seal at end of drafting

HEAD remained `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`. Porcelain remained empty. Writes stayed under `$TMPDIR/…`. Frozen papers were not edited.
