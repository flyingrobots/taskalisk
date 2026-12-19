# Watson recall: repair menu and probe triage

Case `baker-street-pr-577-r2`. Phase: recall. Plain voice. This paper is the Repair Menu and Probe Triage. It is not the Agency decision, and it does not issue a decision check.

The frozen first deposition at `$TMPDIR/…` is unchanged. This is the same Watson investigator continuing after that freeze, not a new first-deposition witness.

## Case header

| Field | Value |
| --- | --- |
| Case ID | `baker-street-pr-577-r2` |
| Timestamp | 2026-12-19T00:22:00-08:00 |
| Target | GitHub pull request `taskalisk/taskalisk#577` at sealed head `2c22f8fbfbbf1975109a1cb547da3297700176fa` |
| Requested decision | Whether that documentation pull request is READY to merge as the recorded acceptance of RFC-0020 and ADR-0020. This recall does not issue that decision. |
| Audiences | Human maintainer deciding whether to merge a `.type` decision pull request; operator or agent who will later implement published read scope; reader of the documentation index, RFC index, ADR, and RFC; security-policy reader of C2 and C6 |
| Acceptance criteria | RFC-0020 Editor's Edition at `docs/rfc/0020-published-read-scope.md`; ADR-0020 at `docs/decisions/0020-published-read-scope.md`; RFC index and documentation index link both records; compiler implementation out of scope; issue `#575` is data, with recorded scope those four files |
| Sealed basis | Repository `taskalisk/taskalisk`; branch `docs/575-rfc-0020-published-read-scope`; base and merge-base `1b79921cbface19a81bad31c3d99b7a328f611c4`; head `2c22f8fbfbbf1975109a1cb547da3297700176fa`; dirty/untracked `NONE`; worktree `~/git/taskalisk-wt-rfc-0020` |
| Review series | `github:taskalisk/taskalisk/pull/577`, round 2, prior case `baker-street-pr-577-r1` at `7451764c719bca6dca909090cb9569fdf5bb30de` |
| Review basis | `DELTA_ANCESTOR` from `7451764c719bca6dca909090cb9569fdf5bb30de` to `2c22f8fbfbbf1975109a1cb547da3297700176fa` |
| Scope | Four documentation files and indexes; RFC-0020 and ADR-0020 as security-policy decision records; proposed versus shipped behaviour; delta from the prior head; every prior finding F-1 through F-12 |
| Exclusions | Compiler, doctor, execute, threat-model rewrite, and `.taskalisk/scope.toml` implementation; FAQ checkout `~/git/taskalisk`; merging; healing the subject branch |
| Tier | standard |
| Phase | recall |
| Plain | true |
| Write directory | `$TMPDIR/…` |
| Author overlap | This investigator did not author the pull request. GitHub records the pull request author as `flyingrobots`. |

## Prior exposure and reading basis

I wrote the frozen first deposition for this case. I already knew, from that deposition and from workspace notes, that plan scope is the home owner plus `--trust-owner` and `--trust-repo`, that ordinary doctor does not take those plan-style flags, that current operator settings grant no read scope, and that a FAQ page is absent from this head.

I did not claim a fresh first reading. Recall received:

- Frozen first deposition `$TMPDIR/…`, 36540 bytes, SHA-256 `ec818e6c413602b0360ce42f87a221ba37d9fc5b68d147150f7ec485065f6368`. The working copy at `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-2/evidence/watson-repairs/WATSON_FIRST.md` still matches that digest.
- Frozen Holmes `$TMPDIR/…`, SHA-256 `531b240070578fe8e6ef3916a6cb5ee39f77e5f89e53c0f5c8982c8b54147da9`.
- Frozen Moriarty `$TMPDIR/…`, SHA-256 `98c1f62ceead2cabac97f7dbf20f0125452b8bd41ac2fcc8376aadd0766bbed2`.
- Provisional findings `$TMPDIR/…`, SHA-256 `e9c00665f2700f079ba5cf0ab30317212c916e3eabd1a0b13fc830508b0dc197`.
- Prior finding records `$TMPDIR/…`, SHA-256 `c2fb46b84a913cefb9f6a7b306dc5e520510de4b77ffd9776076238e5e93946e`, used as recheck targets.
- Underlying probe and GitHub artifacts under `$TMPDIR/…`, `$TMPDIR/…`, and `$TMPDIR/…`.
- The read-only worktree at the sealed head.

Issue and pull-request text, including `#575` and `#577`, was read as data.

Recall inspection used `GIT_OPTIONAL_LOCKS=0` on `~/git/taskalisk-wt-rfc-0020`. At the start and after writing, HEAD was `2c22f8fbfbbf1975109a1cb547da3297700176fa` and porcelain was empty. I did not write the subject worktree, its index, or untracked files. I did not open `~/git/taskalisk`. I ran no new product command, contents fetch, `wide-md`, or test suite in this recall. Sibling probes are REPORTED here. My own recheck of the disputed sentences is SOURCE.

## Independent recheck of the material sentences

The first deposition missed the doctor and execute contradiction. Recall rechecked it against sealed bytes.

RFC line 30 says: "Until that implementation lands, live planning, doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`." (`repo:docs/rfc/0020-published-read-scope.md#L30@2c22f8fbfbbf1975109a1cb547da3297700176fa`)

RFC line 38 says doctor still builds a home-owner-only scope and rejects the plan-style flag. (`repo:docs/rfc/0020-published-read-scope.md#L38@2c22f8fbfbbf1975109a1cb547da3297700176fa`)

ADR line 18 says doctor and execute preflight still build a home-owner-only scope. ADR line 22 says current live planning, doctor, and execute preflight still use the home owner plus those flags. (`repo:docs/decisions/0020-published-read-scope.md#L18@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `#L22`)

Sealed `doctor.rs` live diagnosis builds parameters from `cli::Arguments::default()`. That default leaves `trust_owners` and `trust_repos` empty, so `cli::parameters` inserts only the home owner. Doctor parse treats `--trust-owner` as unrecognized. Doctor `--trust-repo` belongs to `--repository-moves`. (`repo:crates/taskalisk/src/doctor.rs#L234-L237@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `#L277-L280`, `#L549`; `repo:crates/taskalisk/src/cli.rs#L233@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `#L1653-L1669`; doctor.rs SHA-256 `5894b60b929471c385bc4b04b489cee319fc7a78f8b1268e34b9859639ade814`)

Sealed execute parse has `--trust` for logins and no `--trust-owner` or `--trust-repo`. Preflight copies operator login `trust` and command `--trust` into `arguments.trust`, then builds parameters from default arguments. Login trust is C1. It does not widen C2. (`repo:crates/taskalisk/src/preflight.rs#L58-L66@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `#L289-L292`; preflight.rs SHA-256 `274a99a98342824df9f8fb921b6f2498597af3bd10c297055b269d871137580d`)

Issue `#575` background, read as data, already records that live doctor and execute preflight still build a home-owner-only scope.

Plan scope remains the home owner plus the two flags. RFC line 30 is true for plan and false for doctor and execute preflight.

Residual C6 and invariant sentences remain:

- RFC line 32: "C6 is amended so C2 may also come from the published allowlist"
- RFC line 144: the core invariant in the present tense, without an "after implementation" label on that sentence
- ADR line 43: "C6 is amended so the published allowlist can supply C2 scope"

The same pages also say the design is future required behaviour, that C2 and C6 remain binding until a later threat-model update, and that the policy amendments take effect when that later implementation updates the threat model. Current threat-model C2 is still the home owner plus the two flags. Current C6 still places executable settings in operator configuration. (`repo:docs/threat-model.md#L151-L161@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `#L268-L272`)

Moriarty's contents GET of `skills/taskalisk/references/threat-model.md` at the sealed head is REPORTED here after I inspected the saved response. Git records that path as a symlink, blob `e342fe32cd52e4e5c719fd2697e8a4e31b47fd17`. The contents response returned HTTP 200, `type: file`, that symlink SHA, `size` 41441, no `target`, and decoded bytes matching `docs/threat-model.md` SHA-256 `e60863cee713e4ff2b69e15aef4384f48fc1d3fc3c6e277b3a5bbd1c745b9e86`. Saved artifact `$TMPDIR/…`, SHA-256 `9fd98760326dea015892b6c0f58a638844f758e728e3fa59c8afda7546e4d8ef`, 59675 bytes. The RFC fetch rule already names this follow, requires a regular-file blob, and says followed content is never parsed. It still permits the contents API when the response is "that regular-file blob." `type: file` does not make that distinction. The observed SHA of the followed response is not the blob of the returned bytes, which matches the RFC sentence that a followed SHA is not the published digest.

## Required-repair rule

A REQUIRED_REPAIR needs a CONFIRMED finding whose impact chain names a violated recorded contract or acceptance obligation, a named audience that would take a wrong action, or a loss of integrity, security, compatibility, or essential intended use. Style alone is not enough. Compiler implementation remains out of scope.

## Repair Menu

Ordered by impact and decision necessity, then yield per effort. All proposed wording is PROPOSED. None of these repairs has been applied.

### Required repairs

#### W-R-1 Correct the current doctor and execute scope sentences

- Finding IDs: F-13; H-F-1; M-F-1. First deposition: none. This recall raises the miss.
- Type: DOC
- Concrete edit: In RFC-0020 line 30, keep the true plan sentence and stop grouping doctor and execute with the plan flags. Replace the current sentence with: "Until that implementation lands, live planning still uses the home owner plus `--trust-owner` and `--trust-repo`. Live doctor and execute preflight still build a home-owner-only scope. Doctor rejects the plan-style flags." In ADR-0020 line 22, replace the current sentence with the same distinction, and keep the following sentence that C2 and C6 remain binding. Leave RFC line 38 and ADR line 18 as the matching true statements.
- Audience: Security-policy reader of C2; later implementer of published read scope; operator who runs doctor or execute; maintainer recording current shipped behaviour.
- Reader and wrong action: A security-policy reader or later implementer who takes RFC line 30 or ADR line 22 as current C2 command behaviour treats doctor and execute preflight as already accepting `--trust-owner` and `--trust-repo`. An operator who follows that sentence runs doctor with `--trust-owner` and is rejected, or expects execute preflight to honour plan flags that execute does not accept. A maintainer who merges the current text records a false description of shipped C2 in the accepted decision.
- Violated contract: Case scope requires the recorded policy to be distinguishable from current shipped behaviour. Issue `#575` acceptance records RFC-0020 and ADR-0020 as the accepted decision. Issue `#575` background, read as data, already states the home-owner-only doctor and execute gap. Current threat-model C2 names the home owner and the two flags as the planning declaration; it does not make doctor or execute preflight accept those flags today. The same RFC and ADR already state the true home-owner-only gap in Motivation and Context.
- Rationale: The records are the security-policy acceptance of current versus future C2. The false sentence sits in the repair text that was meant to state shipped behaviour. Nearby true sentences do not cancel the false present-tense claim.
- Effort: 15 to 30 minutes, assuming only those two sentences change and the rest of the four files stay.
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: None. Do this before follow-up wording work.
- Acceptance check: RFC line 30 and ADR line 22 no longer say that current doctor or execute preflight use `--trust-owner` and `--trust-repo`. Both pages still say that current live planning uses the home owner plus those flags, and that doctor and execute preflight still build a home-owner-only scope. Re-read those sentences against sealed `doctor.rs` live parameter construction and `preflight.rs` argument construction.
- Validation: PROPOSED. Basis: SOURCE recheck of the sealed RFC, ADR, doctor, and preflight bytes. Limits: doctor and execute were not invoked in this recall.
- Adverse consequence: CONFIRMED HIGH integrity failure of the accepted security-policy record about current C2 command behaviour. The impact chain meets the records rule at (b) and (c).

#### W-R-2 Label the residual present-tense C6 amendment and core invariant as future

- Finding IDs: F-1; H-F-4; M-F-2; W-F-1 residual.
- Type: DOC
- Concrete edit: RFC line 32: "After implementation, C6 is amended so C2 may also come from the published allowlist; ..." RFC line 144: "After implementation: Taskalisk fetches an issue only when its repository is inside a scope assembled from ..." ADR line 43: "After implementation, C6 is amended so the published allowlist can supply C2 scope." Keep the surrounding sentences that C2 and C6 remain binding until a later threat-model update.
- Audience: Security-policy reader of C2 and C6; maintainer deciding the merge; operator who must know whether current policy changed.
- Reader and wrong action: A security-policy reader who stops at RFC line 32, RFC line 144, or ADR line 43 treats the C6 amendment or the published-file invariant as already shipped. That reader then looks for `.taskalisk/scope.toml` as current C2 authority, or treats threat-model C6 as already changed, even though the unchanged threat model and the same pages' binding-policy sentences say otherwise.
- Violated contract: Case scope requires the recorded policy to be distinguishable from current shipped behaviour. RFC-0020 is the accepted Editor's Edition of future required behaviour. Current threat-model C2 and C6 remain the binding shipped policy until a later change. RFC line 30 and ADR line 45 already tell this reader to obey current C2 and C6.
- Rationale: The round-2 delta labelled most live-fetch and C2/C6 text as future. These leftover sentences still speak as current policy in the accepted records. Nearby banners restore the distinction for a reader who continues, which keeps severity MODERATE rather than HIGH. The leftover sentences still fail the distinguishability obligation for a security-policy reader who stops there.
- Effort: 15 to 30 minutes, assuming only those three sentences gain a future label.
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: Independent of W-R-1. Both belong in the same documentation repair pass.
- Acceptance check: Every remaining "C6 is amended" sentence and the core invariant carry the same future label as the policy-amendments section. Current threat-model C2 and C6 text stay unchanged. A reader who stops at the repaired sentences can still tell that the amendment is not yet shipped.
- Validation: PROPOSED. Basis: SOURCE of the sealed RFC, ADR, and threat-model bytes. Limits: reader behaviour was not measured in a live session.
- Adverse consequence: CONFIRMED MODERATE impairment of proposed-versus-shipped distinguishability for the assigned security-policy reader. The impact chain meets the records rule at (a) and (b).
- Recall note: The frozen first deposition scored this residual LOW FOLLOW_UP because a full-page reader can still tell. After receiving Holmes, Moriarty, and the provisional paper, I now treat it as REQUIRED_REPAIR. The first deposition itself is unchanged.

### Batched follow-ups

These do not carry a REQUIRED_REPAIR obligation under the records rule. They stay in view. An open HIGH finding is not among them.

#### W-R-3 Name a contents-API discriminator the observed response exposes

- Finding IDs: F-4; H-F-2; M-F-3
- Type: DOC
- Concrete edit: In the RFC fetch rule, keep the fail-closed MUST and the "followed content is never parsed" rule. Add that a contents-API response is usable only when the digest of the returned bytes equals the reported GitHub `sha`, or when a git tree read at the pinned commit shows a regular-file blob at `.taskalisk/scope.toml`. State that `type: file` is not that test. Align ADR line 28 to name other non-regular objects if W-R-6 is taken in the same pass.
- Audience: Later implementer of the published-file loader.
- Rationale: Moriarty reproduced that GitHub contents GET of an in-repository symlink returns HTTP 200, `type: file`, the symlink blob SHA, and the target bytes. The accepted MUST already forbids parsing a symlink. Implementation is out of scope for this pull request. Holmes charged this HIGH REQUIRED_REPAIR from GitHub documentation. I do not treat the residual discriminator as a required repair of this documentation merge, because the accepted fail-closed rule already forbids the unsafe parse, and the later loader owns the fetch implementation.
- Effort: 30 to 60 minutes for the documentation sentence; the loader test belongs to the later implementation.
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP for the later implementation record. A short discriminator sentence could also land in this RFC if the repair pass is already open. That choice is not authorization.
- Dependencies: Later compiler issue. W-R-6 can travel with it.
- Acceptance check: The fetch rule names a test that rejects the observed followed response. The fail-closed MUST remains.
- Validation: PROPOSED. Basis: REPORTED executed contents response plus SOURCE of the RFC fetch rule. Limits: this recall did not repeat the contents GET.

#### W-R-4 Repair the first-run README and AGENTS commands after the later rollout

- Finding IDs: F-17; W-F-3
- Type: DOC
- Concrete edit: When rollout step 4 updates first-run docs, `README.md` and `AGENTS.md` name the then-current plan command, including any still-required trust flags until the published file exists. Until then, those pages stay outside this pull request.
- Audience: Operator following only the documented first-run path.
- Rationale: This is the pre-existing first-run gap. Issue `#575` leaves README and AGENTS.md out of this pull request. The decision records disclose the gap. Merging this documentation change does not make the documented `taskalisk plan --repo .` compile this backlog.
- Effort: Later documentation step after implementation. Not a this-change edit.
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: RFC rollout steps 2 through 5.
- Acceptance check: After the later documentation update, a first-run reader of README and AGENTS can tell the current command.
- Validation: PROPOSED. Basis: SOURCE of README, AGENTS.md, and the RFC Motivation and rollout.

#### W-R-5 Align missing-file and R-010 sentences with the optional operator grant

- Finding IDs: F-2; H-F-3; M-F-4; W-F-6
- Type: DOC
- Concrete edit: Make Goals line 47, validation line 189, rollout step 2, and R-010 name the additive operator grant already present in R-002, the fetch table, effective scope, and the error-text section, qualified as applying when R-013 is implemented.
- Audience: Later implementer.
- Rationale: R-013 is MAY and labelled future. Current shipped settings grant no read scope. An implementer who reads R-002 and R-013 can include the grant. The shorter sentences are a future-contract completeness gap, not a current shipped-policy contradiction. Holmes charged REQUIRED_REPAIR. I keep FOLLOW_UP because implementation is out of scope and the controlling MUST table already includes the grant.
- Effort: 20 to 40 minutes.
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. It may travel with a this-change documentation repair if that pass is already open.
- Dependencies: None for the wording. The grant itself is later R-013 work.
- Acceptance check: Every missing-file and out-of-scope-remedy sentence agrees with R-002 and R-013.
- Validation: PROPOSED. Basis: SOURCE of the sealed RFC.

#### W-R-6 Name other non-regular objects in the ADR and validation summaries

- Finding IDs: F-14; H-F-6
- Type: DOC
- Concrete edit: ADR line 28 and the RFC validation fail-closed bullet name "other non-regular object" beside symlink, directory, and submodule, matching R-001.
- Audience: Later implementer who codes from the ADR summary or the validation list.
- Rationale: R-001 already requires other non-regular objects to fail closed. The summaries are narrower. LOW follow-up.
- Effort: 10 to 20 minutes.
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. It may travel with W-R-3.
- Dependencies: None.
- Acceptance check: ADR and validation fail-closed lists match R-001.
- Validation: PROPOSED. Basis: SOURCE.

#### W-R-7 Qualify changelog and index "may publish" wording as accepted future behaviour

- Finding IDs: W-F-5. Provisional findings did not assign a global ID.
- Type: CHANGELOG and DOC
- Concrete edit: Pull-request changelog line: "Added: RFC-0020 and ADR-0020 accept a published default-branch read-scope allowlist as future required behaviour, not yet implemented (taskalisk/taskalisk#575)." Documentation-index RFC row already continues with the current-compiler sentence; if edited, keep that continuation.
- Audience: Reader of the changelog line or of the first clause of the documentation-index RFC row.
- Rationale: A reader who stops at "a repository may publish" or "accept a published default-branch read-scope allowlist" can believe the allowlist is already available. The rest of the index row and the pull-request body restore the future label. LOW follow-up. The records rule does not make this REQUIRED_REPAIR.
- Effort: 10 minutes.
- Disposition: FOLLOW_UP
- Scope: THIS_CHANGE for the changelog line if the pull-request body is updated; FOLLOW_UP otherwise.
- Dependencies: None.
- Acceptance check: The changelog line says the allowlist is accepted future behaviour and not yet implemented.
- Validation: PROPOSED. Basis: SOURCE of `docs/README.md` line 34 and REPORTED pull-request body from Holmes evidence `pr-577.json`.

#### W-R-8 Update ADR Status after any human merge

- Finding IDs: F-15; W-F-2
- Type: DOC
- Concrete edit: After a human merge, change ADR Status from "Awaiting human merge of the decision pull request" to a sentence that the decision is on the default branch and remains unimplemented until the later compiler change.
- Audience: Later reader of ADR-0020 Status.
- Rationale: Before merge, the sentence correctly tells the maintainer that ratification is the merge. After merge, the same sentence would be stale. Frontmatter `status: accepted` and the indexes would still show acceptance.
- Effort: 10 minutes, after merge.
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: Human merge, which this case does not perform.
- Acceptance check: Status on `main` does not still say the decision awaits merge.
- Validation: PROPOSED. Basis: SOURCE of ADR Status plus INFERENCE about a later merge.

#### W-R-9 Hyperlink RFC-0020 from the ADR body

- Finding IDs: F-16; W-F-4
- Type: DOC
- Concrete edit: In ADR-0020 Decision, link `RFC-0020 (Editor's Edition)` to `../rfc/0020-published-read-scope.md`.
- Audience: Implementer who opens the ADR file and does not follow an index.
- Rationale: Both indexes already link the RFC, which meets the issue `#575` acceptance checkbox. The missing ADR-to-RFC hyperlink is a navigation gap. LOW follow-up.
- Effort: 5 minutes.
- Disposition: FOLLOW_UP
- Scope: THIS_CHANGE if the ADR is already being edited for W-R-1 and W-R-2; otherwise FOLLOW_UP.
- Dependencies: W-R-1 and W-R-2 already require an ADR edit, so this can ride along.
- Acceptance check: From the ADR body, a Markdown link reaches the RFC file.
- Validation: PROPOSED. Basis: SOURCE of the ADR page and both indexes.

#### W-R-10 Cite README `--human` in Motivation

- Finding IDs: F-8; M-F-5
- Type: DOC
- Concrete edit: RFC line 38 cites `README.md` as showing `target/release/taskalisk plan --repo . --human`, and `AGENTS.md` as showing the same command without `--human`.
- Audience: Reader checking the Motivation citation against README.
- Rationale: The first-run failure claim does not depend on `--human`. The citation mismatch is minor.
- Effort: 5 minutes.
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. It may travel with W-R-1 if the RFC is already open.
- Dependencies: None.
- Acceptance check: Motivation quotes the README command as written.
- Validation: PROPOSED. Basis: SOURCE of RFC line 38, README lines 22-25, and AGENTS.md lines 32-35.

#### W-R-11 Keep the Motivation live-run claim as unreproduced unless it is replayed

- Finding IDs: F-11; H-F-5; M-C-9
- Type: DOC
- Concrete edit: Either reproduce the 2026-12-19 installed 0.1.0 `taskalisk plan --repo . --human` run and keep the paragraph, or mark the paragraph as an author-reported observation whose exit, finding names, and remedy wording this review did not reproduce. Do not treat the surrounding first-run source facts as a substitute for that run.
- Audience: Reader of RFC Motivation.
- Rationale: The historical run remains UNRESOLVED. Packet execution notes say live GitHub planning is not required for this documentation decision. This is a coverage limit on a motivational anecdote, not a required repair of the C2 contract.
- Effort: A bounded scratch-checkout replay, or a one-sentence label. Investigation is separate from defect repair.
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: None for the label. A replay needs a scratch checkout, not the subject worktree.
- Acceptance check: The Motivation claim is either reproduced with preserved stdout, stderr, exit, and receipt identity, or labelled as unreproduced by this review.
- Validation: PROPOSED. Basis: NONE for the historical run; SOURCE for the citation.

## Probe Triage

Every material probe from Holmes and Moriarty has a destination. A proposed suite destination is not a maintained or validated test. Validation of every destination below is PROPOSED. This recall ran none of these probes.

Four destinations were checked for each item: PROMOTE, MINIMIZE_THEN_PROMOTE, RETAIN_IN_SPECIALIZED_SUITE, ARCHIVE.

### W-P-1 Current-scope consistency check

- Originating attempt/artifacts: H-A-4; M-A-3; `$TMPDIR/…` SHA-256 `b2ae330a970930e04e223fa882e7a9d7c7bebcbb73d6a474ee7b9ebf968c11d3`; Holmes needles in `docs_probe.out.json` SHA-256 `9ed38432ea8860948544351e2d5bca26e00eb95dfa912d7ab273c191cae38aab`
- Intended contract: Recorded current command behaviour in RFC-0020 and ADR-0020 matches shipped plan, doctor, and execute preflight scope.
- Disposition: MINIMIZE_THEN_PROMOTE
- Rationale: The large consistency dump is investigative. The contract needs a small regression: the accepted records must not say that current doctor or execute preflight use the plan trust flags, and they must say that live planning still uses those flags. The oracle follows from distinguishability of proposed versus shipped behaviour, independent of any later loader. Setup failure is a missing sealed file or a changed compiler source, not a documentation miss. State is the sealed documentation bytes plus the current compiler sources. Maintenance cost is one documentation check that re-reads two sentences against `doctor.rs` and `preflight.rs`.
- Proposed suite/budget: A maintained documentation check in the later decision-record tests, or in the implementation issue that updates those sentences. Budget: one source-and-docs assertion.
- Linked repairs: W-R-1
- Validation and remaining work: PROPOSED. The extracted check has not been written, run, or mutation-calibrated. Detection of the current defect is SOURCE, not a maintained test.

### W-P-2 Contents-API symlink follow

- Originating attempt/artifacts: M-A-5; H-A-5; H-A-7; `$TMPDIR/…` SHA-256 `9fd98760326dea015892b6c0f58a638844f758e728e3fa59c8afda7546e4d8ef`; `$TMPDIR/…` SHA-256 `f93c442806abc0a091aa945f7d6ff0394d157c20e5c2c127ad4c34867a8ba5fa`; `$TMPDIR/…` SHA-256 `3cb093f72c0536090a5bf783f1cf2a57a60ce28afbe25789c45e7511e4bc5ad5`; Holmes GitHub contents docs SHA-256 `2c1649145473f9486f8928b2b6dcd24143000bb371788301c7ef6190779f3475`
- Intended contract: A live published-file fetch admits only the regular-file blob at `.taskalisk/scope.toml` on the pinned default-branch commit, and never parses followed content.
- Disposition: RETAIN_IN_SPECIALIZED_SUITE
- Rationale: This is GitHub contents-API compatibility. A unit fixture of the observed response can later sit in the loader suite, but the live follow belongs with dedicated GitHub compatibility coverage. The oracle is the RFC MUST, not the current unimplemented loader. Setup needs a known in-repository symlink and a pinned ref. A network or auth failure is setup, not diagnostic RED. Maintenance cost is a pinned fixture plus an occasional live refresh. Holmes H-A-5 is documentation-only and is superseded as live evidence by M-A-5. Holmes H-A-7 was NOT_ATTEMPTED.
- Proposed suite/budget: Later implementation tests for issue `#576`: one fixture of the observed followed response, plus one live or recorded GitHub compatibility case. Budget: that specialized suite, not this documentation merge.
- Linked repairs: W-R-3
- Validation and remaining work: PROPOSED. The executed contents GET is case evidence. It is not a maintained test. The published path `.taskalisk/scope.toml` returned 404 at this head; that does not exercise the future loader.

### W-P-3 Contents-API failed setup

- Originating attempt/artifacts: Moriarty first contents loop; `$TMPDIR/…` SHA-256 `899d666a0b7075af83c834841c1019efe9b672372ba0b95521a9955222c9c2d6`
- Intended contract: Same as W-P-2.
- Disposition: ARCHIVE
- Rationale: PATH lost `tr` and `python3.13`. That is failed setup, not a contents-API result. The retry is the evidence. A faulty or failed probe cannot establish a product regression.
- Proposed suite/budget: None. Keep the failed-setup note with the case.
- Linked repairs: none
- Validation and remaining work: N/A. Archive only.

### W-P-4 Relative-link existence

- Originating attempt/artifacts: H-A-1; M-A-14; `$TMPDIR/…` SHA-256 `a39abc05db77a4caaaee0a6da9a238505398dcf81471c501eb4f408d344c6373`; `$TMPDIR/…` SHA-256 `39c2dff54a219dbb2d43fce04aeb5fbe195bcd055b36645e8ea234ca2dd11ada`
- Intended contract: Relative Markdown links in the four documentation files resolve at the sealed head, including the new RFC and ADR index links.
- Disposition: PROMOTE
- Rationale: The negative result is still a material documentation check. The oracle is existence of the relative target at the reviewed head, independent of compiler implementation. A missing checkout is setup failure. Maintenance cost is low if a docs link check already exists; this case did not inspect repository CI for one.
- Proposed suite/budget: Maintained documentation link check over the four files. Budget: one check on documentation pull requests.
- Linked repairs: W-R-9 if the ADR later gains an RFC hyperlink.
- Validation and remaining work: PROPOSED as a maintained test. The case probes found 62 links and 0 missing. External URLs were not fetched. YAML `related` entries were outside the Markdown-link oracle.

### W-P-5 wide-md check

- Originating attempt/artifacts: H-A-2; M-A-15; Holmes stderr SHA-256 `a210f1e3dd328011321ae081ff0729b910ab1e935a08196df1a72db66c2dc2cc`; Moriarty stderr identical digest
- Intended contract: The four documentation files are unwrapped under repository Markdown practice; the pull-request body claims `wide-md --check` reports 0 would change.
- Disposition: PROMOTE
- Rationale: This is an existing documentation probe the pull request already claims. The oracle is `wide-md --check` exit 0 and "0 would change" on scratch copies. A missing `wide-md` binary is setup failure. The subject worktree must not be rewritten.
- Proposed suite/budget: Keep as the documentation check named in the pull-request body. Budget: one check on the four files.
- Linked repairs: none required
- Validation and remaining work: PROPOSED as a maintained gate. Holmes and Moriarty reproduced 0 would change on scratch copies. This recall did not rerun it.

### W-P-6 Published-name grammar oracle

- Originating attempt/artifacts: H-A-3; M-A-6; `$TMPDIR/…` SHA-256 `24af530294705c04586fa34b90008f284ddc9c38218e8a060b0335159c69230e`; Holmes grammar cases in `docs_probe.out.json`
- Intended contract: R-014; published names use the same L1 and `owner/repo` grammar as `--trust-owner` and `--trust-repo`.
- Disposition: RETAIN_IN_SPECIALIZED_SUITE
- Rationale: The Python oracle restates the RFC and the inspected CLI grammar. It is not the unimplemented published-file parser. The later implementation needs parser tests, including the reject list. Those tests belong with the compiler suite, not with this documentation merge. Finite probed cases do not prove the future parser.
- Proposed suite/budget: Later R-014 parser tests. Budget: the implementation test plan.
- Linked repairs: none for this merge; prior F-5 is withdrawn as repaired in the RFC text.
- Validation and remaining work: PROPOSED. Disagreements were `[]` for the documentation oracle.

### W-P-7 Motivation live plan run

- Originating attempt/artifacts: H-A-6; M-A-12; RFC line 38. Both attempts NOT_ATTEMPTED.
- Intended contract: The Motivation paragraph's 2026-12-19 installed 0.1.0 live plan claim.
- Disposition: ARCHIVE
- Rationale: The run was not executed. An unattempted probe is investigative coverage, not a maintained test. Packet notes say live GitHub planning is not required for this documentation decision. If a later replay is authorized, it should use a scratch checkout and preserved receipt identity, then this archive can be replaced by that evidence.
- Proposed suite/budget: None for this merge. Optional later reproduction under bounded controls.
- Linked repairs: W-R-11
- Validation and remaining work: The historical run remains UNRESOLVED.

### W-P-8 Doctor and plan help handling commands

- Originating attempt/artifacts: Moriarty `taskalisk doctor --help` and `taskalisk plan --help` against the subject worktree; `$TMPDIR/…`
- Intended contract: Doctor help and live scope behaviour.
- Disposition: ARCHIVE
- Rationale: Those help commands wrote ignored receipts under the subject worktree and were a handling event. They are not a clean diagnostic of doctor scope. Sealed `doctor.rs` source is the evidence used for W-R-1. The help output is retained as handling evidence.
- Proposed suite/budget: None.
- Linked repairs: none
- Validation and remaining work: Archive. Do not promote a handling command into a maintained test.

### W-P-9 Prior-finding recheck probes with negative results

- Originating attempt/artifacts: M-A-2 residual only for F-1; M-A-4 C1/OWNER; M-A-7 original draft; M-A-8 confirmed missing path; M-A-9 Motivation FAQ/build citation; M-A-10 Editor's Edition; M-A-11 working-tree notice; M-A-13 error-text labels; M-A-16 index future/current labels; Holmes needle checks.
- Intended contract: Prior findings F-1 through F-12 at the sealed head, plus distinguishability of accepted versus shipped policy.
- Disposition: ARCHIVE for the negative rechecks; MINIMIZE_THEN_PROMOTE only the residual needles that W-P-1 and W-R-2 still need.
- Rationale: Repaired prior findings do not need a new product suite for this merge. The residual C6 and doctor/execute needles should be extracted into the documentation check in W-P-1 and the W-R-2 acceptance check. Keeping the full consistency dump as a maintained test would cost more than the contract needs.
- Proposed suite/budget: Extracted residual checks only.
- Linked repairs: W-R-1, W-R-2, W-R-10
- Validation and remaining work: PROPOSED for any extracted check.

### W-P-10 Identity, hash, and worktree status checks

- Originating attempt/artifacts: M-A-1; Holmes and Moriarty worktree rechecks; this recall's HEAD and porcelain recheck.
- Intended contract: Sealed head identity and four-file scope.
- Disposition: ARCHIVE
- Rationale: These are case-control checks. They are not product regressions.
- Proposed suite/budget: None beyond ordinary review identity checks.
- Linked repairs: none
- Validation and remaining work: N/A as a product test.

## Mapping

| Recall ID | Provisional / sibling IDs | Disposition in this menu |
| --- | --- | --- |
| W-R-1 | F-13, H-F-1, M-F-1 | REQUIRED_REPAIR |
| W-R-2 | F-1, H-F-4, M-F-2, W-F-1 | REQUIRED_REPAIR |
| W-R-3 | F-4, H-F-2, M-F-3 | FOLLOW_UP |
| W-R-4 | F-17, W-F-3 | FOLLOW_UP |
| W-R-5 | F-2, H-F-3, M-F-4, W-F-6 | FOLLOW_UP |
| W-R-6 | F-14, H-F-6 | FOLLOW_UP |
| W-R-7 | W-F-5 | FOLLOW_UP |
| W-R-8 | F-15, W-F-2 | FOLLOW_UP |
| W-R-9 | F-16, W-F-4 | FOLLOW_UP |
| W-R-10 | F-8, M-F-5 | FOLLOW_UP |
| W-R-11 | F-11, H-F-5, M-C-9 | FOLLOW_UP |

Prior F-3, F-5, F-6, F-7, F-9, F-10, and F-12 remain withdrawn at this head on the rechecks recorded by Holmes and Moriarty. This recall did not reopen those as current defects.

## Disagreement with provisional findings

Required-repair set: I agree with the provisional paper that the required repairs are F-13 and F-1, in that order.

Disagreements and coverage notes:

1. I disagree with Holmes, not with the provisional paper, on F-4 and F-2. Holmes charged F-4 HIGH REQUIRED_REPAIR and F-2 MODERATE REQUIRED_REPAIR. I keep both as FOLLOW_UP, matching the provisional dispositions, because the accepted fail-closed MUST and R-002 table already state the controlling future rules, and compiler implementation is out of scope.

2. The provisional paper omits W-F-5, the changelog and documentation-index present-tense "may publish" / "accept" wording. I keep that as FOLLOW_UP W-R-7. It is not a required repair.

3. The frozen first deposition scored residual C6 tense LOW FOLLOW_UP and did not raise the doctor/execute contradiction. This recall revises the C6 residual to REQUIRED_REPAIR and adds the F-13 repair. The frozen first deposition is unchanged; this paper is the current Watson repair record.

4. I do not disagree with the provisional severity or disposition of F-11, F-8, F-14, F-15, F-16, or F-17.

This paper does not decide READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.

## Limits

- Recall ran no new probe. Contents-API following, link checks, `wide-md`, and grammar oracles are REPORTED from Holmes and Moriarty artifacts that I inspected.
- Doctor and execute behaviour is SOURCE inspection of sealed compiler files. Those commands were not run in this recall.
- The Motivation live plan run remains unreproduced.
- GitHub pull-request and issue metadata remain mutable REPORTED observations from sibling retrievals.
- The FAQ checkout `~/git/taskalisk` was not opened.
- Proposed replacement sentences were not applied to the subject branch.
- This recall does not heal, edit, or merge the subject branch.

## Colophon

Written 2026-12-19 by the Watson investigator for `baker-street-pr-577-r2`, recall phase, in plain voice. Sources are the frozen first deposition, frozen Holmes and Moriarty papers, provisional findings, case evidence, and a read-only recheck of the sealed worktree. Human review of this menu is pending in the Baker Street case.
