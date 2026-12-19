# Moriarty inquiry: baker-street-pr-577-r2

This report is Moriarty testimony for documentation pull request taskalisk/taskalisk#577 at sealed head `2c22f8fbfbbf1975109a1cb547da3297700176fa`. It records source inspection, bounded probes, prior-finding rechecks, and coverage limits. It does not issue an Agency decision, a Repair Menu, probe-graduation decisions, or a decision check.

## Case header

| Field | Value |
| --- | --- |
| Case | baker-street-pr-577-r2 |
| Timestamp | 2026-12-19, inquiry continued through 00:12-08:00 |
| Target | GitHub pull request taskalisk/taskalisk#577 |
| Requested decision | Whether the documentation pull request at the sealed head is READY to merge as the recorded acceptance of RFC-0020 and ADR-0020 |
| Sealed head | `2c22f8fbfbbf1975109a1cb547da3297700176fa` |
| Base / merge-base | `1b79921cbface19a81bad31c3d99b7a328f611c4` |
| Prior head | `7451764c719bca6dca909090cb9569fdf5bb30de` |
| Review basis | DELTA_ANCESTOR |
| Worktree | `~/git/taskalisk-wt-rfc-0020`, read-only |
| Write directory | `$TMPDIR/…` |
| Phase | initial inquiry |
| Voice | plain: true |
| Author overlap | This investigator did not author the pull request. GitHub author is flyingrobots. |
| Dirty / untracked at seal | NONE, as recorded in the packet; rechecked empty porcelain at inquiry end |

_Table 1. Case identity and sealed basis for this Moriarty inquiry._

Acceptance criteria examined: RFC-0020 is the accepted Editor's Edition; ADR-0020 records acceptance of that RFC; the RFC index and documentation index link both records; compiler implementation is out of scope; issue 575 is data, with recorded scope limited to the four documentation files; this is a security-policy decision record.

## What was read, run, and already known

Read: the Moriarty packet; sealed snapshots and their manifest; the delta `7451764..2c22f8fb`; the base-to-head name set; prior finding records F-1 through F-12 as recheck inputs; the four changed documentation files and surrounding contracts in the sealed worktree (`docs/threat-model.md`, `AGENTS.md`, `README.md`, `docs/topics/findings/README.md`, `skills/taskalisk/SKILL.md`, `crates/taskalisk/src/cli.rs`, `doctor.rs`, `preflight.rs`, `runner/settings.rs`, `crates/issue-dag-core/src/reference.rs`, `observation.rs`); GitHub metadata for PR 577 and issues 575, 523, and 545; GitHub contents responses at the sealed head; GitHub contents-API documentation saved in this case directory.

Ran: read-only git inspection with `GIT_OPTIONAL_LOCKS=0`; local parser, link, consistency, hash, and `wide-md --check` probes against scratch copies; GitHub contents and metadata reads. Live `taskalisk plan` against GitHub was not run.

Already known from workspace memory, then rechecked against the sealed tree: plan uses the home owner plus `--trust-owner` / `--trust-repo`; live doctor and execute preflight currently build a home-owner-only scope; FAQ publication is a separate unmerged change and is absent from this sealed head.

Not read: sibling investigator directories, round-1 testimony, CASE_FILE, checker papers, draft decisions, and `~/git/taskalisk`. Round-1 probe directories were authorized as historical REPORTED artifacts. Current-head claims in this report rest on this inquiry's source inspection and execution, not on those artifacts.

## Execution and isolation basis

The subject worktree is not a sandbox. Inspection used `git -C` with `GIT_OPTIONAL_LOCKS=0`. Scratch copies of the four documentation files and `docs/threat-model.md` lived under the assigned write directory and matched the sealed SHA-256 values. Untrusted project scripts were not run against the subject checkout. `wide-md --check` ran only on scratch copies. Network use was GitHub metadata and contents reads. Credentials were not inspected. CPU, memory, and time limits were host defaults. Failed contents-API setup is preserved separately.

Handling event: during earlier setup, the shell working directory was the subject worktree. `taskalisk doctor --help` and `taskalisk plan --help` wrote ignored receipts under `.parley/receipts/`. Those two receipt files were copied to `handling/` and then deleted at those two literal paths. Pre-existing ignored receipts were left untouched. HEAD remained `2c22f8fbfbbf1975109a1cb547da3297700176fa`. Porcelain remained empty. The two handling receipt paths were absent at report time. No further `taskalisk` command was run against the subject checkout.

## Evidence manifest

Repository identity: `taskalisk/taskalisk`, public, default branch `main` at `1b79921cbface19a81bad31c3d99b7a328f611c4` when metadata was read. PR 577 was OPEN, head `2c22f8fb`, base `1b79921c`, files the four documentation paths.

| ID | Locator | Saved path | Digest | Bytes |
| --- | --- | --- | --- | --- |
| E-packet | packet | `$TMPDIR/…` | SHA-256 `52e653daf30f4a8a56ed814b797276cf86722b23fcbdd858f3dfc65b4e25bc22` | 42737 |
| E-prior | prior findings | `$TMPDIR/…` | SHA-256 `c2fb46b84a913cefb9f6a7b306dc5e520510de4b77ffd9776076238e5e93946e` | 3762 |
| E-delta | delta | `$TMPDIR/…` | SHA-256 `7046788d2e3e9005266f0b21ebe4a12d41a769feade9165d8caafce1e196a8fd` | 33899 |
| E-rfc | RFC-0020 | scratch and worktree `docs/rfc/0020-published-read-scope.md` | blob `e5d44abb328e8c5c9dd2f7370c16b59bed9fc027`; SHA-256 `ea66f5947c472cc7c877100fe3efcd92bd8610af5e650a746b0282364159b5ce` | 19818 |
| E-adr | ADR-0020 | `docs/decisions/0020-published-read-scope.md` | blob `b9efa163145022267b5e237858a7e9511531f818`; SHA-256 `8d508e9d889b4569075ad43d4aa2e0f6e093da6be7e96ea08efd337e857bf42b` | 3833 |
| E-rfc-index | RFC index | `docs/rfc/README.md` | blob `9b52572fc91d1f8f36d0015f073b402f8bc92609`; SHA-256 `7cc8c82481613d996bf326cbd6c6bddc05c5617183affcd7be4c07be715e3bad` | 5216 |
| E-docs-index | documentation index | `docs/README.md` | blob `318564b9520696fc6ebc5035f63af1b1b3635566`; SHA-256 `b60e7f800844c5f025f634e9399c1d238e5fb7c523dea4417ed3793c82741779` | 6507 |
| E-threat | threat model | `docs/threat-model.md` | blob `d1f5b40e201edb116762fddb2713065388844f8b`; SHA-256 `e60863cee713e4ff2b69e15aef4384f48fc1d3fc3c6e277b3a5bbd1c745b9e86` | 41441 |
| E-symlink | skill threat-model path | `skills/taskalisk/references/threat-model.md` | mode `120000`; blob `e342fe32cd52e4e5c719fd2697e8a4e31b47fd17`; target bytes `../../../docs/threat-model.md` | N/A |
| E-pr | PR 577 JSON | `github/pr-577.json` | SHA-256 `a98b40d98dd44ad4f39e90b5f17fcfd8724c40689220a9aa8a80abc600303d96` | 1736 |
| E-575 | issue 575 JSON | `github/issue-575.json` | SHA-256 `b8417d9e1d5a18c8ac5ead95e3f964d584cbd9a0fdf6d21e818d89467955453e` | 2782 |
| E-contents-symlink | contents API | `github/contents-skills_taskalisk_references_threat-model_md.headers-body.txt` | SHA-256 `9fd98760326dea015892b6c0f58a638844f758e728e3fa59c8afda7546e4d8ef` | 59675 |
| E-replay | replay hashes | `probes/replay/hash-and-symlink.json` | SHA-256 `3cb093f72c0536090a5bf783f1cf2a57a60ce28afbe25789c45e7511e4bc5ad5` | 2361 |

_Table 2. Material evidence used in this inquiry. Additional probe hashes are in `probes/replay/artifact-hashes.json`._

Worktree recheck at inquiry end: HEAD `2c22f8fbfbbf1975109a1cb547da3297700176fa`; porcelain empty; prior head is an ancestor; files changed versus base and versus prior head are the four documentation paths.

## Claims

| ID | Proposition | Assessment | Basis | Evidence |
| --- | --- | --- | --- | --- |
| M-C-1 | At the sealed head, `docs/rfc/0020-published-read-scope.md` is marked accepted Editor's Edition of RFC-0020 and states that the design is future required behaviour. | SUPPORTED | SOURCE | `repo:docs/rfc/0020-published-read-scope.md#L22@2c22f8fb`; frontmatter `status: accepted` |
| M-C-2 | ADR-0020 records acceptance of RFC-0020 Editor's Edition as future required behaviour, not implemented. | SUPPORTED | SOURCE | `repo:docs/decisions/0020-published-read-scope.md#L26-L49@2c22f8fb` |
| M-C-3 | The RFC index and documentation index link both RFC 0020 and ADR 0020. | SUPPORTED | SOURCE, EXECUTED | index rows; link probe 62 links, missing `[]` |
| M-C-4 | The pull request changes only the four documentation files named by issue 575. | SUPPORTED | SOURCE | `git diff --name-status` versus base and prior head; PR file list |
| M-C-5 | The accepted records distinguish proposed published-scope behaviour from current shipped compiler behaviour. | CONTESTED | SOURCE | Future labels are present. RFC line 30 and ADR line 22 still describe current doctor and execute preflight as using plan flags. RFC line 32 and ADR line 43 still say C6 is amended without a future label. |
| M-C-6 | Current C1 trusts `OWNER` inside an admitted repository, and admitting a repository does not skip C1. | SUPPORTED | SOURCE | `repo:docs/threat-model.md#L111-L116@2c22f8fb`; RFC lines 32, 120, 156, 182 |
| M-C-7 | RFC-0020 name grammar matches current L1 `is_name` and `Repo::parse` for the probed cases. | SUPPORTED | SOURCE, EXECUTED | parser probe disagreements `[]`; `is_name` at `repo:crates/issue-dag-core/src/reference.rs#L76-L81@2c22f8fb` |
| M-C-8 | GitHub contents API follows an in-repository symlink at this head, returns target bytes, reports `type: file`, and reports the symlink blob SHA. | SUPPORTED | EXECUTED, SOURCE | contents response for `skills/taskalisk/references/threat-model.md`; git mode `120000`; GitHub contents docs |
| M-C-9 | The 2026-12-19 installed 0.1.0 live plan run recorded in RFC Motivation occurred as described. | UNRESOLVED | NONE | Live plan was not attempted. Issue 523 still names `flyingrobots/baker-street#46`. Installed binary identity 0.1.0 is only a version field from help/startup output. |
| M-C-10 | Current shipped operator settings grant no read scope. | SUPPORTED | SOURCE | `SettingsFile` fields `agent`, `trust`, `max_concurrent_agents`, `seatbelt`, `github_broker`, `disk`; `deny_unknown_fields` |
| M-C-11 | Live doctor currently builds a home-owner-only scope and rejects plan-style `--trust-owner`. | SUPPORTED | SOURCE | `doctor.rs` `diagnose_live` uses `cli::Arguments::default()`; `--trust-owner` is unrecognized; `--trust-repo` belongs to `--repository-moves` |
| M-C-12 | Execute preflight currently copies login `trust` only and builds scope from default arguments. | SUPPORTED | SOURCE | `preflight.rs` lines 289-292 |

_Table 3. Claims assessed in this inquiry._

## Attempts

### M-A-1 Sealed identity and four-file scope

Hypothesis: the sealed worktree is not the recorded head, or the change exceeds the four documentation files.

Method: `GIT_OPTIONAL_LOCKS=0 git rev-parse HEAD`, porcelain, ancestor check, name-status versus base and prior head. Oracle: packet sealed basis and issue 575 scope.

Outcome: NOT_REPRODUCED. HEAD matched. Porcelain empty. Prior head is an ancestor. Changed files are the four documentation paths.

Artifacts: `probes/worktree-status-recheck.txt`, `probes/replay/worktree-before.txt`, `probes/replay/worktree-after.txt`.

### M-A-2 Present-tense shipped fetch and amended C2/C6 (prior F-1)

Hypothesis: the accepted records still describe live published-file fetch and amended C2/C6 as current shipped behaviour.

Method: read RFC, ADR, and indexes at the sealed head; compare with unchanged threat-model C2 and C6. Oracle: current C2 is home owner plus flags; C6 is planned and operator-only.

Outcome: CONFIRMED_FINDING for residual present-tense C6 amendment language (M-F-2). The live fetch, goals, C2 amendment, indexes, and ADR status now label future versus current. RFC line 28 and ADR lines 28 and 38 label implementation as future. RFC line 32 and ADR line 43 still say "C6 is amended" in present tense.

Finding IDs: M-F-2.

### M-A-3 C2 source-list and command-scope coherence (prior F-2)

Hypothesis: accepted C2 source lists and current-command scope sentences still contradict one another or the shipped compiler.

Method: extract current-versus-future and C2-source sentences; compare RFC, ADR, indexes, threat-model C2, `cli::parameters`, `doctor.rs`, and `preflight.rs`. Oracle: current plan scope is home owner plus flags; current doctor and execute preflight are home-owner-only; future RFC sources are home owner, published regular-file blob, flags, and optional additive operator grant.

Outcome: CONFIRMED_FINDING. Future four-source lists now agree in RFC effective scope, amended C2, core invariant, and ADR. Residual defects remain: RFC line 30 and ADR line 22 state that current doctor and execute preflight use `--trust-owner` and `--trust-repo` (M-F-1); goals and validation omit the optional operator grant that R-002 includes (M-F-4).

Artifacts: `probes/consistency_probe.py`, `probes/consistency-probe.json`, `probes/replay/consistency-probe.stdout.txt`, `probes/replay/claim-lines.json`.

Finding IDs: M-F-1, M-F-4.

Command: `python3.13 probes/consistency_probe.py` from `$TMPDIR/…`. Replay exit 0.

### M-A-4 C1 never-trusts versus OWNER (prior F-3)

Hypothesis: the RFC still claims that publishing or admitting a repository never trusts its authors, contrary to current C1.

Method: read RFC C1 sentences and threat-model C1/T06. Oracle: C1 trusts `OWNER` inside C2 scope; T06 is OWNER on an admitted foreign repository.

Outcome: NOT_REPRODUCED at this head. RFC now says admitting a repository makes that repository's `OWNER` association count, names T06, and states that admission does not contain T06.

### M-A-5 Contents-API symlink follow (prior F-4)

Hypothesis: a contents-API fetch of a published path can return another path's bytes while looking like a regular file.

Method: `git ls-tree` and `git cat-file` on the sealed symlink; GitHub contents GET at `ref=2c22f8fb` for that path and for a regular RFC file; compare reported `sha`, `type`, decoded bytes, and git blobs. Oracle: git mode `120000` is a symlink; a regular-file blob digest matches its bytes.

Outcome: CONFIRMED_FINDING for the API behaviour (M-F-3). The RFC now names the follow and requires fail-closed handling. The observed contents response still reports `type: file`, omits `target`, reports symlink blob `e342fe32...`, and returns target bytes whose git blob is `d1f5b40e...`.

Failed setup: first contents loop exited 127 after PATH lost `tr` and `python3.13`. Preserved at `probes/contents-failed-setup.txt`. Retry succeeded.

Finding IDs: M-F-3.

### M-A-6 Parser grammar versus L1 (prior F-5)

Hypothesis: RFC parser rules still accept names that current `--trust-owner` / `--trust-repo` reject.

Method: documentation oracle implementing RFC stated rules and shipped L1; 15 cases including URL, `*`, three-segment, bare repo, owner with slash, empty name, unknown key, oversized file, and `..`. Oracle shipped: `is_name` / `Repo::parse`. This probe is not the unimplemented compiler parser.

Outcome: NOT_REPRODUCED. Disagreements `[]`. `..` is accepted by both L1 and the RFC grammar.

Artifacts: `probes/parser_probe.py`, `probes/parser-probe.json`, `probes/replay/parser-probe.stdout.txt`. Replay exit 0.

Limits: finite cases; no compiler parser exists in this change.

### M-A-7 Original-draft citation (prior F-6)

Hypothesis: validation still cites an original draft absent from the sealed tree.

Method: search RFC for `original draft`. Oracle: cited acceptance cases must be present in the accepted edition.

Outcome: NOT_REPRODUCED. The phrase is absent. Validation now lists cases in the RFC.

### M-A-8 HTTP 404 versus fail-closed (prior F-7)

Hypothesis: the RFC still treats every 404 as absence while also saying an unreadable published file fails closed.

Method: read fetch rule and observation table. Oracle: absence requires a confirmed missing path after successful repository and commit reads; other contents errors fail closed.

Outcome: NOT_REPRODUCED. The table now uses confirmed missing path. Other 404s fail closed. Contents GET for `.taskalisk/scope.toml` at the sealed head returned 404; that observation does not by itself prove the future loader.

### M-A-9 Motivation citations (prior F-8)

Hypothesis: Motivation still mis-cites the first-run command and a FAQ that this head does not contain.

Method: read `README.md`, `AGENTS.md`, sealed tree for `docs/FAQ.md`, and contents GET for `docs/FAQ.md`. Oracle: cited commands and pages must match the sealed head.

Outcome: CONFIRMED_FINDING at LOW for a remaining command mismatch (M-F-5). FAQ absence is now stated. Build-then-plan is now cited. README line 24 shows `target/release/taskalisk plan --repo . --human`. RFC line 38 cites `target/release/taskalisk plan --repo .` without `--human`. AGENTS.md line 34 matches the RFC citation.

Finding IDs: M-F-5.

### M-A-10 Editor's Edition wording (prior F-9)

Hypothesis: the RFC file still omits the words Editor's Edition.

Method: read RFC banner and ADR decision line.

Outcome: NOT_REPRODUCED. RFC line 22 contains `Editor's Edition`. ADR line 26 accepts RFC-0020 (Editor's Edition).

### M-A-11 Working-tree notice (prior F-10)

Hypothesis: working-tree reporting is still stated three incompatible ways.

Method: read fetch rule, observation table, and R-012.

Outcome: NOT_REPRODUCED. A present working-tree copy is ignored as authority and reported. R-012 is MUST.

### M-A-12 Live plan run (prior F-11)

Hypothesis: the RFC Motivation live-plan claim can be reproduced or refuted at this head.

Method: proposed live `taskalisk plan --repo . --human`. Packet: live GitHub planning of the product is not required for this documentation decision.

Outcome: NOT_ATTEMPTED. Related source facts: issue 523 still has `.blocked_by: [flyingrobots/baker-street#46]`; threat-model C2 still defaults to the home owner; RFC Motivation describes a 2026-12-19 run. Those facts do not reproduce the recorded run.

### M-A-13 Error-text status (prior F-12)

Hypothesis: RFC error text still describes future published-file remedies without an implementation-status label, while D3 still says only to widen the read scope.

Method: read RFC error-text section and `docs/topics/findings/README.md` `profile.D3`.

Outcome: NOT_REPRODUCED as a current RFC labelling defect. RFC now labels the published-file remedy as future and quotes current D3 text. D3 still says "widen the read scope to the repository". Findings-remedy rewrite is out of scope for this pull request.

### M-A-14 Relative links

Hypothesis: changed documentation contains unresolved relative links, including the new RFC and ADR index links.

Method: resolve relative Markdown links from scratch copies, checking existence against the sealed worktree. Oracle: each relative target exists.

Outcome: NOT_REPRODUCED. 62 links checked; missing `[]`.

Artifacts: `probes/link_probe.py`, `probes/link-probe.json`, `probes/replay/link-probe.stdout.txt`. Replay exit 0.

Limits: YAML `related` entries are not Markdown links. RFC `related: README.md` is not a repository-root README link.

### M-A-15 wide-md check

Hypothesis: the four documentation files are wrapped contrary to repository Markdown practice.

Method: `wide-md --check` on the four scratch copies. Oracle: `0 would change`.

Outcome: NOT_REPRODUCED. stderr: `wide-md: 0 would change, 4 unchanged, 0 failed`. Scratch hashes unchanged.

### M-A-16 Index current-versus-future labels

Hypothesis: the indexes still present RFC-0020 as current compiler behaviour.

Method: read RFC index row and documentation index rows.

Outcome: NOT_REPRODUCED. RFC index says accepted, not yet implemented, current planning still uses the home owner plus CLI flags. Documentation index rows distinguish current compiler and binding C2/C6.

## Findings

### M-F-1 Current doctor and execute scope is stated two incompatible ways

Related claims: M-C-5, M-C-11, M-C-12. Related contracts: C2; acceptance that the recorded policy is internally coherent and distinguishable from shipped behaviour; issue 575 background that live doctor and execute preflight still build a home-owner-only scope.

Status: CONFIRMED. Basis: SOURCE, EXECUTED consistency probe.

Evidence: `repo:docs/rfc/0020-published-read-scope.md#L30@2c22f8fb` says until implementation, live planning, doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`. Line 38 says doctor still builds a home-owner-only scope and rejects the plan-style flag. `repo:docs/decisions/0020-published-read-scope.md#L18@2c22f8fb` says doctor and execute preflight still build a home-owner-only scope. Line 22 says current live planning, doctor, and execute preflight still use the home owner plus those flags. `repo:crates/taskalisk/src/doctor.rs#L545-L549@2c22f8fb` builds live parameters from `cli::Arguments::default()`. Doctor parse treats `--trust-owner` as unrecognized and rejects `--trust-repo` outside `--repository-moves`. `repo:crates/taskalisk/src/preflight.rs#L289-L292@2c22f8fb` copies only login `trust`. Issue 545, read as data, records the same home-owner-only gap.

Impact: a security-policy reader or later implementer takes RFC line 30 or ADR line 22 as current C2 command behaviour → operator or implementer treats doctor or execute as already honouring plan flags → wrong operator action, and a false description of shipped C2 in the accepted decision records. Nearby sentences state the home-owner-only fact. Both statements remain in the accepted pages.

Severity: HIGH. The defect is a serious integrity failure in a security-policy decision record about current C2 command behaviour. Rationale is the impact if a reader acts on the false present-tense sentence, not the chance that another sentence corrects it.

Prevalence: present in RFC executive summary and ADR context at this head. Origin: INTRODUCED in the repair commit that added the current-behaviour sentences. Intentionality: UNKNOWN. Disclosure: DISCLOSED to readers of the same pages, because the contradictory sentences sit nearby. Disclosure does not remove the false sentence.

Disposition: REQUIRED_REPAIR. Decision relevance: the requested decision is merge as recorded acceptance of these security-policy records. An open HIGH finding bears on that decision. Next check: re-read RFC line 30 and ADR line 22 against doctor and preflight after any edit.

### M-F-2 Present-tense C6 amendment remains beside binding-shipped C6

Related claims: M-C-5. Related contracts: C6; security-policy reader of C2 and C6.

Status: CONFIRMED. Basis: SOURCE.

Evidence: RFC line 30 says C2 and C6 remain the binding shipped policy. RFC line 32 says "C6 is amended so C2 may also come from the published allowlist". The later policy section labels C6 amended, future, and says the amendments take effect when a later implementation updates the threat model. ADR line 30 says amend C2 and C6 when the later implementation updates the threat model. ADR line 43 says "C6 is amended so the published allowlist can supply C2 scope." ADR line 45 says a security-policy reader obeys current threat-model C2 and C6 until the threat model is updated. Current C6 text is planned and operator-only: `repo:docs/threat-model.md#L268-L272@2c22f8fb`.

Impact: a security-policy reader takes RFC line 32 or ADR line 43 as current C6 → reader treats published-scope C6 as already in force → wrong reading of binding shipped policy. Other sentences tell the same reader to obey current C6.

Severity: MODERATE. The records now also state that merging does not change the threat model and that C2 and C6 remain binding until a later change. The residual present-tense amendment is a meaningful bounded impairment of the future-versus-shipped distinction.

Prevalence: two present-tense amendment sentences at this head. Origin: INTRODUCED as residual wording after the delta labelled most C2/C6 text. Intentionality: UNKNOWN. Disclosure: DISCLOSED on the same pages.

Disposition: REQUIRED_REPAIR. Decision relevance: acceptance requires distinguishable proposed versus shipped policy. Next check: every C6 amendment sentence carries the same future label as the policy-amendment section.

### M-F-3 Contents API still disguises a followed symlink as a file

Related claims: M-C-8. Related contracts: RFC fetch rule; R-001; Q-005.

Status: CONFIRMED. Basis: EXECUTED, SOURCE.

Evidence: git records `skills/taskalisk/references/threat-model.md` as mode `120000`, blob `e342fe32cd52e4e5c719fd2697e8a4e31b47fd17`, bytes `../../../docs/threat-model.md`. Contents GET at the sealed head returned HTTP 200, `type: file`, `sha` equal to that symlink blob, `size` 41441, no `target` field, decoded bytes matching `docs/threat-model.md` SHA-256 `e60863cee713e4ff2b69e15aef4384f48fc1d3fc3c6e277b3a5bbd1c745b9e86` and git blob `d1f5b40e201edb116762fddb2713065388844f8b`. Reported `sha` is not the digest of the returned bytes. GitHub contents documentation saved in this case states that a symlink whose target is a normal file returns the file content. A regular-file control, the RFC path, returned `type: file` and `sha` `e5d44abb...` matching the decoded git blob. The RFC now says the contents API may be used only when the response is the regular-file blob, names the follow, and requires fail-closed handling. It does not name an object-type check that the observed contents response exposes. `type: file` is true of both the regular RFC file and the followed symlink.

Impact: a later implementer uses the contents API and treats `type: file` as the regular-file blob → followed target bytes can be parsed as `.taskalisk/scope.toml` → published-scope fail-closed rule fails, and a symlink can supply another path's allowlist. Implementation is out of scope for this pull request. The accepted design record is what a later implementer will follow.

Severity: MODERATE. The original contradiction between contents-API fetch and "GitHub blob is the only published input" is repaired. The remaining defect is that the permitted contents-API path still lacks a stated discriminator that this inquiry could observe on the response. Git tree mode `120000` distinguishes the object; the RFC does not require that check.

Prevalence: demonstrated on one in-repository symlink at this head. The published path itself is absent. Origin: EXPOSED. The API behaviour pre-exists; the residual specification gap remains after the repair. Intentionality: UNKNOWN. Disclosure: DISCLOSED in the RFC fetch rule.

Disposition: FOLLOW_UP. Decision relevance: compiler implementation is out of scope. The fail-closed MUST is now present. The missing discriminator is follow-up for the later implementation record, unless adjudication treats the residual as a required repair of the accepted design. Next check: an implementation fetch must reject this observed contents response.

### M-F-4 Missing-file default omits the optional operator grant in goals and validation

Related claims: M-C-5, M-C-10. Related contracts: R-002, R-013, goals, validation, rollout step 2.

Status: CONFIRMED. Basis: SOURCE.

Evidence: RFC goal: a missing published file preserves today's default, home owner plus CLI flags. R-002: confirmed missing file leaves home owner plus CLI flags, plus any additive operator grant. Fetch table uses the R-002 wording. Validation: confirmed missing file keeps home owner plus CLI flags. Rollout step 2: a missing file keeps the home-owner default. R-013 is MAY and is labelled future. Current shipped settings grant no read scope.

Impact: after implementation, if R-013 ships, an implementer following the goal, validation, or rollout step drops an operator grant on a missing file → operator-local grant disappears on the compatibility path. If R-013 does not ship, the shorter wording matches current default.

Severity: LOW. Current shipped behaviour is unaffected. The conflict is among future sentences, and R-013 is optional.

Prevalence: four future sentences disagree. Origin: INTRODUCED as residual after R-002 gained the operator grant. Intentionality: UNKNOWN. Disclosure: DISCLOSED on the RFC page.

Disposition: FOLLOW_UP. Decision relevance: does not by itself defeat recording the accepted design if the MUST table is treated as controlling. Next check: missing-file default wording agrees across goal, R-002, validation, and rollout.

### M-F-5 Documented first-run command omits README `--human`

Related claims: none beyond Motivation accuracy. Related contracts: Motivation citation of the documented first run.

Status: CONFIRMED. Basis: SOURCE.

Evidence: RFC line 38 says `README.md` and `AGENTS.md` show a build step, then `target/release/taskalisk plan --repo .`. `repo:README.md#L22-L25@2c22f8fb` shows `target/release/taskalisk plan --repo . --human`. `repo:AGENTS.md#L32-L35@2c22f8fb` shows the command without `--human`. The same RFC paragraph later describes a live run as `taskalisk plan --repo . --human`.

Impact: a reader checking the cited README command finds `--human` absent from the RFC citation → minor documentation mismatch. The first-run failure claim does not depend on `--human`.

Severity: LOW. Origin: INTRODUCED as residual after the Motivation citation was repaired. Intentionality: UNKNOWN. Disclosure: DISCLOSED if the reader compares README.

Disposition: FOLLOW_UP. Decision relevance: minor citation accuracy. Next check: Motivation cites the README command as written.

## Prior finding recheck

These rows recheck F-1 through F-12 at the sealed head. Prior records are not current conclusions.

| Prior ID | Recheck at `2c22f8fb` | Attempt | Local finding |
| --- | --- | --- | --- |
| F-1 | Live fetch and most C2/C6 text now label future versus shipped. Residual present-tense "C6 is amended" remains. | M-A-2 | M-F-2 |
| F-2 | Future four-source lists now agree. Current doctor/execute flag sentences contradict the same records and the compiler. Missing-file default still disagrees with R-002. | M-A-3 | M-F-1, M-F-4 |
| F-3 | OWNER-after-admission and T06 are now stated. | M-A-4 | none |
| F-4 | Hazard and fail-closed rule are now stated. Contents API follow reproduced. Response still reports `type: file`. | M-A-5 | M-F-3 |
| F-5 | RFC grammar now matches probed L1 cases. | M-A-6 | none |
| F-6 | Original-draft citation is gone. | M-A-7 | none |
| F-7 | Confirmed-missing versus other 404 is now distinguished. | M-A-8 | none |
| F-8 | FAQ absence and build step are now stated. README `--human` remains uncited. | M-A-9 | M-F-5 |
| F-9 | Editor's Edition wording is present. | M-A-10 | none |
| F-10 | Working-tree report is now a single MUST. | M-A-11 | none |
| F-11 | Live plan run remains unreproduced. | M-A-12 | none; claim UNRESOLVED |
| F-12 | RFC now labels shipped D3 text versus future published-file remedy. | M-A-13 | none |

_Table 4. Prior findings F-1 through F-12 rechecked at the sealed head._

## Faulty probes and corrections

Parser probe: documentation oracle only. A pass does not establish an unimplemented compiler parser.

Link probe: existence was checked against the sealed worktree. YAML related entries were outside the Markdown-link oracle.

Contents first attempt: BLOCKED by PATH, preserved, then retried. The failed setup is not a contents-API result.

Consistency probe: substring extraction. The two contradictions it reported were confirmed by direct reading of the cited lines.

`taskalisk --version`: startup rejected the inventory command; JSON still carried `"v":"0.1.0"`. That is not a live plan reproduction.

## Limits and untried vectors

Live `taskalisk plan` against GitHub was not attempted. The Motivation run claim remains UNRESOLVED.

Doctor and execute behaviour was established by source inspection. Those commands were not executed against the subject checkout after the handling event.

No future published `.taskalisk/scope.toml` exists to fetch. Contents 404 for that path is an observation about current absence.

Issue 575 comments were not fetched. Issue text was treated as data.

Stateful code-review matrix is N/A: in-scope subject is documentation; compiler implementation is out of scope.

CODEOWNERS absence was checked at repository root, `.github/`, and `docs/` by contents GET, all 404 at the sealed head.

No sandbox isolated this inquiry. Worktree integrity was checked by HEAD and porcelain, not by a host write barrier.

This testimony does not decide merge readiness.

### Colophon

Written 2026-12-19 by the Moriarty investigator for Baker Street case baker-street-pr-577-r2, using Composer as the agent model. Documentation probes included `wide-md --check` on scratch copies. Human review is pending. This page is investigator testimony, not an Agency decision.
