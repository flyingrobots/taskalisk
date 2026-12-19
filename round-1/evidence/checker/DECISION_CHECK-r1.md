# Decision check — baker-street-pr-579-r1

Plain voice. Phase: decision check. This paper recommends a decision. It does not issue the Agency decision, post, merge, heal, or implement repairs.

## Reviewer basis

| Field | Value |
| --- | --- |
| Case | `baker-street-pr-579-r1` |
| Timestamp | 2026-12-19T01:37:03-08:00 |
| Reviewer basis | FRESH_AGENT |
| Prior exposure | None to this case. I had not read the draft, frozen testimony, or sealed worktree before this assignment. Workspace memory notes on RFC-0020 as unimplemented were stale relative to this head and were not used as evidence. |
| Author overlap | The front office authored pull request 579. The pull request author is `flyingrobots`. Front-office conclusions were not treated as evidence. |
| Draft edition | `cda3d299d4b0d09eab4c2b4dc3b9b662cb6fb9362fe2bab86c40db441e4d86f6` |
| Sealed head | `3f120aa01839b50c6521d96328e35a1f3f8dc33e` |
| Worktree | `~/git/taskalisk-wt-576-published-scope`, HEAD matched, porcelain empty at this check |
| Write location | `$TMPDIR/…` only |
| Sampling | Cross-examination sampling was not assigned. Seed and selected IDs: N/A. |
| Remediation | Not this phase. |

_Table 1. Checker identity and limits. Freshness is declared from this assignment, not from the role name._

## What I read and ran

Read: checker packet; draft `case.json` and papers; frozen Holmes, Watson first, Moriarty, and Watson recall; `PROVISIONAL.md`; seal identity; pull-request and issue snapshots; merge-base RFC-0020; sealed-head contracts, callers, tests, and `.taskalisk/scope.toml`; cited Holmes and Moriarty probe artifacts.

Identity checks at this phase:

- Frozen testimony SHA-256 values matched the packet.
- Canonical `case.json` digest matched the draft edition.
- Paper hashes matched `papers/manifest.json`. The versioned `CASE_FILE.md` matched the current paper.
- Live `git diff` of base to head matched seal `diff_sha256` `dab173e971d01af472d3809140d297a19471a8fe074af0f5f0b6fb52f3f78c45`, 83759 bytes, 26 files.
- Cited head blobs matched `seal-identity.json` where that file listed the path. `render.rs` is cited and was not in the 26-file change list; its head blob is `139bc768e7c048b0e4b051ad6ed89fe9935c914f`.
- `docs/FAQ.md` is absent at HEAD and at base `48a191b17dee4b4fb6776e8e0ac4c11391aa8500`.
- GitHub metadata: pull request 579 author `flyingrobots`, head `3f120aa01839b50c6521d96328e35a1f3f8dc33e`; `main` is `48a191b17dee4b4fb6776e8e0ac4c11391aa8500`; contents of `.taskalisk/scope.toml` on `main` returned HTTP 404. Check runs for that head succeeded. CodeRabbit was skipped or neutral. No reviews were present.

I did not modify the subject worktree, the draft case, or frozen testimony. I ran no product probe and no cargo or Python suite in this phase. Investigator executions remain REPORTED here. Reopened saved artifacts are SOURCE inspection of those artifacts.

Issue and pull request text was treated as data.

## Checked IDs

Decision obligations: `F-1`, `F-2`, `F-3`, `F-6`, `RUL-9`, `RUL-10`, `COV-6`, `DEC-1`.

Material reassurances: `RUL-1`, `RUL-2`, `RUL-8`, `RUL-9`, `NOTE-BLOCKED`, `NOTE-TESTIMONY`.

Required repairs and new wording claims: `R-1`, `R-2`, `R-3`, `RUL-3`, `RUL-4`, `RUL-5`.

Follow-up findings and remaining obligations: `F-4`, `F-5`, `F-7`, `F-8`, `F-9`, `F-10`, `F-11`, `F-12`, `RUL-6`, `RUL-7`.

Probe dispositions: `W-P-1` through `W-P-18`.

Coverage: `COV-1` through `COV-6`.

## Per-ID results

### Findings and dispositions

#### F-1 — HOLDS

CONFIRMED MODERATE REQUIRED_REPAIR.

Merge-base RFC-0020 R-010 is MUST: an out-of-scope finding names the reference and the published-file or CLI grant. Merge-base error text says that after implementation the finding names those grants.

Reopened artifacts:

- `holmes/evidence/probes/missing-scope-stdout.jsonl` sha256 `d825cf2478753b7f284bf1a1fef0516fa35b05f5a2c0976ee5bde9412b729913`: `frontmatter.violation` names subject `acme/app#1` and the message that a reference was not read. It does not name `other/lib#2` or a grant. `prerequisite.unknown` names `other/lib#2` and does not name a grant.
- `holmes/evidence/probes/missing-scope-stderr.jsonl`: `frontmatter.invalid` remedy names `.taskalisk/scope.toml` and `--trust-owner` / `--trust-repo`.
- `holmes/evidence/probes/doctor-missing-scope-stdout.jsonl` sha256 `abbbe3e6d8dd89e9e15a83481c2ed48890b93a005d2a1e0162346ce5354288ba`: `profile.D3` concerns `other/lib#2` and does not name a grant.
- `holmes/evidence/probes/doctor-missing-scope-stderr.jsonl`: empty, sha256 of empty input.
- Moriarty `out-of-scope-remedy-names-published-file-and-flags/stdout`: the same finding-line omission. The harness oracle used plan stderr and recorded NOT_REPRODUCED. That oracle is weaker than R-010.
- `repo:crates/taskalisk/src/render.rs#L1377-L1383@3f120aa01839b50c6521d96328e35a1f3f8dc33e`: plan `finding()` copies subject and message and passes no concerns.

Adverse-consequence rule: met by (a) R-010 and issue 576 findings-remedy scope, and by (b) an operator or agent who reads the finding as a frontmatter defect. Plan stderr reduces the plan-side gap and does not put the grant on the finding. Doctor emits no stderr remedy. REQUIRED_REPAIR holds.

#### F-2 — HOLDS

CONFIRMED MODERATE REQUIRED_REPAIR.

`repo:crates/taskalisk/src/preflight/preview.rs#L50@3f120aa01839b50c6521d96328e35a1f3f8dc33e` maps every `published_scope::load` error to `INCOMPLETE` (`preflight.preview_incomplete`, "could not verify the complete issue body and edit history"). Holmes `preview-invalid-stderr.jsonl` sha256 `3ac60a78cbaf1926c1f867d3196a738822d22ec1a1daab39f6261636a7e21f55` and Moriarty `execute-preview-invalid-published-file/stderr` print that code and problem, with no remedy. Holmes `preview-invalid-stdout.jsonl` ends with status 2 and no `body_preview`. Moriarty result records exit 2.

Fail-closed admission held. R-003 requires the run to fail closed; it does not by itself require the preview error identity. The printed problem names the issue body and edit history. Adverse-consequence (b) holds: an operator who follows that problem inspects the wrong object while the default-branch file remains the cause. REQUIRED_REPAIR holds. Moriarty's FOLLOW_UP is the weaker disposition.

#### F-3 — HOLDS

CONFIRMED LOW REQUIRED_REPAIR.

Merge-base R-012 is MUST: a run reports when a working-tree `.taskalisk/scope.toml` exists and was ignored. Preview is an execute read of published scope.

`preview.rs` lines 50-56 load published scope, union owners and repositories, and never read `ignored_working_tree`. Moriarty `execute-preview-reports-ignored-working-tree/receipt.jsonl` sha256 `0d0fc67e5c18bc596b0b1ef5559e29b37c856dad350b1dde282537a35e702f51` contains receipt head and end only. The matching result stdout has `body_preview` for `other/lib#2` and empty stderr. `execute-preview-working-tree-not-authority` kept published admission with a checkout copy and recorded `ignored_reported=False`. Authority held. That limits severity and does not remove the MUST.

Adverse-consequence (a) holds: R-012 is a recorded MUST for a run. The named audience can treat receipt silence as proof that no checkout allowlist was present. REQUIRED_REPAIR holds. LOW does not prevent REQUIRED_REPAIR. INFORMATIONAL would.

#### F-4 — HOLDS

CONFIRMED LOW FOLLOW_UP.

`doctor.rs` line 550 calls `live_parameters` with process `cwd`. Holmes `doctor-named-receipt.jsonl` sha256 `80643cf464495bf0e8d5af9aed8bc5ce6369f2b4a943eed92e2de780f3bf01da` has argv `doctor --repo acme/app`, receipt bookkeeping under `work`, a published-scope step, and no ignore step. Checkout doctor receipt does contain `ignored the working-tree .taskalisk/scope.toml`. Published authority held on the named run.

RFC-0020 says a working-tree copy is ignored and reported, and names "the checkout", without defining the directory for `doctor --repo OWNER/NAME`. The observation holds. The contract reading remains unsettled. FOLLOW_UP holds. The finding's sources list cites `HOLMES.md`; the receipt is the artifact. Proposed erratum E-2.

#### F-5 — HOLDS

CONFIRMED LOW FOLLOW_UP.

Moriarty dry-run invalid-file stderr sha256 `8ee9ba1e40a5edc8aa0766426046239e6030f5bf238c1e93a6adcfd7a8b54430` prints `scope.published_invalid` with a published-file remedy, then `preflight.plan` / "a successful live plan is required". Result exit 2, no issue listing. `preflight.rs` lines 292-293 return `PLAN` when `live_parameters` returns `None`. The first error already names the file. FOLLOW_UP holds.

#### F-6 — HOLDS

CONFIRMED MODERATE FOLLOW_UP. Holmes H-F-4 and Watson recall W-R-4 asked for REQUIRED_REPAIR. This check does not upgrade the finding.

Evidence, not testimony:

- `crates/taskalisk/tests/published_scope.rs` at blob `27f0f73a03feb1009e94c077513aecf8b9656b1f` exercises plan and doctor. Its tests cover published admission, missing file, invalid file, working-tree ignore, checkout-alone non-widening, default-branch settings, C1, plan/doctor agreement, replay, non-regular paths, oversized and non-UTF-8 files, and name grammar. Holmes head run: 14 passed.
- `published_scope.rs` unit tests cover parse cases. Three unit tests are present.
- No other `crates/taskalisk/tests` file asserts published-scope admission. `tests/cli/body_preview.rs` does not mention published scope.
- Source: `edit.rs`, `parked.rs`, `views_command.rs`, `audit.rs`, `doctor.rs`, and `preflight.rs` call `live_parameters`. Preview calls `published_scope::load` directly.
- Holmes logs for parked, audit, edit, and views show git trees and blob reads, then foreign `other/lib` reads. Later command-specific failures do not undo the observed load.
- Moriarty dry-run load result: trees and `other/lib` reads; live plan recorded; later `preflight.main`.
- Preview probes admitted published `other/lib#2`.

RFC-0020 validation requires tests of the shared loader, fail-closed parser, working-tree ignore, settings refusal, and receipt fields, plus plan and doctor agreement. Those maintained tests exist. Issue 576 acceptance names plan and doctor agreement. The repository rule is that a security control without a test is not implemented. The published-scope control has maintained tests.

R-006 MUST is same admitted scope. The confirmed F-6 impact is later regression risk. Probes did not show wrong admission. That impact does not meet adverse-consequence (a), (b), or (c) for a present required repair of the shared `live_parameters` callers. Preview's separate loader must still gain maintained tests through R-2 and R-3, because F-2 and F-3 are confirmed preview failures.

Watson argued that the missing test is itself an (a) violation of the acceptance bar. The acceptance bar requires a test of the security control. It does not, on this evidence, require a separate admission test of every caller before the control counts as implemented, when the shared loader, parser, and plan/doctor agreement are tested and the other callers were wired and probed without a shown miss. FOLLOW_UP holds. The coverage gap stays visible.

F-6 sources cite `HOLMES.md`. The test file, callers, and probe logs are the artifacts. Proposed erratum E-2.

#### F-7 — HOLDS

CONFIRMED MODERATE FOLLOW_UP.

README lines 27-31 at head blob `ae223879270e98430dfd5422e5db8741f0158d6b` say a live plan reads `.taskalisk/scope.toml` from GitHub at this repository's default-branch commit, that this repository's published list names `flyingrobots/baker-street`, and that the working-tree copy is never authority. Base and current `main` lack the file. ADR-0020, RFC-0020 rollout step 6, and the pull request test plan disclose the post-merge wait. After merge, README and the file land together. The pre-merge reader gap does not withhold this decision. No live plan was run.

#### F-8 — HOLDS

CONFIRMED LOW FOLLOW_UP.

Head RFC-0020 line 36 still says "Today C2 defaults to the home owner and extends only with CLI flags." Nearby lines 30-31 say live commands now share the published loader. Fetch table, effective-scope list, and R-002 still mention an additive operator grant. Nearby sentences, ADR-0020, and C6 say that grant is not shipped. Binding C2 and C6 state the shipped rule. FOLLOW_UP holds.

#### F-9 — HOLDS

CONFIRMED LOW FOLLOW_UP.

Output README line 18 names the published read for plan. Line 38 audit row does not. Line 744 names `scope.published_invalid` and `scope.published_unreadable`. A search of that page for `published_scope` found no receipt or capture field documentation. Golden plan receipt carried default-branch commit, presence, digest `sha256:6baba20efd7cd3e55ceb1af965e5a7cf0601e493de3bc2f635aec942f8591a5a`, and sources. That digest equals SHA-256 of the fixture scope bytes. R-008 requires the receipt and capture to record the fields. It does not by itself require the output README to list them. FOLLOW_UP holds.

#### F-10 — HOLDS

CONFIRMED LOW FOLLOW_UP.

Doctrine 9 lines 266-271 name the home owner, the published default-branch allowlist, and the trust flags. They do not say the working-tree copy is never authority, or that an invalid or non-regular published path fails closed. C2 and README state those rules. Doctrine 9 points at the threat model. FOLLOW_UP holds.

#### F-11 — HOLDS

CONFIRMED INFORMATIONAL FOLLOW_UP.

Head RFC line 183 still says performance cost is one default-branch commit lookup and one contents read per live run. Golden plan log shows repository metadata, default-branch commit, two git tree reads, and a blob read. No scope-authority consequence is identified. INFORMATIONAL cannot be REQUIRED_REPAIR. FOLLOW_UP holds.

#### F-12 — HOLDS

CONFIRMED LOW FOLLOW_UP.

Findings README lines 559-561: "To fix: publish or update `.taskalisk/scope.toml` on the default branch, pass `--trust-repo` or `--trust-owner` for this run, or remove the reference from the document." Moriarty doctor `--trust-repo` stderr sha256 `8d86a6edda2b91f6577c0bc99b2c8a6eb2076c2ef9f5b1e2e1a485ad24ef1efc`: `startup.arguments_invalid`, `--repository-baseline and --trust-repo belong to --repository-moves`. RFC-0020 and ADR-0020 say doctor still rejects the plan-style flags.

The impact names a doctor operator who follows the flag clause. That is a named wrong action. FOLLOW_UP remains allowed: the adverse-consequence rule is a necessary condition for REQUIRED_REPAIR, not a command that every such finding must be REQUIRED_REPAIR. The publish-file clause still works. R-1 still owes the grant on the live doctor finding and must not name a flag doctor rejects. The README clause stays a visible follow-up. It does not withhold this CHANGES_REQUIRED decision.

### Required repairs and new wording claims

The draft case file has no separate Repair Menu. The proposed required-repair wording is in RUL-3, RUL-4, and RUL-5, and in Watson W-R-1, W-R-2, and W-R-3. Those proposals are PROPOSED. They are not implemented or validated.

#### R-1 / RUL-3 / W-R-1 — HOLDS

Proposed wording: a missing-scope plan finding names the unread reference and `.taskalisk/scope.toml` or `--trust-repo` / `--trust-owner`; a missing-scope doctor `profile.D3` names the unread reference and `.taskalisk/scope.toml` and does not tell the doctor operator to pass a flag live doctor rejects; keep the plan stderr remedy; add a maintained test.

New claims checked:

- Plan currently accepts `--trust-repo` / `--trust-owner`. The missing-file maintained test widens with `--trust-repo`. Naming those flags on a plan finding matches plan.
- Live doctor rejects plan-style `--trust-repo`. A doctor finding that named that flag would be a new false remedy. The draft forbids that. HOLDS.
- Doctor D3 already names `other/lib#2` in `concerns`. The repair still owes the grant.
- Plan `frontmatter.violation` currently names neither the unread reference nor the grant. Requiring both matches R-010.
- Keeping the plan stderr remedy does not replace the finding.
- A maintained test is required to show the repair. Validation remains PROPOSED. That is acceptable on this unrepaired head.

The wording resolves F-1 without claiming that doctor accepts plan flags, and without treating stderr as the finding.

#### R-2 / RUL-4 / W-R-2 — HOLDS

Proposed wording: preview with an invalid published file exits 2, writes no preview line, and prints a published-scope code plus a remedy that names the default-branch file. Add a maintained preview test.

The current run already exits 2 and writes no preview line. The new claim is the error identity and remedy. Output documentation already names `scope.published_invalid` and `scope.published_unreadable`. Reusing those codes, or an equally specific preview code whose problem and remedy name the default-branch file, would resolve the wrong-object recovery. The draft requires a published-scope code and a default-branch remedy. That does not invent a guarantee that preview currently has. Fail-closed exit is already observed and must remain.

#### R-3 / RUL-5 / W-R-3 — HOLDS

Proposed wording: preview from a checkout that contains `.taskalisk/scope.toml` reports that the working-tree copy was ignored, and still does not admit names that appear only in that copy. Add a maintained preview test.

`load` already sets `ignored_working_tree` from `working_tree_copy(dir)`. Preview passes the checkout directory and discards that flag. The repair asks preview to report the ignore that `live_parameters` already writes, and to keep R-004. The exercised fixture already kept published authority. The wording does not claim that the checkout copy is authority.

### Material reassurances

#### RUL-1 — HOLDS

Issue 576 text is data. Merge-base R-003, R-006, R-008, R-010, and R-012 are MUST. Issue acceptance and the test rule are on the recorded bar.

#### RUL-2 — HOLDS

On the exercised fixtures:

- Golden plan receipt admitted `other/lib` through git trees and blobs, not the contents API.
- Missing-file plan kept home owner `acme` and empty repos.
- Maintained invalid-file and non-regular-path tests passed and, on the invalid-file case, did not list open issues.
- Working-tree copy was not authority on plan tests, checkout doctor, and preview.
- Untrusted author in an admitted repository remained `issue.untrusted` and opaque.
- Replay result: replay exit 0, foreign admitted, empty gh log; later live plan exit 2 with `scope.published_invalid`.
- Head `.taskalisk/scope.toml` names only `flyingrobots/baker-street`, `owners = []`.

Limits remain: fake `gh` is not live GitHub; `--from-record` was untested; live GitHub admission of this repository was not executed.

#### RUL-8 — HOLDS

`docs/FAQ.md` is absent on the sealed head and base. RFC rollout and the pull request body disclose the FAQ wait. The excluded FAQ checkout was not examined. FAQ remedies are not a defect at this head.

#### RUL-9 — HOLDS

The post-merge live plan was not run. Head contains `.taskalisk/scope.toml`. Current `main` still returns 404 for that path. The head leaves the later step possible. An unmerged default branch is not a completed live plan. H-C-29 remains UNRESOLVED as a live compile, which the acceptance criteria require to be recorded rather than treated as done.

#### NOTE-BLOCKED — HOLDS

The decision is not BLOCKED. Fail-closed admission held on the exercised invalid and non-regular paths. The required repairs are bounded recovery and reporting repairs. No CRITICAL or HIGH finding is registered.

#### NOTE-TESTIMONY — FAILS

CASE_FILE notes say: "The front office authored the pull request. Investigator testimony is evidence. Front-office conclusions are not."

Front-office conclusions are not evidence. Investigator testimony is also not a substitute for the cited artifacts. This sentence is false as a records rule. The findings themselves were rechecked against artifacts, so the false sentence does not by itself change F-1 through F-3. The issued papers must not carry it. Proposed erratum E-1. This is a draft-paper defect, not a product finding.

### Rulings on F-6 and follow-ups

#### RUL-6 — HOLDS

F-6 stays FOLLOW_UP for the reasons under F-6. Preview maintained tests remain required by R-2 and R-3.

#### RUL-7 — HOLDS

F-4, F-5, F-7, F-8, F-9, F-10, F-11, and F-12 are FOLLOW_UP. None is CRITICAL or HIGH. Batched follow-ups do not withhold CHANGES_REQUIRED. They would not by themselves withhold a later READY if they remain below HIGH.

#### RUL-10 — HOLDS

Draft decision CHANGES_REQUIRED. READY is withheld by F-1, F-2, and F-3. No CRITICAL or HIGH finding is registered. Subject identity matched at this check.

### Probe dispositions

Validation of every maintained-test destination remains PROPOSED. A proposed optional graduation does not block this CHANGES_REQUIRED decision. Faulty probes stay archived.

| ID | Result | Evidence |
| --- | --- | --- |
| W-P-1 | HOLDS | Finding lines omit the R-010 grant. Destination MINIMIZE_THEN_PROMOTE for plan and doctor. Linked R-1. PROPOSED. |
| W-P-2 | HOLDS | Preview invalid stderr is the wrong code and problem. Fail-closed exit held. Linked R-2. PROPOSED. |
| W-P-3 | HOLDS | Successful preview receipt omitted the ignore report. Authority held. Linked R-3. PROPOSED. |
| W-P-4 | HOLDS | Wiring logs are investigative. Per-caller tests stay follow-up R-4. Preview assertions belong with R-2 and R-3. PROPOSED. |
| W-P-5 | HOLDS | Truncated tree and git/trees 404 were probe mutations. Maintained tests already cover invalid file and non-regular paths. Promotion PROPOSED; does not withhold this decision. |
| W-P-6 | HOLDS | Maintained tests assert commit and the substring `published`, not the digest. Executed receipts carried the digest. Strengthening PROPOSED. |
| W-P-7 | HOLDS | Named doctor authority held. R-012 directory unsettled. ARCHIVE until F-4 is settled. |
| W-P-8 | HOLDS | Dry-run first error is the scope diagnosis. Second error is F-5 FOLLOW_UP. ARCHIVE. |
| W-P-9 | HOLDS | Faulty fake-`gh` blob SHA oracle. Product requested the tree SHA. ARCHIVE. |
| W-P-10 | HOLDS | First workspace run failed setup: no `.git`. Later clone run passed. ARCHIVE. Not diagnostic RED. |
| W-P-11 | HOLDS | Named-repo plan from non-git cwd exited 2 with `git.command_failed`. Faulty probe. ARCHIVE. |
| W-P-12 | HOLDS | Hash padding made invalid TOML. Faulty oracle. ARCHIVE. |
| W-P-13 | HOLDS | Checkout doctor reported ignore. Harness search string was wrong. ARCHIVE the faulty search. |
| W-P-14 | HOLDS | Maintained suite runs confirm existing tests. ARCHIVE as new probes. |
| W-P-15 | HOLDS | Live plan NOT_ATTEMPTED. Packet forbade live planning. ARCHIVE. |
| W-P-16 | HOLDS | Passing authority and parser probes are investigative corroboration. ARCHIVE. Finite fixtures; fake `gh` is not live GitHub. |
| W-P-17 | HOLDS | Extra operator-settings `repositories` key made settings invalid. Passing control that the key is not a grant. ARCHIVE. |
| W-P-18 | HOLDS | M-A-38 oracle used plan stderr. Finding lines still omit the grant. ARCHIVE as faulty relative to R-010. W-P-1 is the finding-line witness. |

PROMOTE and RETAIN_IN_SPECIALIZED_SUITE were unused. That is acceptable: no existing maintained test already asserts the missing R-010 finding grant, preview recovery, or preview ignore report, and the truncated-tree cases belong in the published-scope suite if promoted.

### Coverage matrix

| ID | Result | Check |
| --- | --- | --- |
| COV-1 | HOLDS | Loader fetch is a single sequence, not a poll or retry loop. INAPPLICABLE is justified. |
| COV-2 | HOLDS | Replay used recorded scope and did not refetch. A later invalid published file failed a new live plan closed. Untested `--from-record` and live revocation stay named. |
| COV-3 | HOLDS | Invalid file, non-regular paths, truncated tree, and missing tree failed closed on the exercised methods. Live GitHub permission errors and interrupt during blob read stay untested. |
| COV-4 | HOLDS | Plan, doctor, preview, and dry-run recovery were exercised. R-010 finding text, preview recovery, and preview ignore report failed. Preview `--human` and live clone plan stay untested. |
| COV-5 | HOLDS | Holmes workspace, clippy, fmt, and Python artifacts exited 0. Moriarty published-scope suites passed. Independent GitHub check runs for head `3f120aa01839b50c6521d96328e35a1f3f8dc33e` succeeded. CodeRabbit skipped. CI green is not READY. |
| COV-6 | HOLDS | Live GitHub published-scope read was NOT_EXERCISED. The limit stays visible. Acceptance requires recording that the post-merge live plan is still open. |

COV-6 is a material coverage limit. It does not force INVESTIGATION_REQUIRED for this merge decision, because the acceptance criteria say to record whether the head leaves the later live plan possible, and not to treat an unmerged default branch as a completed live plan. The head contains the file. Live planning was forbidden.

Stateful rule: a material invariant with feasible runnable verification cannot support READY from inspection alone. This draft is CHANGES_REQUIRED, not READY. Fake-`gh` probes exercised the published-read identity on offline fixtures. Live GitHub remains a named limit.

### Decision

#### DEC-1 — HOLDS

Exact draft decision: `CHANGES_REQUIRED`.

Acceptance: the head is not READY. F-1, F-2, and F-3 are established required repairs. Precedence: no CRITICAL or HIGH finding; not BLOCKED; not INVESTIGATION_REQUIRED for the scoped merge question, because the remaining live-plan step is a recorded later definition-of-done item and COV-6 is visible. Path to READY names F-1, F-2, and F-3. Notes name R-1, R-2, and R-3. Completing those repairs, with their maintained tests, is the path. Follow-ups do not withhold READY. Remaining obligations: F-4 through F-12 follow-ups; post-merge live plan; FAQ wait; pull request 543 overlap unresolved; proposed probe graduations unvalidated.

The CASE_FILE decision line is only `CHANGES_REQUIRED`. The path and remaining obligations are present in later sections. That is enough for this check. Issuance still needs the false testimony sentence corrected.

## Unresolved items

- Live `taskalisk plan --repo .` of this repository against GitHub `main`. Recorded, not completed.
- F-4: whether R-012 inspects process cwd or the home checkout for `doctor --repo OWNER/NAME`.
- `--from-record` replay; live revocation between capture and a later live run; interrupt during blob read; live GitHub permission errors; preview `--human` text.
- FAQ files outside this head and `main`.
- Pull request 543 textual overlap, excluded except as a recorded overlap.
- Mutation calibration of maintained tests and of proposed graduations.

None of these unresolved items is decision-critical for CHANGES_REQUIRED at this head, given the recorded acceptance that the post-merge live plan cannot run until the file is on the default branch.

## Proposed errata

Do not edit frozen testimony.

### E-1 Case-file evidence sentence

- Original assertion: CASE_FILE notes, "Investigator testimony is evidence."
- Correction: Investigator testimony is not a substitute for cited artifacts. Front-office conclusions are not evidence.
- Reason: Records: testimony does not substitute for evidence.
- Evidence: this check reopened artifacts rather than accepting testimony.
- Affected decisions: none, if F-1 through F-3 continue to hold on the artifacts.

### E-2 Finding source locators

- Original assertion: F-4 sources include `$TMPDIR/…`. F-6 sources include the same paper.
- Correction: cite `holmes/evidence/probes/doctor-named-receipt.jsonl` for F-4, and `crates/taskalisk/tests/published_scope.rs` plus the caller and probe logs for F-6.
- Reason: testimony is not the artifact.
- Evidence: those artifacts were reopened in this check and support the observations.
- Affected decisions: none.

### E-3 Draft Repair Menu

- Original assertion: CASE_FILE has rulings that summarize R-1, R-2, and R-3, and no Repair Menu records.
- Correction: the issued case should carry the repair records, including audience, acceptance check, and PROPOSED validation, taken from the checked wording above.
- Reason: standard layout includes repairs when they exist. The checker can still check the ruling wording.
- Affected decisions: none, if the issued repair text stays within R-1, R-2, and R-3 as checked.

## Incomplete checks

This checker did not re-execute product probes. Saved artifacts were reopened. Mutation calibration was not performed. Live GitHub planning was not run.

## Exact draft decision

`CHANGES_REQUIRED`

Path to READY in the draft: F-1, F-2, and F-3.

## Recommendation

Revise and recheck.

The product decision CHANGES_REQUIRED, the required repairs F-1, F-2, and F-3, and the F-6 FOLLOW_UP disposition hold on the evidence. The draft papers still state that investigator testimony is evidence. That sentence must be corrected before issuance. After that paper correction, recheck the edited edition. Do not issue READY. Do not treat this check as the Agency decision.

No FAIL on F-1, F-2, F-3, or F-6. FAIL: NOTE-TESTIMONY. No UNRESOLVED decision obligation.

Valid only for the recorded artifacts, environment, and examined scope.
