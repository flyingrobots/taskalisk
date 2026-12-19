# Decision check: baker-street-pr-577-r3

Recommendation: issue as drafted.

Draft decision checked: READY.

No checked ID is FAILS or UNRESOLVED. Follow-ups remain open and do not withhold this scoped READY. Human merge remains a separate act. This paper does not issue the Agency decision, merge, heal, or implement repairs.

## Reviewer basis

| Field | Value |
| --- | --- |
| Case | baker-street-pr-577-r3 |
| Phase | decision check |
| Voice | plain |
| Timestamp | 2026-12-19T00:50:00-08:00 |
| Actual reviewer basis | FRESH_AGENT |
| Packet reviewer_basis | FRESH_AGENT |
| Prior exposure | This context did not author the pull request, the repairs, the investigator testimony, or the draft case. Before this check I had not read round-3 investigator papers. At the start of this check I read workspace memory topic `taskalisk-published-read-scope.md`, which restates RFC-0020 rules and the round-2 doctor/execute split. I also read `taskalisk-design-review.md` and `taskalisk-faq.md`. Those notes were treated as prior knowledge, not as current conclusions. Every material claim below was reopened against sealed bytes or case artifacts. |
| Author overlap | None. Pull request author is flyingrobots. This checker did not write the subject branch. |
| Subject worktree | `~/git/taskalisk-wt-rfc-0020` |
| HEAD at start and end of this check | `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` |
| Porcelain at start and end | empty |
| FAQ checkout | `~/git/taskalisk` was not opened |
| Writes | `$TMPDIR/…` only |
| Frozen testimony and `case.json` | not edited |
| Sampling | not assigned; not performed |
| Cross-examination | not assigned |

_Table 1. Checker identity, exposure, and seal._

Packet SHA-256 matched `7c46e4460ba26f4328c301136f94834f76a8e6df0a3d4e3e95ffab53c625c9a4`. Draft `case.json` SHA-256 matched `e3b5e8386447a6184acb4c9fb88495d8da0813daeef18e7a8fe14f71d2d1babd`. Frozen testimony digests matched the assignment. Papers edition digest `c3c91bb47f1b5b0eb894d343f1d1226c679350ae5dde002202131d73c0654ab4` matched the canonical JSON of both the root `case.json` and the versioned edition. Root `case.json` and the versioned edition are the same JSON object; their file bytes differ by formatting only.

Issue, pull request, and comment text were treated as data.

## What this check reopened

SOURCE inspection by this checker:

- Sealed RFC, ADR, RFC index, and documentation index at HEAD `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Delta `2c22f8fb` to `1a8cea36`
- `doctor.rs`, `preflight.rs`, `cli.rs`, `settings.rs`, `reference.rs`
- Threat-model C1, C2, and C6
- `README.md` and `AGENTS.md` first-run commands
- Prior finding record `r2-findings.json`
- Issue 575 snapshot and pull request 577 snapshot

EXECUTED by this checker:

- Read-only Git identity, blob, ancestor, name-only, symlink-mode, and absence checks against the sealed worktree
- Snapshot-to-worktree byte comparison for the four documentation files and `docs/threat-model.md`
- Live `gh pr view 577` with `HOME=~`, `XDG_CONFIG_HOME=~/.config`, `XDG_STATE_HOME=~/.local/state`, and `GH_CONFIG_DIR=~/.config/gh`

REPORTED, reopened as artifacts, not re-executed by this checker:

- Holmes contents-API GET, installed `0.1.0` CLI usage probes, and `wide-md --check`
- Moriarty `inspect_docs.json` and `wide-md --check`

NOT_ATTEMPTED by this checker:

- Live GitHub `taskalisk plan`
- `git merge-tree` against pull request 543
- Author Python unittest claim
- Maintained-test mutation calibration

Live pull request head remained `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`. Live body SHA-256 after stripping the trailing newline added by `gh --jq` matched `9bdfab4d2b9e9c3e5ec5f2bef6d18b19ca5016d465e98e81c76f15df32f34fc9`. Author remained `flyingrobots`. State remained OPEN.

## Decision obligations

| ID | Obligation | Result | Evidence |
| --- | --- | --- | --- |
| OBL-1 | RFC file is the accepted Editor's Edition of RFC-0020 | HOLDS | `repo:docs/rfc/0020-published-read-scope.md#L1-L22@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` has `status: accepted`, `stage: accepted`, and line 22 Editor's Edition / future required behaviour / not current shipped behaviour. |
| OBL-2 | ADR-0020 records acceptance of that RFC | HOLDS | ADR line 26: `Accept RFC-0020 (Editor's Edition).` Status line 49 still awaits human merge, which is accurate before merge. |
| OBL-3 | RFC index and documentation index link both records | HOLDS | `docs/rfc/README.md` line 33 links the RFC and ADR-0020. `docs/README.md` lines 34-35 link RFC 0020 and ADR 0020. |
| OBL-4 | Compiler implementation is out of scope | HOLDS | Base-to-head name list is exactly the four documentation files. No compiler, doctor, execute, threat-model, or `.taskalisk/scope.toml` path changed. |
| OBL-5 | Issue 575 file scope | HOLDS | Same four paths. Issue text was read as data. |
| OBL-6 | Recorded policy is internally coherent and distinguishable from current shipped behaviour | HOLDS | RFC line 22 and ADR Status say future required behaviour. RFC line 30 and ADR line 22 separate live planning flags from home-owner-only doctor and execute preflight. Threat-model C2 and C6 remain binding and unchanged. Residual index and wording gaps are F-19 and F-20, LOW FOLLOW_UP. |
| OBL-7 | Claimed repair R-1 for prior HIGH F-13 | HOLDS | Delta rewrote RFC line 30 and ADR line 22. Sealed `cli.rs` `parameters` unions home owner with `trust_owners` and `trust_repos`. Live doctor `diagnose_live` calls `cli::parameters(&cli::Arguments::default(), ...)`. Execute preflight copies C1 login trust only, then calls `cli::parameters`. The round-2 combined sentence that doctor and execute already use the planning flags is absent. |
| OBL-8 | Claimed repair R-2 for prior F-1 | HOLDS | RFC line 32, RFC line 144, ADR line 30, and ADR line 43 now carry `After implementation` and/or `(future)`. Moriarty's dedicated unlabeled check returned `[]`. |
| OBL-9 | No open CRITICAL or HIGH finding | HOLDS | Open findings are MODERATE F-4 and F-17, and LOW findings. HIGH F-13 and HIGH F-3 are WITHDRAWN. |
| OBL-10 | No REQUIRED_REPAIR remains | HOLDS | Draft dispositions are WITHDRAWN/ACCEPTED or FOLLOW_UP. No REQUIRED_REPAIR is recorded. |
| OBL-11 | Round 3 permitted above default budget 2 | HOLDS | Header records explicit user authorization for up to 3 more rounds after the default, including this round while F-13 was open on the prior case. `seal-identity.json` records the same authorization. |
| OBL-12 | Delta basis | HOLDS | Prior head `2c22f8fb` is an ancestor. Delta changes only the RFC and the ADR. Review standard remains the recorded acceptance criteria, not a comparison of verdicts. |
| OBL-13 | Stateful code review | HOLDS | COV-1 N/A is supported. The change is documentation. Compiler implementation is out of scope. |
| OBL-14 | Path to READY | HOLDS | Empty path is consistent with READY. Remaining obligations are FOLLOW_UP findings below HIGH. |

## Material reassurances

| ID | Reassurance | Result | Evidence |
| --- | --- | --- | --- |
| REA-1 | Until implementation, live planning still uses the home owner plus `--trust-owner` and `--trust-repo` | HOLDS | RFC line 30; ADR line 22; `cli.rs` lines 112-113, 519, 529, 1653-1668. |
| REA-2 | Live doctor and execute preflight still build a home-owner-only scope | HOLDS | `doctor.rs` lines 545-549; `preflight.rs` lines 289-292. Default arguments add only the home owner to read scope. |
| REA-3 | Current shipped operator settings do not grant read scope | HOLDS | `settings.rs` `SettingsFile` admits agent, trust logins, concurrency, seatbelt, broker, and disk. No read-scope field. `deny_unknown_fields`. |
| REA-4 | Threat-model C2 and C6 remain binding and this pull request does not rewrite them | HOLDS | Threat-model blob `d1f5b40e201edb116762fddb2713065388844f8b` at base and head. C2 is home owner plus the two flags. C6 remains operator-directory executable settings, marked planned. |
| REA-5 | Merging this record does not change the compiler, the threat model, or clone-time planning | HOLDS | File set is documentation only. RFC line 30 and ADR Consequences say the merge does not change live planning. README and AGENTS first-run commands remain unchanged. |
| REA-6 | Working tree and repository `settings.toml` are never published-scope authority | HOLDS | RFC fetch rule and R-004/R-005. No `.taskalisk/scope.toml` at the sealed head. |
| REA-7 | C1 still runs after admission; an OWNER of an admitted repository is trusted under current C1 | HOLDS | RFC lines 32, 120, 181; ADR line 34; threat-model C1 lines 107-116. |
| REA-8 | Indexes still let a reader reach the accepted records | HOLDS | Both indexes link both records. |
| REA-9 | Follow-ups do not by themselves withhold READY | HOLDS | No open finding is CRITICAL or HIGH. Optional follow-ups below HIGH do not prevent scoped READY. |
| REA-10 | Human merge remains required after READY | HOLDS | ADR Status awaits human merge. Draft notes say do not merge. This check does not merge. |
| REA-11 | No audience is told there is nothing left to do | HOLDS | Batched follow-ups remain visible. First-run pages, later loader work, and post-merge Status remain. |

## Findings

Each finding was reopened from cited sealed bytes or case artifacts. WITHDRAWN repairs were confirmed from sealed bytes. FOLLOW_UP findings were judged against the adverse-consequence rule.

Adverse-consequence rule used here: REQUIRED_REPAIR requires CONFIRMED status and an impact chain that names a contract or acceptance-criterion violation, a named audience that would take a wrong action, or a loss of integrity, security, compatibility, or essential intended use. A CONFIRMED finding that fails that rule is FOLLOW_UP by default. Meeting the rule permits REQUIRED_REPAIR; it does not by itself force that disposition. Severity precedence still applies: an open CRITICAL or HIGH finding prevents READY.

### F-13 WITHDRAWN HIGH

Result: HOLDS.

Sealed RFC line 30 and ADR line 22 no longer say current doctor and execute preflight use the home owner plus the two flags. They say live planning keeps those flags, and live doctor and execute preflight build a home-owner-only scope. Sealed source supports that split. The prior HIGH mechanism is absent. Residual unqualified rejection wording is F-20, not a reopening of F-13. Disposition ACCEPTED after WITHDRAWN is the withdrawn-finding rule.

### F-1 WITHDRAWN MODERATE

Result: HOLDS.

The named residual loci now label the C6 amendment and the core invariant as future. The prior unlabeled present-tense mechanism is absent.

### F-4 CONFIRMED MODERATE FOLLOW_UP

Result: HOLDS. Adverse-consequence: MEETS (b) for a later implementer who ignores the MUST.

RFC lines 90-94 still permit the contents API when the response is the regular-file blob, still say the contents API follows an in-repository symlink, and still say followed content is never parsed. R-001 still requires a regular-file blob. This checker reopened `git ls-files -s`: `skills/taskalisk/references/threat-model.md` is mode `120000`, blob `e342fe32cd52e4e5c719fd2697e8a4e31b47fd17`. Holmes `contents-symlink.summary.json` records HTTP success JSON with `type: file`, that same `sha`, size 41441, and decoded SHA-256 `e60863cee713e4ff2b69e15aef4384f48fc1d3fc3c6e277b3a5bbd1c745b9e86`, which matches sealed `docs/threat-model.md`. `type: file` does not distinguish the followed response. The accepted MUST already forbids parsing followed content. Implementation is out of scope. FOLLOW_UP remains justified. Severity MODERATE HOLDS.

### F-2 CONFIRMED LOW FOLLOW_UP

Result: HOLDS. Adverse-consequence: FAILS as a merge-blocking wrong action; remaining gap is future-contract completeness.

RFC line 47, line 189, line 204, and R-010 omit the additive operator grant. R-002, the fetch table line 100, effective scope, and R-013 include it. R-013 is MAY and labelled future. Current settings grant no read scope. Implementation is out of scope. FOLLOW_UP HOLDS.

### F-11 CONFIRMED LOW FOLLOW_UP

Result: HOLDS for status, severity, and disposition. Record note: draft `basis` is `NONE`, which understates SOURCE inspection of RFC line 38.

RFC line 38 still reports a 2026-12-19 installed 0.1.0 live plan that exited 2 with named finding and remedy wording. This case did not reproduce that run. Surrounding first-run source facts are inspectable. The historical execution remains unreproduced. The C2 contract does not depend on that paragraph. Live GitHub planning was not required for this documentation decision. FOLLOW_UP HOLDS. Proposed erratum E-C-1.

### F-8 CONFIRMED LOW FOLLOW_UP

Result: HOLDS. Adverse-consequence: FAILS. Minor citation mismatch.

RFC line 38 cites `target/release/taskalisk plan --repo .`. README lines 22-25 show that command with `--human`. AGENTS.md lines 32-35 match the RFC citation. The first-run failure claim does not depend on `--human`.

### F-14 CONFIRMED LOW FOLLOW_UP

Result: HOLDS. Adverse-consequence: MEETS a bounded implementer omission; FOLLOW_UP remains justified because R-001 and RFC line 92 remain the wider MUST.

ADR line 28 and RFC validation line 190 name symlink, directory, and submodule only. R-001 and the fetch rule also name any other non-regular object.

### F-15 CONFIRMED LOW FOLLOW_UP

Result: HOLDS. Adverse-consequence: FAILS before merge. The Status sentence is accurate while the pull request is open.

ADR lines 47-49 still say accepted as future required behaviour, not implemented, awaiting human merge. This case does not merge. The post-merge stale-status risk remains a follow-up.

### F-16 CONFIRMED LOW FOLLOW_UP

Result: HOLDS. Adverse-consequence: FAILS the merge criterion. Issue 575 requires the indexes to link both records, and they do.

ADR lines 8 and 26 name RFC-0020 without a Markdown hyperlink. Moriarty `inspect_docs.json` records `adr_has_rfc_hyperlink: false`.

### F-17 CONFIRMED MODERATE FOLLOW_UP

Result: HOLDS. Adverse-consequence: MEETS (b) and (c) for an operator who follows only README or AGENTS. FOLLOW_UP remains justified because those pages are outside issue 575's file set, the decision records disclose the gap, and merging this documentation change does not claim to repair clone-time planning.

README and AGENTS still show a build step and `taskalisk plan --repo .` with no `--trust-repo`. RFC line 38 and rollout disclose that a documented first run succeeds only after later work.

### F-18 CONFIRMED LOW FOLLOW_UP

Result: HOLDS. Adverse-consequence: MEETS a bounded short-stop reading. FOLLOW_UP remains justified because the same index row then states current compiler behaviour, and the RFC/ADR banners disclose unimplemented status.

The pull-request changelog line is `Added: RFC-0020 and ADR-0020 accept a published default-branch read-scope allowlist (taskalisk/taskalisk#575).` The documentation-index RFC row opens with `Accepted proposal: a repository may publish a default-branch read-scope allowlist.`

### F-19 CONFIRMED LOW FOLLOW_UP

Result: HOLDS. Adverse-consequence: MEETS (b) for an operator or agent who stops at the documentation-index RFC row.

`docs/README.md` line 34 says `The current compiler still uses the home owner plus CLI flags`. Sealed doctor and execute preflight do not take those flags. RFC line 30 and ADR line 22 now state the true split. The RFC index and the documentation-index ADR row speak of current planning, which matches plan. Severity LOW HOLDS: the accepted decision records carry the doctor and execute distinction, and the index still links those records. This bounded index inaccuracy does not restore F-13 and does not fail merge-as-acceptance distinguishability of the recorded RFC and ADR. FOLLOW_UP HOLDS. R-12 remains a follow-up, not a required repair for this decision.

### F-20 CONFIRMED LOW FOLLOW_UP

Result: HOLDS. Adverse-consequence: MEETS (b) for a reader of the unqualified rejection sentence. FOLLOW_UP HOLDS because the neighbouring home-owner-only sentence still states the live C2 fact, and the residual is argument admission, not a claim that doctor already honours plan C2 flags.

RFC line 30, ADR line 22, and RFC line 38 say doctor rejects the plan-style flags. Sealed `doctor.rs` treats `--trust-owner` as unrecognized, parses `--trust-repo`, and rejects `--trust-repo` unless the mode is `--repository-moves`. With `--repository-moves`, `trusted_repositories` is passed to the repository-moves diagnostic, not into live `diagnose_live` parameters. Live doctor still builds a home-owner-only scope. Holmes installed `0.1.0` probes: `doctor --trust-owner` exit 3 unrecognized; `doctor --trust-repo` without `--repository-moves` exit 3; `doctor --repository-moves --repo ... --trust-repo ... --help` exit 0 and printed help. Those probes used an installed binary, not a binary built from the sealed head. Sealed source is the current-behaviour evidence. The `--help` combination did not run the repository-moves diagnostic. Disposition CONFIRMED LOW FOLLOW_UP HOLDS against the first-deposition view that plan-style wording already covered the exception. The sentence is broader than ordinary live doctor.

### F-3 WITHDRAWN HIGH

Result: HOLDS. Remains withdrawn.

RFC lines 32, 120, and 181 and ADR line 34 still say C1 runs after admission and that an OWNER of an admitted repository counts under current C1.

### F-5 WITHDRAWN MODERATE

Result: HOLDS. Remains withdrawn.

RFC lines 81-82 require L1 and `owner/repo` grammar, matching `--trust-owner` and `--trust-repo`. `reference.rs` `is_name` is the L1 grammar.

### F-6 WITHDRAWN MODERATE

Result: HOLDS. Remains withdrawn.

RFC validation lines 185-199 cite present-tree falsifiers. No absent original-draft citation was found on those lines.

### F-7 WITHDRAWN MODERATE

Result: HOLDS. Remains withdrawn.

RFC lines 96-105 distinguish confirmed missing path / ordinary HTTP 404 from other contents errors, which fail closed. The goal that unreadable fails closed is consistent with that table.

### F-9 WITHDRAWN LOW

Result: HOLDS. Remains withdrawn.

RFC line 22 uses Editor's Edition.

### F-10 WITHDRAWN LOW

Result: HOLDS. Remains withdrawn.

RFC line 94 states the working-tree ignore-and-report rule. R-012 repeats the report duty.

### F-12 WITHDRAWN LOW

Result: HOLDS. Remains withdrawn.

RFC error-text lines 130-134 label the published-file remedy as after implementation and say today's D3 text is current. Sealed findings D3 still says to widen the read scope or remove the reference. `cli.rs` line 1966 already names `--trust-owner` or `--trust-repo`.

## Claimed applied repairs and proposed follow-up repairs

No remaining REQUIRED_REPAIR is proposed. Claimed applied repairs R-1 and R-2 hold at the sealed head.

Proposed follow-up repairs in Watson recall were checked as new claims. All remain PROPOSED and unvalidated. None is authorized by this check.

| ID | New claims in proposed wording | Result |
| --- | --- | --- |
| R-3 | A contents response is the published regular-file blob only when the Git tree entry is a regular file; a contents `sha` that is a symlink blob fails closed even if `type` is `file`. Do not say the loader already exists. | HOLDS as a proposed follow-up. Source and the contents probe support the need. Not validated as landed text. |
| R-4 | Later first-run pages should name the current grant or point to the RFC disclosure. Do not claim PR 577 already repaired clone-time planning. | HOLDS. Outside this pull request's file set. |
| R-12 | Replace the documentation-index compiler sentence with planning flags plus home-owner-only doctor and execute preflight. Do not say doctor never accepts `--trust-repo`. | HOLDS as a proposed follow-up. The replacement constraint is required by F-20. |
| R-13 | Ordinary live doctor rejects `--trust-owner`, rejects `--trust-repo` unless `--repository-moves` is set, and still builds a home-owner-only C2 scope. | HOLDS as proposed wording against sealed source. The installed-binary `--help` probe is investigative, not a sealed-head binary test. |
| R-5 | Shorter default-scope sentences should include the MAY operator grant or say they omit it. | HOLDS. |
| R-6 | Add `or other non-regular object` to ADR line 28 and RFC validation line 190. | HOLDS against R-001. |
| R-7 | Changelog and index opening should say the allowlist is unimplemented. | HOLDS. |
| R-8 | After human merge, Status should stop awaiting that merge. Before merge, leave the current sentence. Do not write that the decision is already ratified on this unmerged head. | HOLDS. |
| R-9 | Link ADR Decision `RFC-0020` to `../rfc/0020-published-read-scope.md`. | HOLDS as a proposed link. |
| R-10 | Quote README and AGENTS commands exactly, or say both omit `--trust-repo`. | HOLDS. |
| R-11 | Reproduce the historical run or label the Motivation paragraph as unreproduced. | HOLDS. The historical execution remains unreproduced. |

No proposed repair invents a shipped-loader guarantee. R-8 correctly refuses a present-tense ratification claim on this unmerged head.

## Probe dispositions

| ID | Draft disposition | Result | Notes |
| --- | --- | --- | --- |
| P-1 | MINIMIZE_THEN_PROMOTE | HOLDS | Intended contract is current-behaviour sentences against sealed source. Validation remains PROPOSED. A maintained test was not shown. This does not block READY. |
| P-2 | RETAIN_IN_SPECIALIZED_SUITE | HOLDS | Contents-API symlink following belongs with later loader tests. Holmes execution is evidence for F-4, not a maintained loader test. |
| P-3 | PROMOTE | HOLDS | Scratch `wide-md --check` reported 0 would change. Maintained gate remains PROPOSED. A passing scratch check is not a newly validated maintained test. |
| P-4 | PROMOTE | HOLDS | Moriarty probe recorded 62 relative links checked and 0 missing. Maintained link check remains PROPOSED. |
| P-5 | ARCHIVE | HOLDS | Historical Motivation run was NOT_ATTEMPTED. Do not treat Motivation as EXECUTED evidence. |
| P-6 | ARCHIVE | HOLDS | Usage probes used installed `0.1.0`. Installed doctor usage omitted flags the sealed `doctor.rs` lists. Sealed source remains the current-behaviour evidence. |
| P-7 | ARCHIVE | HOLDS | Negative rechecks of repaired or withdrawn defects do not need a new product suite for this merge. |
| P-8 | ARCHIVE | HOLDS | Identity and hash checks are case controls. |
| W-P-1 | ARCHIVE in Watson recall; omitted from draft `probe_triage` | HOLDS as ARCHIVE. Incomplete draft listing. | Moriarty needle search for `C6 is amended` was a faulty oracle. Dedicated unlabeled check returned `[]`. A faulty probe cannot reopen F-1. Omission from `case.json` does not change READY. Proposed erratum E-C-2. |

All four destinations were considered for the material probes. Proposed maintained-test destinations remain unvalidated. That unvalidated state is not decision-critical for this documentation merge, because the current-behaviour and link claims were source-checked.

## Rulings and coverage

| ID | Result | Notes |
| --- | --- | --- |
| RUL-1 | HOLDS | Documentary acceptance items are supported. Distinguishability of the recorded RFC and ADR holds. |
| RUL-2 | HOLDS | Out-of-scope implementation; doctor and execute inspected only as current-behaviour evidence. |
| RUL-3 | HOLDS | F-13 withdrawal. |
| RUL-4 | HOLDS | F-1 withdrawal. |
| RUL-5 | HOLDS | F-4 FOLLOW_UP. |
| RUL-6 | HOLDS | F-19 LOW FOLLOW_UP. |
| RUL-7 | HOLDS | F-20 LOW FOLLOW_UP. |
| RUL-8 | HOLDS | Prior withdrawn findings remain withdrawn. |
| RUL-9 | HOLDS | Documentation-only change. |
| RUL-10 | HOLDS | Draft READY after recall agreement, with no open HIGH or REQUIRED_REPAIR. |
| RUL-11 | HOLDS | Round-budget authorization. |
| COV-1 | HOLDS | Stateful code review N/A. |

## Incomplete checks and coverage limits

These limits remain visible. None is a missing decision-critical check for this scoped documentation decision.

- Live GitHub planning was not run. F-11's historical execution remains unreproduced.
- `git merge-tree` against pull request 543 was not recomputed. A Footprint comment reports a `docs/README.md` conflict. That is integration context, not a claim in the four files about C2.
- Author Python unittest results were not re-executed.
- Holmes CLI probes used an installed binary.
- This checker did not re-execute the contents GET. The GET artifacts and sealed symlink mode were reopened.
- Issue `#545` and `#576` bodies were not fetched.
- Proposed probe graduations remain PROPOSED.
- Draft F-11 `basis: NONE` understates SOURCE of the RFC sentence.
- Draft `probe_triage` omits W-P-1.

## Decision

Exact draft decision: READY.

That decision HOLDS against the recorded acceptance criteria, the reopened evidence, severity precedence, coverage, empty path to READY, and remaining FOLLOW_UP obligations. No open CRITICAL or HIGH finding remains. No REQUIRED_REPAIR remains. No demonstrated disqualifier is established. Merge-as-acceptance distinguishability holds on the accepted RFC and ADR. Follow-ups below HIGH do not withhold this scoped READY.

READY here means the documentation pull request at the sealed head can be recorded as acceptance of RFC-0020 and ADR-0020. It does not mean the compiler implements the allowlist, that clone-time planning works, or that a human merge has occurred.

## Recommendation

Issue as drafted.

## Proposed errata

These do not change the draft decision. Original testimony and `case.json` were not edited.

### E-C-1

- Original assertion: F-11 `basis` is `NONE`.
- Correction: F-11 basis includes SOURCE for the presence of the Motivation sentence at RFC line 38. NONE remains correct for a live reproduction of the historical run.
- Reason: SOURCE inspection of the RFC sentence supports the documentation finding. The historical execution remains unreproduced.
- Evidence: `repo:docs/rfc/0020-published-read-scope.md#L38@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`

### E-C-2

- Original assertion: draft `probe_triage` lists P-1 through P-8 only.
- Correction: record W-P-1 as ARCHIVE of the faulty `C6 is amended` needle search.
- Reason: a faulty probe cannot establish F-1 recurrence. The dedicated unlabeled check returned `[]`.
- Evidence: Moriarty testimony; `inspect_docs.json` `unlabeled_c6_amended: []`

## Seal

HEAD remained `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`. Porcelain remained empty. Frozen testimony, `case.json`, and the subject worktree were not modified.
