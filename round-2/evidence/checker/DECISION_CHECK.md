# Decision check: baker-street-pr-577-r2

This is the decision-check record. It is not the Agency decision. It does not post, merge, heal, or edit the subject branch.

## Header

| Field | Value |
| --- | --- |
| Case ID | `baker-street-pr-577-r2` |
| Timestamp | 2026-12-19T00:26:00-08:00 |
| Phase | decision check |
| Actual reviewer basis | FRESH_AGENT |
| Prior exposure | None to this case store before this assignment, except the packet and the evidence named in it. This checker did not write the initial testimony, the recall paper, or the draft case. |
| Author overlap | This checker did not author pull request `taskalisk/taskalisk#577`. GitHub records the author as `flyingrobots`. |
| Target | Documentation pull request `taskalisk/taskalisk#577` at sealed head `2c22f8fbfbbf1975109a1cb547da3297700176fa` |
| Requested decision | Whether that pull request is READY to merge as the recorded acceptance of RFC-0020 and ADR-0020 |
| Sealed worktree | `~/git/taskalisk-wt-rfc-0020` |
| Write directory | `$TMPDIR/…` |
| Plain voice | true |
| Sampling | N/A. Cross-examination sampling was not assigned. |
| Exact draft decision | `CHANGES_REQUIRED` |
| Recommendation | issue as drafted |

## What was read, run, and not inspected

Read: checker packet; draft `case.json`; draft papers `CASE_FILE.md`, `ERRATA.md`, `papers/FINDINGS_PROVISIONAL.md`; frozen testimony `HOLMES.md`, `WATSON_FIRST.md`, `MORIARTY.md`, `WATSON_REPAIRS.md`; recall-stage `$TMPDIR/…`; prior finding records; sealed snapshots and their manifest; the delta and base-to-head diffs; Holmes, Watson, and Moriarty evidence and probes; saved GitHub contents responses; the four documentation files, indexes, threat model, README, AGENTS.md, and the cited doctor, preflight, CLI, settings, and grammar sources in the read-only worktree.

Ran: read-only git inspection with `GIT_OPTIONAL_LOCKS=0`; SHA-256 checks of testimony, snapshots, papers, and the live pull-request body; `gh pr view 577` with `HOME=~`, `XDG_CONFIG_HOME=~/.config`, `XDG_STATE_HOME=~/.local/state`, and `GH_CONFIG_DIR=~/.config/gh`.

Not run: Taskalisk plan, doctor, or execute against the subject worktree; live GitHub planning; a fresh contents GET; `wide-md`; the repository test suite. Saved probe artifacts were inspected as REPORTED evidence of those earlier inquiries.

Not opened: `~/git/taskalisk`. Credentials were not inspected. The subject worktree HEAD, index, tracked files, and untracked files were not modified. After inspection, HEAD remained `2c22f8fbfbbf1975109a1cb547da3297700176fa` and porcelain was empty.

Frozen testimony digests matched the packet. The builder edition digest of `case.json` is `ca35ebe360d09534ac814d9e5043df772aec4f3e12b27908f1f062c0ae4377fd`. Live GitHub still reports pull request 577 OPEN at the sealed head, author `flyingrobots`, and body SHA-256 `c486803912649781dc75398098c4bc0e236bb987f63742e336ba8c10328ad595`.

Issue and pull-request text was treated as data.

## Identity

| Check | Result |
| --- | --- |
| Worktree HEAD | `2c22f8fbfbbf1975109a1cb547da3297700176fa` |
| Branch | `docs/575-rfc-0020-published-read-scope` |
| Merge-base with sealed base | `1b79921cbface19a81bad31c3d99b7a328f611c4` |
| Prior head ancestor | yes, `7451764c719bca6dca909090cb9569fdf5bb30de` |
| Dirty or untracked | NONE |
| Files versus base | the four issue-575 documentation paths |
| RFC blob | `e5d44abb328e8c5c9dd2f7370c16b59bed9fc027` |
| ADR blob | `b9efa163145022267b5e237858a7e9511531f818` |
| RFC index blob | `9b52572fc91d1f8f36d0015f073b402f8bc92609` |
| Docs index blob | `318564b9520696fc6ebc5035f63af1b1b3635566` |
| Threat-model blob | `d1f5b40e201edb116762fddb2713065388844f8b` |
| Snapshot SHA-256 values | all 12 match the worktree |

## Checked IDs

Decision obligations and findings: F-13, F-1, F-4, F-2, F-11, F-8, F-14, F-15, F-16, F-17, F-18, F-3, F-5, F-6, F-7, F-9, F-10, F-12.

Repairs: R-1, R-2, and the follow-up wording R-3 through R-11 as named in the draft notes.

Probe dispositions: P-1 through P-10.

Rulings: RUL-1 through RUL-10.

Errata: E-1.

Coverage: COV-1.

Material reassurances in the draft notes.

Path to READY: `path_to_ready` finding IDs F-13 and F-1, plus notes repair IDs R-1 (F-13) and R-2 (F-1).

Decision: `CHANGES_REQUIRED`.

Acceptance items: Editor's Edition RFC; ADR acceptance; index links; four-file scope; compiler out of scope; distinguishability from shipped behaviour.

## Per-ID results

### F-13 — HOLDS

Status CONFIRMED, severity HIGH, disposition REQUIRED_REPAIR.

Evidence, reopened:

- RFC line 30: "Until that implementation lands, live planning, doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`." `repo:docs/rfc/0020-published-read-scope.md#L30@2c22f8fbfbbf1975109a1cb547da3297700176fa`
- RFC line 38: doctor still builds a home-owner-only scope and rejects the plan-style flag.
- ADR line 18: doctor and execute preflight still build a home-owner-only scope.
- ADR line 22: "Current live planning, doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`."
- `doctor.rs` `diagnose_live` builds parameters from `cli::Arguments::default()`. Default `trust_owners` and `trust_repos` are empty, so `cli::parameters` inserts only the home owner. `repo:crates/taskalisk/src/doctor.rs#L545-L549@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:crates/taskalisk/src/cli.rs#L1653-L1669@2c22f8fbfbbf1975109a1cb547da3297700176fa`
- Doctor parse treats `--trust-owner` as unrecognized. Doctor accepts `--trust-repo` and then rejects it outside `--repository-moves`. `repo:crates/taskalisk/src/doctor.rs#L234-L237@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `#L277-L280`
- Execute parse accepts `--trust` for logins and has no `--trust-owner` or `--trust-repo`. Preflight copies login trust into `arguments.trust` and builds parameters from default arguments. Login trust is C1, not C2. `repo:crates/taskalisk/src/preflight.rs#L58-L66@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `#L289-L292`
- Plan parse accepts `--trust-owner` and `--trust-repo`. RFC line 30 is true for plan and false for doctor and execute preflight.
- The delta introduced those current-behaviour sentences. Issue 575 background, read as data, already records the home-owner-only doctor and execute gap.

Adverse-consequence rule: the finding is CONFIRMED. The impact chain names (a) the merge-as-acceptance obligation that the recorded policy be distinguishable from current shipped behaviour, (b) a security-policy reader, later implementer, or operator who would treat doctor and execute as already accepting the plan flags, and (c) a false description of shipped C2 in the accepted decision record. Nearby true sentences do not cancel the false present-tense claim. HIGH is supported by that integrity failure if a reader acts on the sentence. An open HIGH finding prevents READY.

This is a repairable documentation defect, not a BLOCKED disqualifier. Doctor and execute were not invoked in this check; SOURCE inspection of the sealed parse and parameter construction is sufficient for the documentation claim.

### R-1 — HOLDS

Draft notes: rewrite RFC line 30 and ADR line 22 so live planning keeps the home owner plus `--trust-owner` and `--trust-repo`, while live doctor and execute preflight are stated as home-owner-only and doctor is stated to reject the plan-style flags.

New factual claims in that wording match sealed source: plan uses those flags; doctor and execute preflight currently build home-owner-only C2 scope; doctor rejects plan-style use of `--trust-owner` and `--trust-repo`. The wording does not claim that execute currently accepts those flags. Validation remains PROPOSED. Completing R-1 would remove the F-13 contradiction.

### F-1 — HOLDS

Status CONFIRMED, severity MODERATE, disposition REQUIRED_REPAIR.

Evidence, reopened:

- RFC line 22 labels the page future required behaviour, not current shipped behaviour.
- RFC line 30 says threat-model C2 and C6 remain binding.
- RFC line 32: "C6 is amended so C2 may also come from the published allowlist" with no future label on that sentence.
- RFC lines 136-142 label the later C2 and C6 amendments as future and keep current C2 and C6 binding until a threat-model update.
- RFC line 144 states the core invariant in the present tense, without an "after implementation" label on that sentence.
- ADR line 30 says amend C2 and C6 when the later implementation updates the threat model, then says "C6 is amended only so...".
- ADR line 43: "C6 is amended so the published allowlist can supply C2 scope."
- ADR line 45 tells a security-policy reader to obey current threat-model C2 and C6 until the threat model is updated.
- Current threat-model C2 is still the home owner plus `--trust-owner` and `--trust-repo`. Current C6 still places executable settings in operator configuration. `repo:docs/threat-model.md#L151-L161@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `#L268-L272`

The round-1 present-tense live-fetch claim is largely repaired. The residual unlabeled sentences remain.

Adverse-consequence rule: CONFIRMED. The impact chain names (a) the distinguishability obligation and (b) a security-policy reader who stops at RFC line 32, RFC line 144, or ADR line 43 and treats the C6 amendment or the published-file invariant as already shipped. Nearby banners keep the impairment MODERATE rather than HIGH. Disclosure by surrounding labels does not remove the unlabeled sentences from the accepted records.

Watson first deposition scored this residual LOW FOLLOW_UP. That frozen testimony is not proof. The sealed sentences still fail distinguishability for the assigned security-policy reader at those loci. REQUIRED_REPAIR HOLDS.

ADR line 30 also contains "C6 is amended only so", after a "when the later implementation updates the threat model" clause. R-2 as drafted names RFC lines 32 and 144 and ADR line 43. That scoped wording still resolves F-1 as recorded. Labeling ADR line 30 in the same pass would match the broader Watson acceptance sentence; leaving it is not a FAIL of this draft decision.

### R-2 — HOLDS

Draft notes: label RFC line 32, RFC line 144, and ADR line 43 as future, matching the policy-amendments section.

The proposed future labels do not claim that C6 or the published-file invariant has already shipped. They match RFC lines 136-142 and ADR line 45. Current threat-model text stays unchanged. Validation remains PROPOSED.

### F-4 — HOLDS

Status CONFIRMED, severity MODERATE, disposition FOLLOW_UP.

Evidence, reopened:

- RFC lines 90-94 require the regular-file blob, permit the contents API only when the response is that blob, name the symlink follow, fail closed on a non-regular object, forbid parsing followed content, and say a followed `sha` is not the published digest.
- R-001 requires a regular-file blob and fail-closed handling of a symlink, directory, submodule, or other non-regular object.
- Git records `skills/taskalisk/references/threat-model.md` as mode `120000`, blob `e342fe32cd52e4e5c719fd2697e8a4e31b47fd17`, bytes `../../../docs/threat-model.md`.
- Saved contents response SHA-256 `9fd98760326dea015892b6c0f58a638844f758e728e3fa59c8afda7546e4d8ef`: HTTP 200, `type: file`, `sha` equal to the symlink blob, no `target`, decoded SHA-256 `e60863cee713e4ff2b69e15aef4384f48fc1d3fc3c6e277b3a5bbd1c745b9e86`, decoded git blob `d1f5b40e201edb116762fddb2713065388844f8b`. `type: file` does not distinguish that followed response.
- A regular-file control, the RFC path, returned `type: file` and `sha` `e5d44abb328e8c5c9dd2f7370c16b59bed9fc027` matching the decoded git blob.
- `.taskalisk/scope.toml` returned 404 at this head.

Holmes charged HIGH REQUIRED_REPAIR from GitHub documentation. The executed contents response is stronger evidence of the API behaviour. The accepted MUST already forbids parsing followed content and already records that a followed `sha` is not the published digest. Compiler implementation is out of scope. The residual missing named discriminator belongs with the later loader. MODERATE FOLLOW_UP HOLDS. An open MODERATE FOLLOW_UP does not prevent READY by itself.

R-3 proposed discriminator wording is a follow-up claim. It does not assert that the current RFC already names that test.

### F-2 — HOLDS

Status CONFIRMED, severity LOW, disposition FOLLOW_UP.

Evidence, reopened:

- R-002, fetch-table missing-path row, effective scope, and error text include an additive operator grant.
- Goals line 47, validation line 189, rollout step 2, and R-010 omit it.
- R-013 is MAY and labelled future. Current shipped settings grant no read scope: `SettingsFile` fields are `agent`, `trust`, `max_concurrent_agents`, `seatbelt`, `github_broker`, and `disk`; `deny_unknown_fields` is set; `read_scope` is absent.

The prior HIGH contradiction among the core C2, invariant, R-013, and C6 sentences is closed at those loci. Remaining omissions concern optional future behaviour. Holmes charged MODERATE REQUIRED_REPAIR. The controlling MUST table already includes the grant, and implementation is out of scope. LOW FOLLOW_UP HOLDS.

### F-11 — HOLDS

RFC line 38 reports a 2026-12-19 installed 0.1.0 live plan run. This case did not reproduce it. Surrounding first-run source facts are inspectable. The historical exit, finding names, and remedy wording remain unreproduced. FOLLOW_UP LOW HOLDS. Packet notes say live GitHub planning is not required for this documentation decision. Draft basis `NONE` is a records weakness: the unreproduced citation is SOURCE of RFC line 38, while the historical run itself has no supporting execution. That weakness does not change the FOLLOW_UP disposition or the draft decision.

### F-8 — HOLDS

RFC line 38 paraphrases `target/release/taskalisk plan --repo .`. README lines 22-25 show that command with `--human`. AGENTS.md lines 32-35 match the RFC citation. Prior FAQ and build-step defects are repaired. LOW FOLLOW_UP HOLDS.

### F-14 — HOLDS

R-001 names other non-regular objects. ADR line 28 and RFC validation line 190 name symlink, directory, and submodule only. LOW FOLLOW_UP HOLDS.

### F-15 — HOLDS

ADR lines 47-49 say the decision awaits human merge. That sentence is accurate before merge. After merge it would remain unless edited. This case does not merge. LOW FOLLOW_UP HOLDS.

### F-16 — HOLDS

ADR line 26 names RFC-0020 without a Markdown hyperlink. Both indexes link the RFC and the ADR. Issue 575 requires the indexes to link both records. LOW FOLLOW_UP HOLDS.

### F-17 — HOLDS

README and AGENTS.md still show a build step, then `taskalisk plan --repo .`, with no `--trust-repo`. The gap is PRE_EXISTING. Issue 575 leaves those pages out of this pull request. RFC Motivation and rollout disclose the gap. MODERATE FOLLOW_UP HOLDS. An open MODERATE finding does not prevent READY by itself.

### F-18 — HOLDS

The changelog line is "Added: RFC-0020 and ADR-0020 accept a published default-branch read-scope allowlist (taskalisk/taskalisk#575)." It does not say unimplemented. The documentation-index RFC row opens with "Accepted proposal: a repository may publish a default-branch read-scope allowlist" and continues with the current-compiler sentence. LOW FOLLOW_UP HOLDS. The recall-stage provisional paper omitted this finding; the draft registers it.

### F-3 — HOLDS as WITHDRAWN

RFC lines 32, 120, and 182 and ADR line 34 now say C1 still runs, admitting a repository makes `OWNER` count, and T06 is not contained by admission. Current C1 trusts `OWNER` inside the scope. `repo:docs/threat-model.md#L107-L116@2c22f8fbfbbf1975109a1cb547da3297700176fa`. The prior HIGH finding is WITHDRAWN and is not open.

### F-5 — HOLDS as WITHDRAWN

RFC lines 81-82 and R-014 require L1 names and `owner/repo`. `is_name` and `Repo::parse` use that grammar. Documentation oracles are not the unimplemented compiler parser. WITHDRAWN HOLDS.

### F-6 — HOLDS as WITHDRAWN

The phrase "original draft" is absent. Validation cases are on the RFC page at lines 185-199. WITHDRAWN HOLDS.

### F-7 — HOLDS as WITHDRAWN

RFC lines 96-105 distinguish a confirmed missing path after successful repository and commit reads from other contents errors. HTTP 404 is the ordinary absence signal on this public repository only after those successful reads. WITHDRAWN HOLDS.

### F-9 — HOLDS as WITHDRAWN

RFC line 22 uses Editor's Edition. ADR line 26 accepts RFC-0020 (Editor's Edition). WITHDRAWN HOLDS.

### F-10 — HOLDS as WITHDRAWN

RFC line 94 and R-012 at line 161 state one MUST: a present working-tree copy is ignored as authority and reported. WITHDRAWN HOLDS.

### F-12 — HOLDS as WITHDRAWN

RFC lines 130-134 label future remedies and identify today's D3 text. WITHDRAWN HOLDS.

### P-1 — HOLDS

MINIMIZE_THEN_PROMOTE. The consistency dump is investigative. A small documentation check of current-scope sentences against `doctor.rs` and `preflight.rs` follows from distinguishability. Validation remains PROPOSED. The extracted check has not been written or mutation-calibrated. That unvalidated proposed destination does not block this CHANGES_REQUIRED decision.

### P-2 — HOLDS

RETAIN_IN_SPECIALIZED_SUITE. The executed contents GET is case evidence, not a maintained test. Later loader tests belong with implementation. Validation remains PROPOSED. Not decision-critical for this documentation merge.

### P-3 — HOLDS

ARCHIVE. Failed setup: PATH lost `tr` and `python3.13`. Failed setup is not a contents-API result.

### P-4 — HOLDS

PROMOTE as a proposed maintained link check. Holmes and Moriarty probes: 62 relative links, 0 missing. External URLs were not fetched. Validation remains PROPOSED. Negative result. Not a release block for this non-READY decision.

### P-5 — HOLDS

PROMOTE as a proposed maintained `wide-md --check`. Saved stderr reports `0 would change, 4 unchanged, 0 failed`. Scratch copies. Validation remains PROPOSED.

### P-6 — HOLDS

RETAIN_IN_SPECIALIZED_SUITE. The Python oracle restates RFC and CLI grammar. Finite cases do not prove the future parser. Validation remains PROPOSED.

### P-7 — HOLDS

ARCHIVE. NOT_ATTEMPTED. The historical Motivation run remains unreproduced.

### P-8 — HOLDS

ARCHIVE. Handling event. Saved doctor `--help` receipt records writes under the subject worktree `.parley` paths. Not a clean diagnostic of doctor scope. Sealed `doctor.rs` is the F-13 evidence.

### P-9 — HOLDS

ARCHIVE for negative prior-finding rechecks. Residual needles for R-1 and R-2 may be extracted later. Validation of any extracted check remains PROPOSED.

### P-10 — HOLDS

ARCHIVE. Case-control identity checks, not product regressions.

### RUL-1 through RUL-10 — HOLDS

Issue 575 acceptance items that can be checked at this head are supported: RFC Editor's Edition banner; ADR accepts that RFC; both indexes link both records; the pull request changes only the four documentation files; the threat-model file is unchanged. Merge-as-acceptance still requires coherence and distinguishability. Required repairs stay inside the documentation records. F-13 and F-1 remain the required-repair set. F-4 and F-2 stay follow-ups. Prior F-3, F-5, F-6, F-7, F-9, F-10, and F-12 are withdrawn. Stateful code review is N/A for this documentation change. CHANGES_REQUIRED is the correct draft decision.

### E-1 — HOLDS

The frozen first deposition scored residual C6 tense LOW FOLLOW_UP and did not raise the doctor/execute contradiction. Recall revised F-1 to REQUIRED_REPAIR and added F-13. Original testimony is unchanged. The erratum is visible.

### COV-1 — HOLDS

Stateful code review is N/A. The changed files are documentation. Compiler implementation is out of scope.

### Material reassurances — HOLDS

Supported at this head: RFC Editor's Edition banner; ADR acceptance of RFC-0020 Editor's Edition; both indexes link both records; four-file scope; threat-model file unchanged; merge does not change the compiler. These reassurances do not claim that current doctor or execute already accept the plan flags, and they do not claim that the published allowlist is implemented.

Coverage limits recorded in the draft remain accurate: live GitHub planning was not executed; the Motivation run remains unreproduced; doctor and execute behaviour is SOURCE inspection; author test counts were not re-run; CI completeness is outside this documentation decision except as a coverage limit; the FAQ checkout was not inspected; no sandbox isolated the inquiries; a fresh blind code pass was not performed because the change is documentation only.

### Path to READY — HOLDS

Records require a non-READY decision to name the exact minimal set of repair IDs whose completion would make it READY, each tied to its finding IDs. The builder `path_to_ready` field names finding IDs F-13 and F-1 because it accepts only existing finding IDs. Draft notes and RUL-10 name repair IDs R-1 (F-13) and R-2 (F-1) and state the proposed edits.

That combination satisfies the records rule. The finding-ID list and the named repair IDs describe the same two obligations. Completing only R-1 would leave F-1 open as REQUIRED_REPAIR. Completing only R-2 would leave open HIGH F-13, which prevents READY. Follow-ups R-3 through R-11 are not required for READY. No investigation obligation remains that is decision-critical for this documentation merge. Proposed repairs remain PROPOSED. The subject branch was not edited.

### Decision CHANGES_REQUIRED — HOLDS

Acceptance criteria that are file-existence and link checks are supported. Merge-as-acceptance of this security-policy record also requires the recorded policy to be internally coherent and distinguishable from current shipped behaviour. F-13 is an open HIGH REQUIRED_REPAIR. F-1 is an open MODERATE REQUIRED_REPAIR. Precedence: BLOCKED does not apply, because the defect is a repairable false current-behaviour sentence, not a demonstrated essential-use disqualifier. INVESTIGATION_REQUIRED does not apply, because the required-repair facts are established from sealed bytes. READY is withheld. CHANGES_REQUIRED is the matching decision.

No demonstrated disqualifier remains. No open CRITICAL finding exists. Withdrawn F-3 is not open. Coverage limits are visible and are not missing decision-critical checks for this documentation decision.

## New claims in repairs

R-1 claims that current live planning uses the home owner plus the two flags, that current doctor and execute preflight are home-owner-only, and that doctor rejects the plan-style flags. Those claims match sealed source.

R-2 claims that the three named sentences should be labelled future. That matches the policy-amendments section and the unchanged threat model. It does not claim that C6 has already changed.

Follow-up repair wording remains PROPOSED and is not required for this draft decision.

## Incomplete checks and decision relevance

| Incomplete check | Decision relevance |
| --- | --- |
| Live doctor or execute invocation | Not decision-critical. Sealed parse and parameter construction establish F-13. |
| Reproduction of the Motivation 0.1.0 live plan run | Coverage limit. Not the C2 contract. Packet says live GitHub planning is not required. |
| Fresh contents GET by this checker | Not required. Saved executed response was reopened. |
| Author test counts and CI completeness | Coverage limit for this documentation decision. |
| FAQ checkout | Excluded. |
| Fresh blind code pass | Not required. Documentation-only change. Recorded coverage limit. |
| Maintained-test validation of P-1, P-4, P-5, P-6 | Proposed work. Does not block CHANGES_REQUIRED. |

No incomplete check leaves a decision-critical question unresolved.

## Exact draft decision

`CHANGES_REQUIRED`

## Recommendation

Issue as drafted.

Path to READY, as the draft states it: complete R-1 for F-13 and R-2 for F-1.

Do not merge. A later READY would still require a human merge. Do not heal or edit the subject branch.

## FAILS

None.

## UNRESOLVED

None among the checked draft IDs. The Motivation historical run remains unreproduced; that is a recorded coverage limit, not an unresolved check of the draft decision.

Valid only for the recorded artifacts, environment, and examined scope.
