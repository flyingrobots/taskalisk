# Watson recall — baker-street-pr-579-r1

Plain voice. Phase: watson recall. This paper preserves the first deposition, proposes repairs and probe destinations, and does not issue the case decision.

## Header and exposure

| Field | Value |
| --- | --- |
| Case | `baker-street-pr-579-r1` |
| Timestamp | 2026-12-19T01:42:00-08:00 |
| Head | `3f120aa01839b50c6521d96328e35a1f3f8dc33e` |
| First deposition | `$TMPDIR/…` sha256 `dc25802f2201fc37c12751092bb1496e3b1e1e2f027f97c897f483922314f32a`, 32373 bytes, unchanged |
| Holmes | `$TMPDIR/…` sha256 `09a0aeccf37a7aec05e779fcc3e8938c4b1188e3309fe2b22e40303c9f2c1e4c` |
| Moriarty | `$TMPDIR/…` sha256 `8720a9ee2daba7215a4ba7d35abe741b46cc71c71f124e124cb826b78272f7c5` |
| Provisional adjudication | `$TMPDIR/…` sha256 `56a188ce18c392e7646a00d8a24f86daa94e81344421de0d119001355f76decf` |
| Worktree | `~/git/taskalisk-wt-576-published-scope` at the sealed head; porcelain empty; read-only |
| Author overlap | The front office authored pull request 579. Front-office conclusions were not treated as evidence. |

_Table 1. Recall identities. Frozen testimony hashes match the provisional paper._

I am the same Watson context that wrote the first deposition. I have now read Holmes, Moriarty, and the provisional adjudication. I inspected the named probe artifacts and the sealed worktree. I ran no new product probes. Reports of others' executions remain REPORTED here except where I inspected the saved artifacts myself.

The merge-base RFC-0020 saved at `holmes/evidence/base-contracts/rfc-0020-merge-base.md` is the policy the acceptance criteria name. Its R-006, R-008, R-010, and R-012 are MUST.

## Check of affected audiences

A "nothing to do" result would be false. Operators of plan and doctor still lack the R-010 grant on the finding line. Execute preview still names the wrong recovery and omits the R-012 ignore report. The R-006 commands other than plan and doctor still lack maintained admission tests. Documentation follow-ups remain for README timing, RFC leftovers, output receipt fields, and doctrine 9. After merge, a clone of `main` receives README and `.taskalisk/scope.toml` together, so the first-deposition README present-tense sentence is not by itself a required post-merge operator repair.

## Dispute of a provisional disposition

### F-6 maintained tests for the other R-006 commands

Provisional disposition: FOLLOW_UP for callers that share `live_parameters`, and open on whether preview's separate loader needs a maintained test before READY.

Recall disposition: REQUIRED_REPAIR.

Evidence: packet acceptance criterion "A security control without a test is not implemented." Merge-base RFC-0020 R-006 MUST: "Plan, doctor, edit, parked, views, audit, and execute preflight use the same admitted scope." Holmes H-C-16 REFUTED maintained coverage beyond plan and doctor. `crates/taskalisk/tests/published_scope.rs` exercises plan and doctor. Preview calls `published_scope::load` directly at `repo:crates/taskalisk/src/preflight/preview.rs#L50-L50@3f120aa01839b50c6521d96328e35a1f3f8dc33e` and does not share `live_parameters`. Holmes and Moriarty probes showed loader wiring on several of those commands. Wiring probes are not a maintained test of the control.

The adverse-consequence rule is met by (a): the recorded acceptance bar and R-006. Current probes did not show wrong admission. That limits severity; it does not replace the missing test.

I do not dispute F-1, F-2, or F-3 as REQUIRED_REPAIR. Moriarty marked M-F-1 and M-F-2 FOLLOW_UP. The provisional upgrade of those two to REQUIRED_REPAIR holds: R-012 and R-003 are accepted MUST obligations, and preview's invalid-file text sends the operator to body history.

Moriarty M-A-38 recorded R-010 as NOT_REPRODUCED because plan stderr `frontmatter.invalid` names `.taskalisk/scope.toml` and the flags (`moriarty/evidence/probes/out-of-scope-remedy-names-published-file-and-flags/stderr`). That oracle is weaker than R-010. The same run's finding lines still omit the grant (`moriarty/evidence/probes/out-of-scope-remedy-names-published-file-and-flags/stdout`). Holmes H-A-11 and the saved finding artifacts control F-1.

## F-7 answer to the provisional unless-clause

Provisional F-7 stayed FOLLOW_UP unless recall showed a first-run reader would take a wrong action that ADR-0020, RFC-0020, and the pull request test plan do not prevent.

I keep FOLLOW_UP. After merge, README and the published file land on `main` together. The ordinary operator clone of `main` does not receive the new README before that merge. A reader of the unmerged pull-request head can over-read "This repository's published list names `flyingrobots/baker-street`", but the maintainer and documentation audiences have the wait disclosed. README already says the working-tree copy is never authority. I do not find a post-merge wrong action from that sentence alone.

## Repair menu

Proposed repairs stay PROPOSED. Validation is PROPOSED. Scope THIS_CHANGE is the merge candidate; FOLLOW_UP is later work. Order is impact and decision necessity, then yield per effort.

### Required repairs

#### W-R-1 Put the R-010 grant on the out-of-scope finding

- Finding IDs: F-1, H-F-1
- Type: CODE, TEST
- Concrete edit: When plan emits `frontmatter.violation` for an out-of-scope reference, the finding names the unread reference and the grant that would admit it on that command: publish or update `.taskalisk/scope.toml` on the default branch, or pass `--trust-repo` / `--trust-owner`. When doctor emits `profile.D3`, the finding names the unread reference and the published-file grant. Doctor rejects plan-style `--trust-repo` on a live diagnosis (`moriarty/evidence/probes/doctor-still-rejects-plan-style-trust-repo/stderr`: `--repository-baseline and --trust-repo belong to --repository-moves`, exit 3). Plan's `finding()` path currently copies subject and message and drops `concerns` (`repo:crates/taskalisk/src/render.rs#L1377-L1383@3f120aa01839b50c6521d96328e35a1f3f8dc33e`). The observed plan finding message is "a reference names a repository outside the read scope; it was not read" with subject `acme/app#1` and no grant (`holmes/evidence/probes/missing-scope-stdout.jsonl`, sha256 `d825cf2478753b7f284bf1a1fef0516fa35b05f5a2c0976ee5bde9412b729913`). Doctor's `profile.D3` names `other/lib#2` in `concerns` and does not name a grant (`holmes/evidence/probes/doctor-missing-scope-stdout.jsonl`, sha256 `abbbe3e6d8dd89e9e15a83481c2ed48890b93a005d2a1e0162346ce5354288ba`). Doctor stderr on that run was empty (`holmes/evidence/probes/doctor-missing-scope-stderr.jsonl`). Keep the plan stderr `frontmatter.invalid` remedy; it does not replace the finding. If a new field is required, bump the finding schema.
- Audience: Operator or agent who reads the finding line after a missing or too-narrow published list. Wrong action: treat the finding as a frontmatter defect and edit the issue, or stop without publishing the repository. A plan operator who never reads stderr also never sees the one-run flags. Doctor is the diagnosis command named by the skill; its stderr on the probed run gave no remedy. A doctor finding that named `--trust-repo` would send that operator to a flag doctor rejects on a live diagnosis.
- Rationale: Merge-base R-010 MUST. Issue 576 lists findings remedies. The findings README update does not put the grant on the finding.
- Effort: small to medium. Assumes the core finding already knows the unread reference.
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: none
- Acceptance check: A missing-scope plan finding names the unread reference and `.taskalisk/scope.toml` or `--trust-repo` / `--trust-owner`. A missing-scope doctor `profile.D3` names the unread reference and `.taskalisk/scope.toml`, and does not tell the doctor operator to pass a flag that live doctor rejects.
- Validation: PROPOSED. The saved missing-scope artifacts are the RED witnesses. A maintained test does not yet assert the grant on the finding.

#### W-R-2 Make preview report a published-scope failure as a published-scope failure

- Finding IDs: F-2, H-F-2, M-F-2
- Type: CODE, TEST
- Concrete edit: In `preview.rs`, stop mapping every `published_scope::load` error to `INCOMPLETE`. Emit `scope.published_invalid` or `scope.published_unreadable` with the same published-file remedy plan uses, or an equally specific preview code whose problem and remedy name `.taskalisk/scope.toml` on the default branch. Observed stderr is `preflight.preview_incomplete` / `could not verify the complete issue body and edit history`, with no remedy (`holmes/evidence/probes/preview-invalid-stderr.jsonl`, sha256 `3ac60a78cbaf1926c1f867d3196a738822d22ec1a1daab39f6261636a7e21f55`; Moriarty M-A-28 stderr matches).
- Audience: Operator who runs `execute --preview-body` while the published allowlist is invalid. Wrong action: inspect the issue body and edit history, because that is the printed problem, while the default-branch file remains the cause. The run still exits 2 and writes no `body_preview`.
- Rationale: Fail-closed admission held. Recovery text names the wrong object. Output docs say preview reads the published default-branch scope.
- Effort: small
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: none
- Acceptance check: Preview with an invalid published file exits 2, writes no preview line, and prints a published-scope code plus a remedy that names the default-branch file.
- Validation: PROPOSED

#### W-R-3 Make preview report an ignored working-tree allowlist

- Finding IDs: F-3, H-F-2, M-F-1
- Type: CODE, TEST
- Concrete edit: After `published_scope::load` in preview, if `ignored_working_tree` is true, write the same ignore report `live_parameters` writes, on the receipt or on operator-visible output. Preview currently loads the published scope and never reads `ignored_working_tree` (`repo:crates/taskalisk/src/preflight/preview.rs#L50-L56@3f120aa01839b50c6521d96328e35a1f3f8dc33e`). Moriarty M-A-32 receipt contains head and end only (`moriarty/evidence/probes/execute-preview-reports-ignored-working-tree/receipt.jsonl`, sha256 `0d0fc67e5c18bc596b0b1ef5559e29b37c856dad350b1dde282537a35e702f51`). Authority held: preview of `other/lib#2` succeeded with a checkout copy naming `evil/repo`.
- Audience: Operator or later auditor of a successful preview receipt in a checkout that contains `.taskalisk/scope.toml`. Wrong action: treat the receipt as silent proof that no checkout allowlist was present, or assume the checkout copy was consulted.
- Rationale: Merge-base R-012 MUST: "A run reports when a working-tree `.taskalisk/scope.toml` exists and was ignored." Preview is a run that reads published scope. Issue 576 scope includes execute preflight.
- Effort: small
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: none
- Acceptance check: Preview from a checkout that contains `.taskalisk/scope.toml` reports that the working-tree copy was ignored, and still does not admit names that appear only in that copy.
- Validation: PROPOSED

#### W-R-4 Add maintained admission tests for the remaining R-006 commands

- Finding IDs: F-6, H-F-4
- Type: TEST
- Concrete edit: Add offline maintained tests, using the existing fake `gh` published-scope fixture, that `edit`, `parked`, `views render`, `audit`, `execute --preview-body`, and `execute --dry-run` each admit a repository named only by a valid published list, and that an invalid published file fails each of those commands closed before a foreign issue is used. Preview tests must also cover W-R-2 and W-R-3. Dry-run needs operator settings outside the checkout, as Moriarty M-A-39 already constructed. Do not treat a later command-specific fixture failure as a scope miss if the published repository was read; assert the scope load and the fail-closed invalid-file path.
- Audience: Maintainer of a later caller change. Wrong action: change one command's scope assembly and ship it because plan and doctor tests still pass.
- Rationale: Packet acceptance: a security control without a test is not implemented. R-006 names those commands. Current probes are investigative, not maintained coverage.
- Effort: medium. Dry-run and audit fixtures need more fake-`gh` surface than plan.
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: W-R-2 and W-R-3 for the preview assertions
- Acceptance check: The new tests fail on a deliberate omission of the published load in one named caller, and pass on this head after the preview repairs.
- Validation: PROPOSED. Mutation calibration was not performed in this case.

### Follow-up repairs

These do not meet REQUIRED_REPAIR, or they are below the required set. They stay visible.

#### W-R-5 Tell a branch builder that a live run reads the default branch

- Finding IDs: F-7, W-F-1
- Type: DOC
- Concrete edit: In README, after the published-list sentence, state that a live plan reads GitHub `main`, so a feature-branch copy of `.taskalisk/scope.toml` is not yet the published list. Optionally add the same sentence under the `AGENTS.md` first-run command.
- Audience: Person who builds the pull-request head and runs `taskalisk plan --repo .` before merge.
- Rationale: ADR-0020, RFC-0020 rollout step 6, and the pull request test plan already disclose the wait to the maintainer. After merge, README and the file ship together.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: README states the default-branch wait in one sentence.
- Validation: PROPOSED

#### W-R-6 Remove implemented-page leftovers from RFC-0020

- Finding IDs: F-8, W-F-2, F-11, H-F-5
- Type: DOC
- Concrete edit: Recast RFC-0020 motivation so "today" no longer describes the pre-loader default as current shipped behaviour. In the fetch table, effective-scope list, and R-002, stop listing an additive operator grant as a current missing-file source; keep R-013 as MAY and not shipped. Replace the performance sentence with the implemented fetch: default-branch commit lookup, git tree reads, and a blob read.
- Audience: Documentation reader of RFC-0020. Wrong action on the leftover grant rows: look for a local settings grant that C6 and ADR-0020 say is not shipped. The performance sentence understates GitHub calls and has no scope-authority consequence.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: RFC-0020 current-behaviour sentences match C2 and C6, and the performance sentence matches the git trees/blobs fetch.
- Validation: PROPOSED

#### W-R-7 Document published-scope receipt fields and the audit read

- Finding IDs: F-9, W-F-3, W-F-4
- Type: DOC
- Concrete edit: In `docs/topics/output/README.md`, name the live receipt step and capture field `parameters.published_scope`, including default-branch commit, presence, digest or absence, and sources. Add the published default-branch scope to the `audit --repo PATH` reads cell.
- Audience: Reader of the output contract. Wrong action: look for published-scope facts only in `source.trust`, or treat audit as outside the published list.
- Rationale: Executed plan and doctor receipts carried the R-008 fields. R-008 requires the receipt and capture to record them. It does not by itself require the output README to list them. Issue 576 docs list does not name the output README. Packet scope does include output documentation as updated by this head.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: The output contract names the receipt and capture fields and the audit read.
- Validation: PROPOSED

#### W-R-8 Align skill doctrine 9 with C2's working-tree and fail-closed rules

- Finding IDs: F-10, W-F-5
- Type: DOC
- Concrete edit: In doctrine 9, add that the working-tree copy is never authority and that an invalid or non-regular published path fails the run closed.
- Audience: Skill reader who stops at doctrine 9. C2 and README already state those rules. `AGENTS.md` tells a repository agent to read the threat model first.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: Doctrine 9 states working-tree non-authority and fail-closed invalid published paths.
- Validation: PROPOSED

#### W-R-9 Settle and, if required, report a checkout copy when doctor `--repo OWNER/NAME` runs outside that checkout

- Finding IDs: F-4, H-F-3
- Type: DOC, and CODE only if the settled reading of R-012 requires the report
- Concrete edit: Record whether R-012's working tree is the process cwd or the home checkout named by `--repo`. Holmes observed `doctor --repo acme/app` from `work` with a copy in `repo`: published authority held, receipt had no ignore step (`holmes/evidence/probes/doctor-named-receipt.jsonl`). Moriarty M-A-21 treated the same shape as cwd having no copy. RFC-0020 says "If a working-tree copy exists" and "the checkout" without defining the named-`--repo` directory.
- Audience: Operator who follows the skill and runs doctor with `--repo OWNER/NAME` from another directory.
- Effort: small for the contract sentence; small to medium if the report must follow the home checkout
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: The RFC or C2 names the directory R-012 inspects, and doctor matches that directory.
- Validation: PROPOSED

#### W-R-10 Keep dry-run's published-scope error as the terminating diagnosis

- Finding IDs: F-5, M-F-3
- Type: CODE
- Concrete edit: When `live_parameters` returns `None` after reporting `scope.published_invalid`, do not append `preflight.plan` / `a successful live plan is required`, or make that second error name the earlier scope failure. Observed stderr prints the correct scope error first, then `preflight.plan` (`moriarty/evidence/probes/execute-dry-run-invalid-published-file/stderr`, sha256 `8ee9ba1e40a5edc8aa0766426046239e6030f5bf238c1e93a6adcfd7a8b54430`). Source returns `PLAN` at `repo:crates/taskalisk/src/preflight.rs#L292-L293@3f120aa01839b50c6521d96328e35a1f3f8dc33e`.
- Audience: Operator of dry-run. The first error already names the published file. A reader who treats the last error as the cause can miss it.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: Dry-run with an invalid published file ends with the scope diagnosis, not a bare plan-required error.
- Validation: PROPOSED

#### W-R-11 Stop the doctor `profile.D3` remedy from naming flags that live doctor rejects

- Finding IDs: F-1 related; doctor flag behaviour H-C-8, M-A-37
- Type: DOC
- Concrete edit: In `docs/topics/findings/README.md` `profile.D3` "To fix", keep publish or update `.taskalisk/scope.toml` on the default branch. Say that `--trust-repo` and `--trust-owner` widen a command that accepts those flags, such as `plan`. Do not tell a doctor reader to pass those flags on the doctor run. Observed D3 text: `repo:docs/topics/findings/README.md#L559-L561@3f120aa01839b50c6521d96328e35a1f3f8dc33e`. RFC-0020 still says doctor rejects the plan-style flags.
- Audience: Operator or agent who runs doctor, receives `profile.D3`, and follows the findings README. Wrong action: rerun `doctor --trust-repo OWNER/NAME` and get `startup.arguments_invalid` (`moriarty/evidence/probes/doctor-still-rejects-plan-style-trust-repo/result.json`). The first D3 clause, publish the file, still works, so this is not a required merge repair by itself.
- Rationale: Issue 576 lists findings remedies. The updated D3 text names a grant that live doctor does not accept.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none. W-R-1 still owes the grant on the live finding.
- Acceptance check: The D3 "To fix" text names the published-file grant and does not instruct a doctor run to pass `--trust-repo` or `--trust-owner`.
- Validation: PROPOSED

## Repair order

| Order | ID | Findings | Disposition | Why this place |
| --- | --- | --- | --- | --- |
| 1 | W-R-1 | F-1 | REQUIRED_REPAIR | R-010 MUST; doctor finding has no grant and no stderr remedy |
| 2 | W-R-2 | F-2 | REQUIRED_REPAIR | Preview names the wrong recovery |
| 3 | W-R-3 | F-3 | REQUIRED_REPAIR | R-012 MUST on a successful preview run |
| 4 | W-R-4 | F-6 | REQUIRED_REPAIR | Acceptance bar: untested security control is not implemented |
| 5 | W-R-5 | F-7 | FOLLOW_UP | Pre-merge branch reader; post-merge README and file ship together |
| 6 | W-R-6 | F-8, F-11 | FOLLOW_UP | RFC leftovers; binding C2 and C6 are clearer |
| 7 | W-R-7 | F-9 | FOLLOW_UP | Receipts carried R-008 fields; output page omits them |
| 8 | W-R-8 | F-10 | FOLLOW_UP | Doctrine summary; C2 is binding |
| 9 | W-R-9 | F-4 | FOLLOW_UP | Directory meaning of R-012 unsettled; authority held |
| 10 | W-R-10 | F-5 | FOLLOW_UP | First dry-run error is already specific |
| 11 | W-R-11 | F-1 related | FOLLOW_UP | D3 page names flags live doctor rejects; publish-file clause still works |

_Table 2. Proposed repairs in decision order. None of these proposals is validated or applied._

No CHANGELOG or PR_BODY repair is required for the current body. The pull request already leaves the post-merge live plan unchecked and discloses the FAQ wait. If the required repairs land, the pull request Changelog section needs a matching `Fixed` or `Added` line; that is part of landing those repairs, not a separate current-body defect. No required DOC repair is proposed. W-R-5, W-R-6, W-R-7, W-R-8, and W-R-11 are DOC follow-ups.

## Probe triage

Every material probe from Holmes and Moriarty gets a destination. A proposed destination is not a maintained or validated test. Faulty probes are archived with their corrections. Check of all four destinations: PROMOTE is unused because no existing maintained test already expresses the missing contracts; MINIMIZE_THEN_PROMOTE is used for contract witnesses; RETAIN_IN_SPECIALIZED_SUITE is used only where the fake-`gh` mutation is a dedicated fail-closed case; ARCHIVE is used for investigative evidence, oracle weakness, failed setup, and passing controls that the suite already covers.

| ID | Originating attempt / artifacts | Intended contract | Disposition | Rationale | Proposed suite / budget | Linked repairs | Validation and remaining work |
| --- | --- | --- | --- | --- | --- | --- | --- |
| W-P-1 | H-A-11; `holmes/evidence/probes/missing-scope-*.jsonl`; doctor missing-scope stdout | R-010 | MINIMIZE_THEN_PROMOTE | Finding lines omit the grant. Plan stderr is a separate remedy. | Offline plan and doctor tests in `published_scope.rs`; one missing-file fixture | W-R-1 | PROPOSED. Assert reference and grant on the finding, not only on stderr. |
| W-P-2 | H-A-8, M-A-28; preview invalid stderr | R-003 recovery identity | MINIMIZE_THEN_PROMOTE | Wrong error code and problem. Fail-closed exit held. | Preview test beside published-scope suite | W-R-2, W-R-4 | PROPOSED |
| W-P-3 | H-A-8, M-A-32; preview ignore receipt | R-012 | MINIMIZE_THEN_PROMOTE | Successful preview omitted the ignore report. Authority held. | Preview test with checkout copy | W-R-3, W-R-4 | PROPOSED |
| W-P-4 | H-A-7, M-A-22 to M-A-26, M-A-39 | R-006 | MINIMIZE_THEN_PROMOTE | Wiring logs are too large and fixture-specific. Extract one admission and one invalid-file case per command. | Maintained tests for edit, parked, views, audit, preview, dry-run | W-R-4 | PROPOSED. Dry-run needs operator settings. Audit fake `gh` was incomplete for later lifecycle reads. |
| W-P-5 | H-A-10, M-A-14 | R-003 truncated or missing tree is not absence | MINIMIZE_THEN_PROMOTE | Maintained tests cover invalid file, symlink, directory, submodule, oversized, non-UTF-8. Truncated tree and git/trees 404 were probe mutations. | Same published-scope suite; keep the patched fake `gh` local to those tests | none required for merge if R-003 plan tests already fail closed on invalid files; still worth promoting | PROPOSED |
| W-P-6 | H-A-5, M-A-30; golden receipt and capture | R-008 digest equals parsed bytes | MINIMIZE_THEN_PROMOTE | Maintained tests assert commit and the substring `published`, not the digest. Executed receipts carried the digest. | Strengthen the existing golden receipt assertion | W-R-7 is documentation only | PROPOSED. Does not by itself block if R-008 execution holds. |
| W-P-7 | H-A-6 named doctor; M-A-21 | R-012 directory | ARCHIVE pending W-R-9 | Authority held. Whether R-012 inspects cwd or the named checkout is unsettled. | After the contract sentence, a named-`--repo` test if the home checkout must be reported | W-R-9 | PROPOSED archive until the directory is defined |
| W-P-8 | M-A-40 dry-run invalid file | fail-closed dry-run; noisy second error | ARCHIVE | First error is the correct scope diagnosis. Second error is F-5 FOLLOW_UP. | Optional dry-run assertion after W-R-10 | W-R-10 | Investigative evidence |
| W-P-9 | H-A-9 fake `gh` blob SHA ignore | R-001 oracle | ARCHIVE | Product requested the tree SHA. Fake returned published text for any blob SHA. Not a product finding. | Strengthen fake `gh` if later tests need SHA binding | none | Faulty oracle, archived |
| W-P-10 | H-A-3 first archive workspace run | repository suite | ARCHIVE | Failed setup: no `.git`. Later clone run passed. | none | none | Failed setup, not diagnostic RED |
| W-P-11 | M-A-34 plan named-repo from non-git cwd | named-repo plan | ARCHIVE | Harness CONFIRMED_FINDING was wrong. Exit 2 was `git.command_failed`. Moriarty correction stands. | none | none | Faulty probe, archived with correction |
| W-P-12 | M-A-5 `parser-size-exactly-16kib` | size limit | ARCHIVE | Hash padding made invalid TOML. M-A-13 is the replacement observation. | none | none | Faulty oracle, archived |
| W-P-13 | M-A-20 doctor ignore from checkout | R-012 | ARCHIVE | Doctor from checkout reported ignore. Harness `other_lib_in_log=False` used the wrong search string. | Existing doctor agreement test is enough unless W-R-4 expands doctor | none | Faulty search archived; product observation held |
| W-P-14 | H-A-1, H-A-4, M-A-44, M-A-45 maintained suites | parser and plan/doctor admission | ARCHIVE | These runs confirm the existing tests. They are not new probes to graduate. | Keep `published_scope` tests | W-R-4 extends them | Already maintained. Mutation calibration not done. |
| W-P-15 | H-A-12, M-A-48 live plan of this repository | issue 576 definition of done | ARCHIVE | Packet forbids live planning. Outcome NOT_ATTEMPTED. `main` lacked the file at inquiry metadata reads. | Post-merge live plan remains a later step | none | Not a regression test for this head |
| W-P-16 | Passing authority and parser probes M-A-1 to M-A-4, M-A-6 to M-A-16 except the faulty M-A-5, M-A-17 to M-A-19, M-A-27, M-A-29, M-A-31, M-A-33, M-A-35, M-A-36, M-A-37, M-A-41, M-A-42, M-A-46, M-A-47, H-A-2 | R-001, R-002, R-003, R-004, R-005, R-007, R-009, R-014, doctor flags, FAQ wait | ARCHIVE | Investigative corroboration of maintained or probed contracts. Promote only if a later gap appears. M-A-37 is the doctor flag control used by W-R-1 and W-R-11. | none now | W-R-11 | Finite fixtures; fake `gh` is not live GitHub |
| W-P-17 | M-A-43 operator settings `repositories` key | R-013 not shipped | ARCHIVE | Extra key made settings invalid. Shows the key is not an admitted grant. | none | none | Passing control |
| W-P-18 | M-A-38 out-of-scope remedy | R-010 | ARCHIVE | Oracle used plan stderr. The finding lines on that run still omit the grant. Faulty relative to R-010. | none; W-P-1 is the finding-line witness | W-R-1 | Faulty oracle, archived with correction |

_Table 3. Probe destinations. Passing controls stay archived unless a repair needs a new maintained assertion._

RETAIN_IN_SPECIALIZED_SUITE was considered for truncated-tree and fake-`gh` mutations. Those cases belong in the ordinary published-scope suite if promoted, because they are fail-closed parser and fetch contracts, not a separate compatibility or performance suite.

## Limits

- This recall did not re-execute probes.
- Live GitHub planning of this repository remains unobserved.
- FAQ files outside this head and `main` remain excluded.
- F-4's contract reading remains unsettled.
- Proposed test destinations are not validated tests.
- This paper does not decide READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.

## Freeze of this recall paper

First deposition remains `$TMPDIR/…` at sha256 `dc25802f2201fc37c12751092bb1496e3b1e1e2f027f97c897f483922314f32a`. This recall paper is `$TMPDIR/…`.
