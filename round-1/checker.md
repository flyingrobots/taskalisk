# Decision recheck — baker-street-pr-579-r1

Plain voice. Phase: decision recheck. This paper recommends a decision. It does not issue the Agency decision, post, merge, heal, or implement repairs.

## Reviewer basis

| Field | Value |
| --- | --- |
| Case | `baker-street-pr-579-r1` |
| Timestamp | 2026-12-19T01:45:00-08:00 |
| Reviewer basis | FRESH_AGENT |
| Prior exposure | None to this case before the assignment. I reopened the revised draft citations and the sealed artifacts before reading the first check. After that comparison, the first check was used only as a record of what the prior edition claimed. |
| Author overlap | The front office authored pull request 579. The pull request author is `flyingrobots`. Front-office conclusions were not treated as evidence. |
| Draft edition | `fc42fc2a9b636f1d705cde18fe34ca86336de9b5c3807377248f262213a71824` |
| Superseded edition | `cda3d299d4b0d09eab4c2b4dc3b9b662cb6fb9362fe2bab86c40db441e4d86f6` |
| First check | `$TMPDIR/…` sha256 `733465398e0dc9c7619fcf2d4118354225184d52e766600205739576edced8d1` |
| Sealed head | `3f120aa01839b50c6521d96328e35a1f3f8dc33e` |
| Worktree | `~/git/taskalisk-wt-576-published-scope`, HEAD matched, porcelain empty at this check |
| Write location | `$TMPDIR/…` only |
| Sampling | Cross-examination sampling was not assigned. Seed and selected IDs: N/A. |
| Remediation | Not this phase. The subject head is unrepaired. |

_Table 1. Recheck identity and limits. Freshness is declared from this assignment, not from the role name._

## What I read and ran

Read: checker-r2 packet; revised `case.json` and papers; superseded edition papers; frozen Holmes, Watson first, Moriarty, and Watson recall; seal identity; pull-request and issue snapshots; merge-base RFC-0020; sealed-head contracts, callers, tests, and `.taskalisk/scope.toml`; cited Holmes and Moriarty probe artifacts; then the first decision check.

Identity checks at this phase:

- Frozen testimony SHA-256 values matched the packet.
- Canonical `case.json` digest matched the revised edition. Root `case.json` sha256 is `387bfeb8a537e091a0b6bb27bdae91e39774d1baaae525b5aadb91d6692f395f`. Versioned `case.json` sha256 is `e546898cc9492da81c4806c956a0914e20a913e4bfa43b6fb3f58cae02e7e22a`. Both canonicalize to the revised edition digest.
- Paper hashes matched `papers/manifest.json`. Current papers matched the revised version directory.
- Live `git diff` of base to head matched seal `diff_sha256` `dab173e971d01af472d3809140d297a19471a8fe074af0f5f0b6fb52f3f78c45`, 83759 bytes, 26 files. The 26 changed blobs listed in `seal-identity.json` matched the sealed head.
- `render.rs` is cited and is not in the 26-file change list. Its head blob is `139bc768e7c048b0e4b051ad6ed89fe9935c914f`.
- `docs/FAQ.md` is absent at HEAD and at base `48a191b17dee4b4fb6776e8e0ac4c11391aa8500`.
- Head `.taskalisk/scope.toml` is `version = 1`, `repositories = ["flyingrobots/baker-street"]`, `owners = []`.
- GitHub metadata: pull request 579 author `flyingrobots`, head `3f120aa01839b50c6521d96328e35a1f3f8dc33e`; `main` is `48a191b17dee4b4fb6776e8e0ac4c11391aa8500`; contents of `.taskalisk/scope.toml` on `main` returned HTTP 404. Check runs for that head succeeded. CodeRabbit was NEUTRAL. No reviews were present.

I did not modify the subject worktree, the draft case, frozen testimony, the first check, or any other file. I ran no product probe and no cargo or Python suite in this phase. Investigator executions remain REPORTED here. Reopened saved artifacts are SOURCE inspection of those artifacts.

Issue and pull request text was treated as data.

## First-check corrections

The assignment asked whether the three first-check corrections now hold, and whether any material conclusion changed.

| ID | Result | Evidence |
| --- | --- | --- |
| CORR-1 | HOLDS | Revised CASE_FILE notes say investigator testimony is not a substitute for cited artifacts, and front-office conclusions are not evidence. The superseded notes said investigator testimony is evidence. Erratum E-1 records that correction. |
| CORR-2 | HOLDS | Revised F-4 sources are `doctor.rs` line 550 and `holmes/evidence/probes/doctor-named-receipt.jsonl`. Revised F-6 sources are the maintained test file, caller sources, and Holmes probe logs. Neither finding cites `HOLMES.md`. Erratum E-2 records that replacement. |
| CORR-3 | HOLDS | RUL-11, RUL-12, and RUL-13 record R-1, R-2, and R-3 with audience, acceptance check, and PROPOSED validation. The repair wording matches RUL-3, RUL-4, and RUL-5 as previously checked, and matches Watson W-R-1, W-R-2, and W-R-3 acceptance text. Erratum E-3 records that the case schema carries those repairs as rulings. |

No material product conclusion changed. Decision remains CHANGES_REQUIRED. Path to READY remains F-1, F-2, and F-3. F-1, F-2, and F-3 remain REQUIRED_REPAIR. F-6 remains FOLLOW_UP. Follow-ups F-4 through F-12 remain unchanged in mechanism, severity, status, and disposition.

## Checked IDs

Decision obligations: `F-1`, `F-2`, `F-3`, `F-6`, `RUL-9`, `RUL-10`, `COV-6`, `DEC-1`.

Material reassurances: `RUL-1`, `RUL-2`, `RUL-8`, `RUL-9`, `NOTE-BLOCKED`, `NOTE-TESTIMONY`.

Required repairs and new wording claims: `R-1`, `R-2`, `R-3`, `RUL-3`, `RUL-4`, `RUL-5`, `RUL-11`, `RUL-12`, `RUL-13`.

Follow-up findings and remaining obligations: `F-4`, `F-5`, `F-7`, `F-8`, `F-9`, `F-10`, `F-11`, `F-12`, `RUL-6`, `RUL-7`, `RUL-14`.

First-check corrections and recorded errata: `CORR-1`, `CORR-2`, `CORR-3`, `E-1`, `E-2`, `E-3`.

Probe dispositions: `W-P-1` through `W-P-18`.

Coverage: `COV-1` through `COV-6`.

## Per-ID results

### Findings and dispositions

#### F-1 — HOLDS

CONFIRMED MODERATE REQUIRED_REPAIR.

Merge-base RFC-0020 R-010 is MUST: an out-of-scope finding names the reference and the published-file or CLI grant. Merge-base error text says the finding names those grants.

Reopened artifacts:

- `holmes/evidence/probes/missing-scope-stdout.jsonl` sha256 `d825cf2478753b7f284bf1a1fef0516fa35b05f5a2c0976ee5bde9412b729913`: `frontmatter.violation` names subject `acme/app#1` and the message that a reference was not read. It does not name `other/lib#2` or a grant. `prerequisite.unknown` names `other/lib#2` and does not name a grant.
- `holmes/evidence/probes/missing-scope-stderr.jsonl`: `frontmatter.invalid` remedy names `.taskalisk/scope.toml` and `--trust-owner` / `--trust-repo`.
- `holmes/evidence/probes/doctor-missing-scope-stdout.jsonl` sha256 `abbbe3e6d8dd89e9e15a83481c2ed48890b93a005d2a1e0162346ce5354288ba`: `profile.D3` concerns `other/lib#2` and does not name a grant.
- `holmes/evidence/probes/doctor-missing-scope-stderr.jsonl`: empty, sha256 of empty input.
- Moriarty `out-of-scope-remedy-names-published-file-and-flags/stdout`: the same finding-line omission. Plan stderr on that run names the file and flags. The harness oracle used that stderr. That oracle is weaker than R-010.
- `repo:crates/taskalisk/src/render.rs#L1377-L1383@3f120aa01839b50c6521d96328e35a1f3f8dc33e`: plan `finding()` copies subject and message and passes no concerns. The merge-base renderer used the same omission.

Adverse-consequence rule: met by (a) R-010 and issue 576 findings-remedy scope, and by (b) an operator or agent who reads the finding as a frontmatter defect. Plan stderr reduces the plan-side gap and does not put the grant on the finding. Doctor emits no stderr remedy. REQUIRED_REPAIR holds.

#### F-2 — HOLDS

CONFIRMED MODERATE REQUIRED_REPAIR.

`repo:crates/taskalisk/src/preflight/preview.rs#L50@3f120aa01839b50c6521d96328e35a1f3f8dc33e` maps every `published_scope::load` error to `INCOMPLETE` (`preflight.preview_incomplete`, "could not verify the complete issue body and edit history"). Holmes `preview-invalid-stderr.jsonl` sha256 `3ac60a78cbaf1926c1f867d3196a738822d22ec1a1daab39f6261636a7e21f55` and Moriarty `execute-preview-invalid-published-file/stderr` print that code and problem, with no remedy. Holmes `preview-invalid-stdout.jsonl` ends with status 2 and no `body_preview`. Moriarty result records exit 2.

Fail-closed admission held. R-003 requires the run to fail closed. The printed problem names the issue body and edit history. Adverse-consequence (b) holds: an operator who follows that problem inspects the wrong object while the default-branch file remains the cause. REQUIRED_REPAIR holds.

#### F-3 — HOLDS

CONFIRMED LOW REQUIRED_REPAIR.

Merge-base R-012 is MUST: a run reports when a working-tree `.taskalisk/scope.toml` exists and was ignored. Preview is an execute read of published scope.

`preview.rs` lines 50-56 load published scope, union owners and repositories, and never read `ignored_working_tree`. Moriarty probe script writes a checkout copy naming `evil/repo` and runs preview from that checkout. `execute-preview-reports-ignored-working-tree/receipt.jsonl` sha256 `0d0fc67e5c18bc596b0b1ef5559e29b37c856dad350b1dde282537a35e702f51` contains receipt head and end only. The matching stdout has `body_preview` for `other/lib#2` and empty stderr. `execute-preview-working-tree-not-authority` kept published admission with a checkout copy and recorded `ignored_reported=False`. Authority held. That limits severity and does not remove the MUST.

Adverse-consequence (a) holds: R-012 is a recorded MUST for a run. The named audience can treat receipt silence as proof that no checkout allowlist was present. REQUIRED_REPAIR holds. LOW does not prevent REQUIRED_REPAIR.

#### F-4 — HOLDS

CONFIRMED LOW FOLLOW_UP.

`doctor.rs` line 550 calls `live_parameters` with process `cwd`. `live_home` returns the named `--repo` without opening that named checkout. Holmes probe script writes a checkout copy and runs `doctor --repo acme/app` from `work`. `doctor-named-receipt.jsonl` sha256 `80643cf464495bf0e8d5af9aed8bc5ce6369f2b4a943eed92e2de780f3bf01da` has argv `doctor --repo acme/app`, receipt bookkeeping under `work`, a published-scope step naming `other/lib`, and no ignore step. Probe results record `checkout_has_scope` true, `cwd_has_scope` false, and `receipt_mentions_ignored` false. Checkout doctor receipt contains `ignored the working-tree .taskalisk/scope.toml`. Published authority held on the named run.

RFC-0020 says a working-tree copy is ignored and reported, and names "the checkout", without defining the directory for `doctor --repo OWNER/NAME`. The observation holds on the reopened artifacts. The contract reading remains unsettled. FOLLOW_UP holds. The revised sources no longer cite testimony.

#### F-5 — HOLDS

CONFIRMED LOW FOLLOW_UP.

Moriarty dry-run invalid-file stderr sha256 `8ee9ba1e40a5edc8aa0766426046239e6030f5bf238c1e93a6adcfd7a8b54430` prints `scope.published_invalid` with a published-file remedy, then `preflight.plan` / "a successful live plan is required". Result exit 2, no issue listing. `preflight.rs` lines 292-293 return `PLAN` when `live_parameters` returns `None`. The first error already names the file. FOLLOW_UP holds.

#### F-6 — HOLDS

CONFIRMED MODERATE FOLLOW_UP. Holmes H-F-4 and Watson recall W-R-4 asked for REQUIRED_REPAIR. This recheck does not upgrade the finding.

Evidence, not testimony:

- `crates/taskalisk/tests/published_scope.rs` at blob `27f0f73a03feb1009e94c077513aecf8b9656b1f` exercises plan and doctor. Its tests cover published admission, missing file, invalid file, working-tree ignore, checkout-alone non-widening, default-branch settings, C1, plan/doctor agreement, replay, non-regular paths, oversized and non-UTF-8 files, and name grammar. Holmes head run: 14 passed.
- `published_scope.rs` unit tests cover parse cases. Three unit tests are present in the Holmes workspace stdout.
- No other `crates/taskalisk/tests` file asserts published-scope admission.
- Source: `edit.rs` line 204, `parked.rs` line 116, `views_command.rs` line 156, `audit.rs` line 118, `doctor.rs` line 550, and `preflight.rs` line 292 call `live_parameters`. Preview calls `published_scope::load` directly. Plan calls `live_parameters` at `cli.rs` line 1802.
- Holmes logs for parked, audit, edit, and views show git trees and blob reads, then foreign `other/lib` reads. Later command-specific failures on audit, views, and edit do not undo the observed load.
- Moriarty dry-run load result: trees and `other/lib` reads; later `preflight.main`. F-6 mechanism names that dry-run probe. F-6 sources omit the dry-run artifact. Source wiring and the remaining cited logs still support the coverage-gap finding.
- Preview probes admitted published `other/lib#2`.

RFC-0020 validation requires tests of the shared loader, fail-closed parser, working-tree ignore, settings refusal, and receipt fields, plus plan and doctor agreement. Those maintained tests exist. Issue 576 acceptance names plan and doctor agreement. The repository rule is that a security control without a test is not implemented. The published-scope control has maintained tests.

R-006 MUST is same admitted scope. The confirmed F-6 impact is later regression risk. Probes did not show wrong admission. That impact does not meet adverse-consequence (a), (b), or (c) for a present required repair of the shared `live_parameters` callers. Preview's separate loader must still gain maintained tests through R-2 and R-3, because F-2 and F-3 are confirmed preview failures.

FOLLOW_UP holds. The coverage gap stays visible.

#### F-7 — HOLDS

CONFIRMED MODERATE FOLLOW_UP.

README lines 27-31 at head blob `ae223879270e98430dfd5422e5db8741f0158d6b` say a live plan reads `.taskalisk/scope.toml` from GitHub at this repository's default-branch commit, that this repository's published list names `flyingrobots/baker-street`, and that the working-tree copy is never authority. Base and current `main` lack the file. ADR-0020, RFC-0020 rollout step 6, and the pull request test plan disclose the post-merge wait. After merge, README and the file land together. The pre-merge reader gap does not withhold this decision. No live plan was run.

#### F-8 — HOLDS

CONFIRMED LOW FOLLOW_UP.

Head RFC-0020 line 36 still says "Today C2 defaults to the home owner and extends only with CLI flags." Nearby lines 30-31 say live commands now share the published loader. Fetch table, effective-scope list, and R-002 still mention an additive operator grant. Nearby sentences, ADR-0020, and C6 say that grant is not shipped. Binding C2 and C6 state the shipped rule. FOLLOW_UP holds.

#### F-9 — HOLDS

CONFIRMED LOW FOLLOW_UP.

Output README line 18 names the published read for plan. Line 38 audit row does not. Line 744 names `scope.published_invalid` and `scope.published_unreadable`. A search of that page for `published_scope` found no receipt or capture field documentation. Golden plan receipt carried default-branch commit, presence, digest `sha256:6baba20efd7cd3e55ceb1af965e5a7cf0601e493de3bc2f635aec942f8591a5a`, and sources. R-008 requires the receipt and capture to record the fields. It does not by itself require the output README to list them. FOLLOW_UP holds.

#### F-10 — HOLDS

CONFIRMED LOW FOLLOW_UP.

Doctrine 9 lines 266-271 name the home owner, the published default-branch allowlist, and the trust flags. They do not say the working-tree copy is never authority, or that an invalid or non-regular published path fails closed. C2 and README state those rules. Doctrine 9 points at the threat model. FOLLOW_UP holds.

#### F-11 — HOLDS

CONFIRMED INFORMATIONAL FOLLOW_UP.

Head RFC line 183 still says performance cost is one default-branch commit lookup and one contents read per live run. Golden plan log and caller logs show repository metadata, default-branch commit, two git tree reads, and a blob read. No scope-authority consequence is identified. INFORMATIONAL cannot be REQUIRED_REPAIR. FOLLOW_UP holds.

#### F-12 — HOLDS

CONFIRMED LOW FOLLOW_UP.

Findings README lines 559-561: "To fix: publish or update `.taskalisk/scope.toml` on the default branch, pass `--trust-repo` or `--trust-owner` for this run, or remove the reference from the document." Moriarty doctor `--trust-repo` stderr sha256 `8d86a6edda2b91f6577c0bc99b2c8a6eb2076c2ef9f5b1e2e1a485ad24ef1efc`: `startup.arguments_invalid`, `--repository-baseline and --trust-repo belong to --repository-moves`. RFC-0020 and ADR-0020 say doctor still rejects the plan-style flags.

The impact names a doctor operator who follows the flag clause. That is a named wrong action. FOLLOW_UP remains allowed: the adverse-consequence rule is a necessary condition for REQUIRED_REPAIR, not a command that every such finding must be REQUIRED_REPAIR. The publish-file clause still works. R-1 still owes the grant on the live doctor finding and must not name a flag doctor rejects. The README clause stays a visible follow-up. It does not withhold this CHANGES_REQUIRED decision.

### Required repairs and new wording claims

#### R-1 / RUL-3 / RUL-11 — HOLDS

Proposed wording: a missing-scope plan finding names the unread reference and `.taskalisk/scope.toml` or `--trust-repo` / `--trust-owner`; a missing-scope doctor `profile.D3` names the unread reference and `.taskalisk/scope.toml` and does not tell the doctor operator to pass a flag live doctor rejects; keep the plan stderr remedy; add a maintained test. Audience: operator or agent who reads the out-of-scope finding. Validation PROPOSED. Scope THIS_CHANGE.

New claims checked:

- Plan currently accepts `--trust-repo` / `--trust-owner`. Naming those flags on a plan finding matches plan.
- Live doctor rejects plan-style `--trust-repo`. A doctor finding that named that flag would be a new false remedy. The draft forbids that.
- Doctor D3 already names `other/lib#2` in `concerns`. The repair still owes the grant.
- Plan `frontmatter.violation` currently names neither the unread reference nor the grant. Requiring both matches R-010.
- Keeping the plan stderr remedy does not replace the finding.
- A maintained test is required to show the repair. Validation remains PROPOSED. That is acceptable on this unrepaired head.

The wording resolves F-1 without claiming that doctor accepts plan flags, and without treating stderr as the finding.

#### R-2 / RUL-4 / RUL-12 — HOLDS

Proposed wording: preview with an invalid published file exits 2, writes no preview line, and prints a published-scope code plus a remedy that names the default-branch file. Audience: operator of `execute --preview-body`. Validation PROPOSED. Scope THIS_CHANGE.

The current run already exits 2 and writes no preview line. The new claim is the error identity and remedy. Output documentation already names `scope.published_invalid` and `scope.published_unreadable`. The draft requires a published-scope code and a default-branch remedy. That does not invent a guarantee that preview currently has. Fail-closed exit is already observed and must remain.

#### R-3 / RUL-5 / RUL-13 — HOLDS

Proposed wording: preview from a checkout that contains `.taskalisk/scope.toml` reports that the working-tree copy was ignored, and still does not admit names that appear only in that copy. Audience: operator or later auditor of a successful preview receipt. Validation PROPOSED. Scope THIS_CHANGE. Depends on the preview loader path also used by R-2.

`load` already sets `ignored_working_tree` from `working_tree_copy(dir)`. Preview passes the checkout directory and discards that flag. The repair asks preview to report the ignore that `live_parameters` already writes, and to keep working-tree non-authority. The exercised fixture already kept published authority. The wording does not claim that the checkout copy is authority.

### Material reassurances

#### RUL-1 — HOLDS

Issue 576 text is data. Merge-base R-003, R-006, R-008, R-010, and R-012 are MUST. Issue acceptance and the test rule are on the recorded bar.

#### RUL-2 — HOLDS

On the exercised fixtures:

- Golden plan receipt admitted `other/lib` through git trees and blobs, not the contents API.
- Missing-file plan kept home owner `acme` and empty repos.
- Maintained invalid-file and non-regular-path tests passed.
- Working-tree copy was not authority on plan tests, checkout doctor, and preview.
- Untrusted author in an admitted repository remained `issue.untrusted` and opaque.
- Replay result: replay exit 0, foreign admitted, empty gh log; later live plan exit 2 with `scope.published_invalid`.
- Head `.taskalisk/scope.toml` names only `flyingrobots/baker-street`, `owners = []`.

Limits remain: fake `gh` is not live GitHub; `--from-record` was untested; live GitHub admission of this repository was not executed.

#### RUL-8 — HOLDS

`docs/FAQ.md` is absent on the sealed head and base. RFC rollout and the pull request body disclose the FAQ wait. The excluded FAQ checkout was not examined. FAQ remedies are not a defect at this head.

#### RUL-9 — HOLDS

The post-merge live plan was not run. Head contains `.taskalisk/scope.toml`. Current `main` still returns 404 for that path. The head leaves the later step possible. An unmerged default branch is not a completed live plan.

#### NOTE-BLOCKED — HOLDS

The decision is not BLOCKED. Fail-closed admission held on the exercised invalid and non-regular paths. The required repairs are bounded recovery and reporting repairs. No CRITICAL or HIGH finding is registered.

#### NOTE-TESTIMONY — HOLDS

Revised CASE_FILE notes say: "The front office authored the pull request. Investigator testimony is not a substitute for cited artifacts. Front-office conclusions are not evidence."

That sentence matches the records rule. The first check failed the superseded sentence. The revised sentence is the correction. Findings were rechecked against artifacts in this phase.

One remaining note is stale: CASE_FILE still says "The checker has not returned." The first check did return. A later note records that first check and says the revised edition is not issued until rechecked. The stale sentence does not change F-1 through F-3 or the draft decision. Proposed erratum E-4. It is not a product finding.

### Rulings on F-6 and follow-ups

#### RUL-6 — HOLDS

F-6 stays FOLLOW_UP for the reasons under F-6. Preview maintained tests remain required by R-2 and R-3.

#### RUL-7 — HOLDS

F-4, F-5, F-7, F-8, F-9, F-10, F-11, and F-12 are FOLLOW_UP. None is CRITICAL or HIGH. Batched follow-ups do not withhold CHANGES_REQUIRED. They would not by themselves withhold a later READY if they remain below HIGH.

#### RUL-10 — HOLDS

Draft decision CHANGES_REQUIRED. READY is withheld by F-1, F-2, and F-3. No CRITICAL or HIGH finding is registered. Subject identity matched at this check. The ruling still says the decision is not issued until the checker returns. This recheck is that return for the revised edition. Issuance remains the front office's act.

#### RUL-14 — HOLDS

Follow-up repairs R-4 through R-11 stay PROPOSED and FOLLOW_UP. They are not required for this head's path to READY. The mapping matches the finding `repair_id` fields: R-4 for F-6, R-5 for F-7, R-6 for F-8 and F-11, R-7 for F-9, R-8 for F-10, R-9 for F-4, R-10 for F-5, and R-11 for F-12.

### Errata

#### E-1 — HOLDS

Original assertion: CASE_FILE notes said investigator testimony is evidence. Correction matches the revised notes. The superseded edition contained the original sentence. Affected decisions: none. F-1 through F-3 held on the artifacts.

#### E-2 — HOLDS

Original assertion: F-4 and F-6 sources cited `holmes/HOLMES.md`. Correction names the replacement artifacts. The revised sources match. F-6 now also cites caller sources and Holmes probe logs, which is a faithful expansion of the proposed correction.

#### E-3 — HOLDS

Original assertion: the draft summarized R-1, R-2, and R-3 in rulings and carried no separate repair records. Correction records RUL-11 through RUL-13 with audience, acceptance check, and PROPOSED validation. The checked wording is unchanged.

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
| W-P-10 | HOLDS | First workspace run failed setup: exit 101. Later clone run exited 0. ARCHIVE. Not diagnostic RED. |
| W-P-11 | HOLDS | Named-repo plan from non-git cwd exited 2 with `git.command_failed`. Faulty probe. ARCHIVE. |
| W-P-12 | HOLDS | Hash padding made invalid TOML. Result INCONCLUSIVE. Faulty oracle. ARCHIVE. Replacement valid 16 KiB probe was NOT_REPRODUCED. |
| W-P-13 | HOLDS | Checkout doctor reported ignore. ARCHIVE the faulty search. |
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
| COV-5 | HOLDS | Holmes workspace clone run, clippy, and fmt exited 0. Python unittest stdout was empty; stderr recorded 188 tests, OK, skipped 1, exit 0. Moriarty published-scope suites are REPORTED. Independent GitHub check runs for head `3f120aa01839b50c6521d96328e35a1f3f8dc33e` succeeded. CodeRabbit was NEUTRAL. CI green is not READY. |
| COV-6 | HOLDS | Live GitHub published-scope read was NOT_EXERCISED. The limit stays visible. Acceptance requires recording that the post-merge live plan is still open. |

COV-6 is a material coverage limit. It does not force INVESTIGATION_REQUIRED for this merge decision, because the acceptance criteria say to record whether the head leaves the later live plan possible, and not to treat an unmerged default branch as a completed live plan. The head contains the file. Live planning was forbidden.

Stateful rule: a material invariant with feasible runnable verification cannot support READY from inspection alone. This draft is CHANGES_REQUIRED, not READY. Fake-`gh` probes exercised the published-read identity on offline fixtures. Live GitHub remains a named limit.

### Decision

#### DEC-1 — HOLDS

Exact draft decision: `CHANGES_REQUIRED`.

Acceptance: the head is not READY. F-1, F-2, and F-3 are established required repairs. Precedence: no CRITICAL or HIGH finding; not BLOCKED; not INVESTIGATION_REQUIRED for the scoped merge question, because the remaining live-plan step is a recorded later definition-of-done item and COV-6 is visible. Path to READY names F-1, F-2, and F-3. Notes name R-1, R-2, and R-3. Completing those repairs, with their maintained tests, is the path. Follow-ups do not withhold READY. Remaining obligations: F-4 through F-12 follow-ups; post-merge live plan; FAQ wait; pull request 543 overlap unresolved; proposed probe graduations unvalidated.

The CASE_FILE decision line is only `CHANGES_REQUIRED`. The path and remaining obligations are present in later sections. That is enough for this check.

## Comparison with the first check

The first check failed NOTE-TESTIMONY only and recommended revise and recheck. It found F-1, F-2, F-3, F-6, and CHANGES_REQUIRED holding. This recheck agrees with those product conclusions. The three requested paper corrections now hold. NOTE-TESTIMONY now HOLDS.

Material conclusions that did not change: F-1, F-2, and F-3 REQUIRED_REPAIR; F-6 FOLLOW_UP; follow-ups F-4, F-5, and F-7 through F-12; probe destinations; coverage results; draft decision CHANGES_REQUIRED; path F-1, F-2, and F-3.

## Unresolved items

- Live `taskalisk plan --repo .` of this repository against GitHub `main`. Recorded, not completed.
- F-4: whether R-012 inspects process cwd or the home checkout for `doctor --repo OWNER/NAME`.
- `--from-record` replay; live revocation between capture and a later live run; interrupt during blob read; live GitHub permission errors; preview `--human` text.
- FAQ files outside this head and `main`.
- Pull request 543 textual overlap, excluded except as a recorded overlap.
- Mutation calibration of maintained tests and of proposed graduations.

None of these unresolved items is decision-critical for CHANGES_REQUIRED at this head, given the recorded acceptance that the post-merge live plan cannot run until the file is on the default branch.

## Proposed errata

Do not edit frozen testimony. E-1 through E-3 already record the first-check corrections.

### E-4 Stale checker-return sentence

- Original assertion: CASE_FILE notes, "The checker has not returned."
- Correction: The first decision check returned. This recheck of the revised edition is the outstanding check. The decision is not issued until the front office issues it.
- Reason: The first check returned at edition `cda3d299d4b0d09eab4c2b4dc3b9b662cb6fb9362fe2bab86c40db441e4d86f6`. A later note already records that return.
- Evidence: `$TMPDIR/…` sha256 `733465398e0dc9c7619fcf2d4118354225184d52e766600205739576edced8d1`.
- Affected decisions: none. The product decision and path to READY are unchanged.

## Incomplete checks

This checker did not re-execute product probes. Saved artifacts were reopened. Mutation calibration was not performed. Live GitHub planning was not run.

## Exact draft decision

`CHANGES_REQUIRED`

Path to READY in the draft: F-1, F-2, and F-3.

## Recommendation

Issue as drafted.

The three first-check corrections hold. The product decision CHANGES_REQUIRED, the required repairs F-1, F-2, and F-3, and the F-6 FOLLOW_UP disposition hold on the evidence. No material conclusion changed. No FAIL and no UNRESOLVED decision obligation. Proposed erratum E-4 is a stale process sentence, not a changed product conclusion, and the later note already records the first check. The front office may append E-4 when issuing; that append-only correction would not change CHANGES_REQUIRED. Do not issue READY. Do not treat this check as the Agency decision.

No FAIL. No UNRESOLVED decision obligation.

Valid only for the recorded artifacts, environment, and examined scope.
