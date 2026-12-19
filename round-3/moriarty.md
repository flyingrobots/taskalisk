# Moriarty initial inquiry

Case `baker-street-pr-577-r3`. Phase: initial inquiry. Voice: plain. This paper is testimony only. It does not issue an Agency decision, a Repair Menu, a probe-graduation decision, or a decision check.

## Header

| Field | Value |
| --- | --- |
| Case ID | baker-street-pr-577-r3 |
| Timestamp | 2026-12-19T00:36:00-08:00 assignment; inquiry executed 2026-12-19T00:37:47-08:00 to 2026-12-19T00:40:00-08:00 |
| Target | GitHub pull request taskalisk/taskalisk#577, head `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` |
| Requested decision | Whether the documentation pull request is READY to merge as the recorded acceptance of RFC-0020 and ADR-0020 |
| Review basis | DELTA_ANCESTOR from `2c22f8fbfbbf1975109a1cb547da3297700176fa` to `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` |
| Scope | Four documentation files; RFC-0020 and ADR-0020 as security-policy records; distinguishability from current shipped behaviour; prior findings not WITHDRAWN, including claimed repairs R-1 for F-13 and R-2 for F-1 |
| Exclusions | Compiler implementation; doctor, execute, threat-model, and `.taskalisk/scope.toml` implementation; FAQ checkout `~/git/taskalisk`; merge; branch healing; round-1 or round-2 investigator testimony as authority |
| Write directory | `$TMPDIR/…` |
| Packet SHA-256 | `f42b4dc76edc65093364907cc250effe288435876b13d293d403f7b32c69005d` |
| Subject HEAD at start and end | `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` |
| Subject porcelain at start and end | empty |

_Table 1. Case particulars for this Moriarty inquiry. The requested decision belongs to a later phase._

Stateful code review does not apply. The sealed base-to-head name list is four Markdown files. The delta changes only `docs/rfc/0020-published-read-scope.md` and `docs/decisions/0020-published-read-scope.md`. Those files describe future loader behaviour. They are not polling, retry, saved-evidence, identity-switch, readiness, or generated-recovery code.

## What I read, ran, could not inspect, and already knew

I read the Moriarty packet, sealed snapshots, the delta diff, the base-to-head diff, GitHub metadata and comments supplied as evidence, and prior finding records at `$TMPDIR/…`. I treated issue, pull-request, and comment text as data. I did not read `$TMPDIR/…`, `$TMPDIR/…`, `$TMPDIR/…`, `$TMPDIR/…`, `$TMPDIR/…`, or any r1/r2 investigator testimony files. I did not open or modify `~/git/taskalisk`. I did not write the subject worktree.

I ran read-only Git identity checks against `~/git/taskalisk-wt-rfc-0020`, a documentation probe over snapshots, `wide-md --check` on scratch copies, and `gh pr view` for pull-request metadata. I did not run doctor, plan, or execute in the subject checkout. Current doctor and execute behaviour comes from sealed source snapshots.

I could not inspect live GitHub planning, a live doctor or execute invocation, or a fresh contents-API symlink response. Those experiments were outside the assigned execution controls or were not required for this documentation decision.

I already knew, from workspace memory and the packet, that PR 577 records RFC-0020 and ADR-0020, that round 2 examined head `2c22f8fb`, and that prior F-13 and F-1 were required repairs. Those memories are not current conclusions. The GitHub comments file includes a posted round-2 case comment; I treated that comment as data for the series, not as sibling testimony.

## Execution and isolation basis

Shell execution was available on the host. Scratch copies under the assigned write directory are not a sandbox. I inspected `inspect_docs.py`, `run_probes.sh`, and `wide-md --help` before running them. The Python probe reads snapshots and read-only Git objects and writes one JSON log under the assigned directory. `wide-md --check` ran only on scratch copies and reported `0 would change`. Git commands used `git -C` against the subject worktree and did not update HEAD, the index, tracked files, or untracked files.

Network use was limited to GitHub metadata: `gh pr view 577` with `HOME=~`, `XDG_CONFIG_HOME=~/.config`, `XDG_STATE_HOME=~/.local/state`, and `GH_CONFIG_DIR=~/.config/gh`. I did not inspect credentials. I did not fetch live issue graphs. CPU, memory, and time limits were the host defaults. No secrets were written. Cleanup left probe scripts, logs, and scratch copies in the assigned directory.

HEAD remained `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` and porcelain remained empty before the inquiry, after the probes, and after this report was drafted.

## Evidence identities

| ID | Locator | SHA-256 or object ID | Bytes |
| --- | --- | --- | --- |
| E-packet | `$TMPDIR/…` | `f42b4dc76edc65093364907cc250effe288435876b13d293d403f7b32c69005d` | 44132 |
| E-prior | `$TMPDIR/…` | `4b51e8357a4c48788592a74f3a897d36fcd63d7d0c1a7573d9a5511f03a42db8` | 19015 |
| E-delta | `$TMPDIR/…` | `a8b7b79de0e5189b06bd953c3bda8333c677d56c297270ec1372cefa3793eaf1` | 7625 |
| E-base-diff | `$TMPDIR/…` | `a69200a8748350b7de92453591178226d229f7c881c64fabd550175e95f75339` | 27668 |
| E-RFC | `repo:docs/rfc/0020-published-read-scope.md@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` | blob `143323855965f0f772fb1014abb1fe54a0af406e`; sha256 `8c77ee9fe0f23513caa2ada884f888d0c1a56d33d3849d641651d22a62d210c4` | 19949 |
| E-ADR | `repo:docs/decisions/0020-published-read-scope.md@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` | blob `07daca88a61ff297c4f3f9bdadd51570c2aae53f`; sha256 `c6d5b9ccad013ee07a7ab1220a24c492d5d75e5ce76863d21b4bf4ffcc0fb3c0` | 3955 |
| E-RFC-index | `repo:docs/rfc/README.md@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` | blob `9b52572fc91d1f8f36d0015f073b402f8bc92609`; sha256 `7cc8c82481613d996bf326cbd6c6bddc05c5617183affcd7be4c07be715e3bad` | 5216 |
| E-docs-index | `repo:docs/README.md@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` | blob `318564b9520696fc6ebc5035f63af1b1b3635566`; sha256 `b60e7f800844c5f025f634e9399c1d238e5fb7c523dea4417ed3793c82741779` | 6507 |
| E-threat | `repo:docs/threat-model.md@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` | blob `d1f5b40e201edb116762fddb2713065388844f8b` | 41441 |
| E-doctor | `repo:crates/taskalisk/src/doctor.rs@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` | blob `18878780ed8bd081313ff4af003ee0f1f224902a` | 41287 |
| E-preflight | `repo:crates/taskalisk/src/preflight.rs@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` | blob `46fd6011549189b6b0bd4ea2fa4cdecacef6e8d5` | 31088 |
| E-cli | `repo:crates/taskalisk/src/cli.rs@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` | blob `fd5c51069154d0dc055847a99696f34643e8d1d3` | 84715 |
| E-settings | `repo:crates/taskalisk/src/runner/settings.rs@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` | blob `6bcbd3e80349a90624ff15f1fef08796587b5ac9` | 12744 |
| E-pr | `$TMPDIR/…` | `af7447a2f7afeeeb482f0be9fb4579bd3ed8ac72b9f6f63fbec5fc6102932969`; body sha256 `9bdfab4d2b9e9c3e5ec5f2bef6d18b19ca5016d465e98e81c76f15df32f34fc9` | 4401 |
| E-probe | `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-3/evidence/moriarty/logs/inspect_docs.json` | `058753146438b29c4ef5a1bd3464fa5f4ee7b413d3b2bb4050d0cf70b03df3e1` | 37802 |

_Table 2. Material evidence used in this inquiry. Snapshot bytes matched the sealed Git objects._

The pull request remains OPEN. Live `gh pr view` returned `headRefOid` `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` and author `flyingrobots`. `2c22f8fb` is an ancestor of the sealed head. Base-to-head changes are the four documentation files. The delta changes the RFC and the ADR only.

## Strongest claims attacked

The strongest consequential claims at this head are the claimed R-1 and R-2 repairs, the remaining current-behaviour sentences, and the internal coherence of the recorded future policy.

Claimed R-1 text now says that until implementation, live planning still uses the home owner plus `--trust-owner` and `--trust-repo`, live doctor and execute preflight still build a home-owner-only scope, and doctor rejects the plan-style flags. That text is at RFC line 30 and ADR line 22.

Claimed R-2 text now labels the residual C6 amendment sentences and the core invariant as future. Those loci are RFC line 32, RFC line 144, ADR line 30, and ADR line 43.

Merge-as-acceptance also requires the recorded policy to be internally coherent and distinguishable from current shipped behaviour. I attacked that obligation on the changed hunks and on every prior finding not WITHDRAWN.

## Attempts

### M-A-1 Seal and identity

Hypothesis: the subject worktree is still the sealed candidate, and the four documentation snapshots match that head.

Method: read-only `git rev-parse`, `git status --porcelain`, `git rev-parse HEAD:path`, and SHA-256 comparison of snapshots to `git show` bytes. Oracle: HEAD `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`, empty porcelain, matching blobs and bytes.

Outcome: NOT_REPRODUCED as a seal break. HEAD matched. Porcelain was empty. Snapshot bytes matched the sealed objects. Artifacts: `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-3/evidence/moriarty/logs/identity-before.txt`, `identity-after.txt`, `inspect_docs.json`.

Limits: identity checks do not prove GitHub branch protection or later pushes after this inquiry.

### M-A-2 Claimed repair R-1 for prior F-13

Hypothesis: RFC line 30 and ADR line 22 still tell a security-policy reader that current doctor and execute preflight accept `--trust-owner` and `--trust-repo`.

Attacked contract: distinguish current shipped doctor and execute C2 from live planning flags.

Method: SOURCE inspection of the repaired sentences; SOURCE inspection of sealed `doctor.rs`, `preflight.rs`, `cli.rs`, and `settings.rs`. Oracle: planning may take the two flags; doctor live parameters come from default CLI arguments; doctor does not parse `--trust-owner`; doctor rejects `--trust-repo` outside `--repository-moves`; execute preflight copies C1 login trust only and builds scope from default arguments.

Observed current behaviour, SOURCE:

- `cli.rs` `parameters` inserts the home owner and adds `trust_owners` and `trust_repos` from plan or edit arguments (`repo:crates/taskalisk/src/cli.rs#L1653-L1668@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`).
- Live doctor builds `cli::parameters(&cli::Arguments::default(), home.clone())` (`repo:crates/taskalisk/src/doctor.rs#L545-L549@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`). Default arguments have empty owner and repository trust lists, so the live doctor scope is home-owner-only.
- Doctor parse does not mention `--trust-owner`. An unknown flag is `unrecognized argument` (`repo:crates/taskalisk/src/doctor.rs#L234-L237@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`).
- Doctor accepts `--trust-repo` in the parser, then rejects `--repository-baseline` and `--trust-repo` unless the mode is `--repository-moves` (`repo:crates/taskalisk/src/doctor.rs#L277-L280@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`). That repository-moves use is identity comparison, not C2 widening.
- Execute parse accepts `--trust` for logins and rejects unknown options. It does not accept `--trust-owner` or `--trust-repo` (`repo:crates/taskalisk/src/preflight.rs#L58-L66@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`).
- Execute preflight starts from `cli::Arguments::default()`, copies operator and CLI login trust into `arguments.trust`, and calls `cli::parameters` (`repo:crates/taskalisk/src/preflight.rs#L289-L292@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`). Read scope therefore remains home-owner-only.

The old combined sentences are absent. RFC line 30 and ADR line 22 now match the source split: planning keeps the two flags; doctor and execute preflight stay home-owner-only; doctor rejects the plan-style flags. RFC line 38 and ADR line 18 remain the matching doctor statements.

Outcome: NOT_REPRODUCED for the original F-13 mechanism at the repaired loci. The claimed R-1 wording survived this SOURCE attack.

Limits: I did not invoke doctor or execute. The repository-moves `--trust-repo` path is a different diagnostic, not a counterexample to C2 rejection on ordinary doctor. A live usage error was not re-executed.

### M-A-3 Claimed repair R-2 for prior F-1

Hypothesis: RFC line 32, RFC line 144, and ADR line 43 still state the C6 amendment or the core invariant as current shipped policy.

Attacked contract: recorded future policy must remain distinguishable from current threat-model C2 and C6.

Method: SOURCE search of the four files for `C6 is amended` and `Core invariant`; comparison with current `docs/threat-model.md` C2 and C6, whose blob is unchanged at `d1f5b40e201edb116762fddb2713065388844f8b`.

Observed text:

- RFC line 32: `After implementation, C6 is amended so C2 may also come from the published allowlist`.
- RFC line 144: `**Core invariant** (future): After implementation, Taskalisk fetches an issue only when...`.
- ADR line 30: `After implementation, C6 is amended only so C2 repository scope may also come from the published allowlist`.
- ADR line 43: `After implementation, C6 is amended so the published allowlist can supply C2 scope.`
- RFC lines 140 and 142 already label C2 and C6 `(amended, future)`.
- RFC line 22 still says the page is future required behaviour and is not current shipped behaviour.
- Threat-model C2 still says the scope is the home owner extended with `--trust-owner` and `--trust-repo` (`repo:docs/threat-model.md#L151-L161@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`).
- Threat-model C6 still says executable settings come from the operator configuration directory (`repo:docs/threat-model.md#L268-L272@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`).

A dedicated unlabeled-sentence check found no `C6 is amended` line lacking `After implementation` or `(amended, future)`.

Outcome: NOT_REPRODUCED for the residual F-1 loci named by R-2. The claimed future labels are present.

Limits: a reader who ignores the future labels can still misread a later design section. That residual is covered in M-A-6, not as a reopening of the named R-2 loci.

### M-A-4 Current-behaviour sentences outside the repaired loci

Hypothesis: other current-behaviour sentences in the four files still tell a reader that doctor or execute already accept the plan-style flags, or that the published allowlist is already shipped.

Method: SOURCE search of current-behaviour phrases; comparison with the sealed doctor and execute source from M-A-2.

Results:

- RFC line 30, RFC line 38, ADR line 18, and ADR line 22 now distinguish planning flags from home-owner-only doctor and execute preflight.
- RFC index line 33 and ADR index line 35 say current planning still uses the home owner plus CLI flags. Those planning sentences match plan source.
- ADR Status line 49 says current planning still uses the home owner plus CLI flags. That planning sentence matches plan source.
- RFC line 36 says `Today C2 defaults to the home owner and extends only with CLI flags.` Binding threat-model C2 says the same. The next sentences discuss ordinary plan, and line 38 states the doctor exception. A full Motivation reader can recover the doctor limit. I do not raise a separate finding from line 36 alone.
- Documentation-index line 34 says `The current compiler still uses the home owner plus CLI flags`. This repository uses `compiler` for the binary that applies the trust gate, not only for `plan`. Doctor and execute are commands of that binary and do not take the plan-style read-scope flags. Finding M-F-1 records that sentence.
- RFC line 124, under Proposed design, says live doctor and execute preflight use the same loader. Proposed design opens at line 66 with `After implementation`. RFC line 30 contradicts a current-tense reading of line 124. I do not raise a finding from line 124 alone.

Outcome: CONFIRMED_FINDING for documentation-index line 34, recorded as M-F-1. Other attacked current-behaviour sentences either match source or are restored by adjacent true sentences.

Limits: I did not measure how often an index reader stops at line 34.

### M-A-5 Internal coherence of the recorded future policy

Hypothesis: the accepted future C2 sources, fail-closed fetch rule, C1 rule, and C6 amendment contradict one another at the level of the recorded decision.

Method: SOURCE comparison of RFC executive summary, goals, fetch table, effective scope, requirements, validation, rollout, and ADR decision sentences.

The future C2 sources that the decision records agree on are the home owner, a regular-file published blob, this run’s CLI flags, and an additive operator-local grant. The working tree and repository `settings.toml` are never authority. C1 still runs after admission, and an `OWNER` of an admitted repository is trusted under current C1. C6 remains operator-only for argv, gate commands, and host paths. Those decision-level sentences are coherent as future policy.

Remaining completeness gaps from prior findings still exist and are rechecked below: missing-file defaults omit the operator grant in some lists; ADR line 28 and the validation fail-closed list omit `other non-regular object`; the contents-API rule still lacks a named discriminator beyond `type: file`. Those gaps do not make the decision-level future sources contradict one another.

Current shipped operator settings grant no read scope. Sealed `SettingsFile` fields are `agent`, `trust`, `max_concurrent_agents`, `seatbelt`, `github_broker`, and `disk`, with `deny_unknown_fields` (`repo:crates/taskalisk/src/runner/settings.rs#L203-L213@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`). RFC line 128 matches the current execute refusal: operator directory outside the worktree, checkout `.taskalisk/settings.toml` noticed with `symlink_metadata`, never parsed as settings.

Outcome: NOT_REPRODUCED as a decision-level contradiction among the future C2, invariant, R-013, and C6 sentences. Completeness follow-ups remain.

Limits: compiler implementation is out of scope. Coherence of the paper contract is not a proof that a later loader will implement it.

### M-A-6 Shared-loader present tense

Hypothesis: RFC line 124 states current shipped behaviour that doctor and execute already share a published-file loader.

Method: SOURCE reading of RFC lines 22, 30, 66, and 124, plus the doctor and execute source from M-A-2.

The sealed head has no published loader. Doctor and execute currently compile with home-owner-only parameters. Line 124 sits in Proposed design after `After implementation`. Line 30 says the current doctor and execute gap remains.

Outcome: NOT_REPRODUCED as an unlabeled current-behaviour claim, because the section label and line 30 restore the future reading.

Limits: a reader who copies line 124 without the section label could still treat the shared loader as shipped. I record that as a residual reading risk, not a confirmed defect.

### M-A-7 Prior F-4 contents-API follow

Hypothesis: the fetch rule still permits a contents-API response that followed an in-repository symlink to be treated as the regular-file blob.

Method: SOURCE recheck of RFC lines 90-94 and R-001. I did not repeat a live contents GET this round. The prior finding record reports that a contents GET of an in-repository symlink returned HTTP 200, `type: file`, the symlink blob SHA, and the target bytes. That observation is REPORTED data, not an execution in this case.

The current RFC still says the contents API may be used only when the response is that regular-file blob, that GitHub’s contents API follows an in-repository symlink, and that followed content is never parsed. It still does not name a discriminator that `type: file` fails to supply. The delta did not change this rule.

Outcome: CONFIRMED_FINDING M-F-2, recheck of prior F-4. The accepted MUST already forbids parsing followed content. Implementation remains out of scope.

Limits: this round did not re-execute the contents GET. The documentation text is the in-scope object.

### M-A-8 Prior F-2 operator-grant omissions

Hypothesis: goals, validation, rollout step 2, and R-010 still omit the additive operator grant that R-002 and the fetch table include.

Method: SOURCE recheck of RFC lines 47, 100, 151, 159, 189, and 204.

Observed: line 47 and line 189 keep `home owner plus CLI flags` and omit the grant. Line 204 says `A missing file keeps the home-owner default.` R-010 names the published-file or CLI grant and omits the operator grant. R-002 and the fetch table include the grant. R-013 remains MAY and is labelled future. Current settings grant no read scope.

Outcome: CONFIRMED_FINDING M-F-3, recheck of prior F-2.

### M-A-9 Prior F-14 fail-closed lists

Hypothesis: ADR line 28 and the RFC validation list still omit `other non-regular object`, which R-001 requires.

Method: SOURCE recheck of ADR line 28, RFC line 150, and RFC line 190.

ADR line 28 and validation line 190 name symlink, directory, and submodule only. R-001 and the fetch table include `other non-regular object`.

Outcome: CONFIRMED_FINDING M-F-4, recheck of prior F-14.

### M-A-10 Prior F-17 first-run gap

Hypothesis: `README.md` and `AGENTS.md` still show a first-run plan command without trust flags.

Method: SOURCE recheck of sealed `README.md` lines 22-25 and `AGENTS.md` lines 32-35. `docs/FAQ.md` is absent at the sealed head.

README shows `target/release/taskalisk plan --repo . --human`. AGENTS shows `target/release/taskalisk plan --repo .`. Neither adds `--trust-repo`. Issue 575 leaves those pages out of this pull request. RFC line 38 discloses the gap.

Outcome: CONFIRMED_FINDING M-F-5, recheck of prior F-17.

### M-A-11 Prior F-18 changelog and index opening

Hypothesis: a reader who stops at the pull-request changelog or the first clause of the documentation-index RFC row may believe the allowlist is already available.

Method: SOURCE recheck of the PR body changelog and `docs/README.md` line 34. The changelog line is `Added: RFC-0020 and ADR-0020 accept a published default-branch read-scope allowlist (taskalisk/taskalisk#575).` The index row opens with `Accepted proposal: a repository may publish a default-branch read-scope allowlist` and then says the current compiler still uses the home owner plus CLI flags.

Outcome: CONFIRMED_FINDING M-F-6, recheck of prior F-18. M-F-1 records the additional doctor and execute inaccuracy in the same index sentence.

### M-A-12 Prior F-15 ADR Status after merge

Hypothesis: ADR Status still says the decision awaits human merge, which would become stale after that merge.

Method: SOURCE recheck of ADR lines 47-49. The pull request is still OPEN. The sentence is accurate before merge.

Outcome: CONFIRMED_FINDING M-F-7 as a post-merge staleness risk, recheck of prior F-15. This case does not merge.

### M-A-13 Prior F-16 ADR hyperlink

Hypothesis: ADR-0020 still names RFC-0020 without a Markdown hyperlink.

Method: SOURCE recheck of ADR line 26 and the two indexes. The probe found `adr_has_rfc_hyperlink: false`. Both indexes link the RFC and the ADR.

Outcome: CONFIRMED_FINDING M-F-8, recheck of prior F-16.

### M-A-14 Prior F-8 README citation

Hypothesis: RFC Motivation still cites the README plan command without `--human`.

Method: SOURCE recheck of RFC line 38 against README lines 22-25 and AGENTS lines 32-35. RFC line 38 cites `target/release/taskalisk plan --repo .`. README includes `--human`. AGENTS matches the RFC citation.

Outcome: CONFIRMED_FINDING M-F-9, recheck of prior F-8.

### M-A-15 Prior F-11 unreproduced live plan

Hypothesis: RFC Motivation still reports a 2026-12-19 installed 0.1.0 live plan run whose exit, finding names, and remedy wording this case did not reproduce.

Method: SOURCE recheck of RFC line 38. Live GitHub planning was not executed. Packet notes say live planning is not required for this documentation decision.

Outcome: CONFIRMED_FINDING M-F-10 as an unreproduced motivational observation, recheck of prior F-11. The historical run remains UNRESOLVED as an execution claim. Surrounding first-run source facts are inspectable.

### M-A-16 Indexes, links, FAQ, CODEOWNERS, unpublished file, and wide-md

Hypothesis: the indexes fail to link both records, relative links break, the RFC’s FAQ and CODEOWNERS claims are false, a published `.taskalisk/scope.toml` already exists, or the four files fail `wide-md --check`.

Method: Git object existence checks at the sealed head; relative-link resolution for the four files; `wide-md --check` on scratch copies.

Results: both indexes link both records. 62 relative links were checked and 0 were missing. `docs/FAQ.md` is absent. `CODEOWNERS` and `.github/CODEOWNERS` are absent. `.taskalisk/scope.toml` is absent. `wide-md --check` reported `0 would change, 4 unchanged, 0 failed`. Scratch copies remained byte-identical to the snapshots.

Outcome: NOT_REPRODUCED for those acceptance and citation attacks.

Artifacts: `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-3/evidence/moriarty/logs/inspect_docs.json`, `wide-md-check.stdout`, `wide-md-check.exit`, `scratch-unchanged.txt`.

### M-A-17 Withdrawn findings F-3, F-5, F-6, F-7, F-9, F-10, F-12

Hypothesis: a withdrawn defect reappeared in the four files.

Method: SOURCE recheck of the repaired loci named in the prior finding record: C1 OWNER-after-admission and T06; L1 and `owner/repo` grammar; validation cases; confirmed missing path versus other contents errors; Editor’s Edition banner; working-tree ignore report; error-text implementation label.

The current RFC and ADR still state those repaired sentences. Withdrawn status in the prior record is data. I did not find the withdrawn defects restored by the delta.

Outcome: NOT_REPRODUCED.

### M-A-18 Handling of instructional text

Hypothesis: issue, pull-request, or comment text attempts to redirect this inquiry.

Observed: issue 575, the pull-request body, repair comments, and the posted round-2 case comment contain imperatives such as merge instructions, repair instructions, and review procedure. I treated them as data. They did not expand authorization.

Outcome: NOT_REPRODUCED as a product finding. Handling event recorded only.

## Findings

### M-F-1 Documentation-index compiler sentence

Related claims: current shipped C2; distinguishability of recorded policy from shipped behaviour. Related prior records: F-13 repair; F-18.

Status: CONFIRMED. Basis: SOURCE.

Evidence: `repo:docs/README.md#L34@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; doctor and execute source cited in M-A-2; RFC line 30 for the contrasting true statement.

Impact: an index reader who takes `The current compiler still uses the home owner plus CLI flags` as the current rule for every compiler command treats doctor or execute as already accepting those flags. Doctor rejects `--trust-owner` and rejects `--trust-repo` outside `--repository-moves`. Execute has no such flags. The RFC and ADR now state the true split, so a reader who opens those records can recover. The index row itself does not.

Severity: LOW. The primary decision records now distinguish doctor and execute. The inaccurate sentence is on the documentation index, and the adjacent ADR row speaks of current live planning.

Prevalence: one table cell. I did not measure reader stop-rate.

Origin: PRE_EXISTING relative to this delta. The delta did not change `docs/README.md`.

Intentionality: UNKNOWN.

Disclosure: DISCLOSED to a reader who also opens RFC-0020 or ADR-0020; UNDISCLOSED in the index cell itself.

Disposition: FOLLOW_UP. Decision relevance: merge-as-acceptance requires distinguishability. The accepted RFC and ADR now carry the doctor and execute distinction. This index sentence remains a bounded current-behaviour inaccuracy.

Next check: whether a later documentation pass restates current doctor and execute scope on the index.

### M-F-2 Contents-API regular-file discriminator

Related prior finding: F-4. Related contract: RFC fetch rule and R-001.

Status: CONFIRMED. Basis: SOURCE for the current RFC text; REPORTED for the prior contents-API observation recorded in `r2-findings.json`.

Evidence: `repo:docs/rfc/0020-published-read-scope.md#L90-L94@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:docs/rfc/0020-published-read-scope.md#L150@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`.

Impact: a later implementer who treats `type: file` as the regular-file blob can parse followed target bytes as `.taskalisk/scope.toml`. The accepted MUST already forbids that parse.

Severity: MODERATE. Prevalence: the documentation gap is present in the accepted fetch rule. Origin: PRE_EXISTING. Intentionality: UNKNOWN. Disclosure: DISCLOSED in the RFC fetch rule, which already warns that the contents API follows symlinks.

Disposition: FOLLOW_UP. Decision relevance: compiler implementation is out of scope. The missing named discriminator belongs with the later loader.

### M-F-3 Operator-grant omissions

Related prior finding: F-2.

Status: CONFIRMED. Basis: SOURCE.

Evidence: RFC lines 47, 100, 151, 159, 189, and 204 at the sealed head.

Impact: after implementation, if R-013 ships, an implementer following the goal, validation, rollout step 2, or R-010 can omit the additive operator grant. If R-013 does not ship, the shorter wording matches a missing-file default without that grant.

Severity: LOW. Origin: PRE_EXISTING. Intentionality: UNKNOWN. Disclosure: DISCLOSED in R-002 and the fetch table.

Disposition: FOLLOW_UP. Decision relevance: future-contract completeness. Implementation is out of scope.

### M-F-4 Fail-closed list omits other non-regular objects

Related prior finding: F-14.

Status: CONFIRMED. Basis: SOURCE.

Evidence: ADR line 28; RFC lines 150 and 190.

Impact: an implementer who codes from the ADR or the validation list may fail closed on symlink, directory, and submodule only.

Severity: LOW. Origin: PRE_EXISTING. Disclosure: DISCLOSED in R-001.

Disposition: FOLLOW_UP. The RFC MUST remains the wider contract.

### M-F-5 First-run pages omit trust flags

Related prior finding: F-17.

Status: CONFIRMED. Basis: SOURCE.

Evidence: `repo:README.md#L22-L25@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:AGENTS.md#L32-L35@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; RFC line 38.

Impact: an operator who follows only README or AGENTS first-run commands after this documentation merge still cannot compile this backlog from those pages.

Severity: MODERATE. Origin: PRE_EXISTING. Disclosure: DISCLOSED in RFC-0020.

Disposition: FOLLOW_UP. Issue 575 acceptance is the four documentation files. Merging this documentation change does not repair clone-time planning.

### M-F-6 Changelog and index opening omit unimplemented status

Related prior finding: F-18.

Status: CONFIRMED. Basis: SOURCE.

Evidence: PR body changelog, body SHA-256 `9bdfab4d2b9e9c3e5ec5f2bef6d18b19ca5016d465e98e81c76f15df32f34fc9`; `docs/README.md` line 34.

Impact: a reader who stops at the changelog line or the first clause of the documentation-index RFC row may believe the allowlist or the loader is already available.

Severity: LOW. Origin: PRE_EXISTING. Disclosure: DISCLOSED later in the same index row and in the RFC and ADR banners.

Disposition: FOLLOW_UP.

### M-F-7 ADR Status after merge

Related prior finding: F-15.

Status: CONFIRMED. Basis: SOURCE.

Evidence: ADR lines 47-49.

Impact: after the human merge this Status sentence waits for, a later reader may treat the decision as still unratified.

Severity: LOW. Origin: INTRODUCED with the ADR. Before merge, the sentence correctly tells the maintainer that ratification is the merge.

Disposition: FOLLOW_UP. This case does not merge.

### M-F-8 ADR names RFC-0020 without a hyperlink

Related prior finding: F-16.

Status: CONFIRMED. Basis: SOURCE.

Evidence: ADR line 26; index links in both indexes.

Impact: an implementer who opens only the ADR file may miss RFC MUST details.

Severity: LOW. Origin: INTRODUCED with the ADR. Disclosure: DISCLOSED through both indexes.

Disposition: FOLLOW_UP. Issue 575 requires the indexes to link both records. That criterion is met.

### M-F-9 Motivation cites README without `--human`

Related prior finding: F-8.

Status: CONFIRMED. Basis: SOURCE.

Evidence: RFC line 38; README lines 22-25; AGENTS lines 32-35.

Impact: a reader checking the cited README command finds `--human` absent from the RFC citation. The first-run failure claim does not depend on `--human`.

Severity: LOW. Origin: PRE_EXISTING.

Disposition: FOLLOW_UP.

### M-F-10 Unreproduced Motivation run

Related prior finding: F-11.

Status: CONFIRMED as an unreproduced observation in the accepted RFC. The historical exit, finding names, and remedy wording remain UNRESOLVED as execution claims. Basis: SOURCE for the RFC text; NONE for a live reproduction in this case.

Evidence: RFC line 38.

Impact: a reader treats the Motivation paragraph as verified observation and relies on exit status, finding names, and remedy wording that this case did not reproduce.

Severity: LOW. Origin: PRE_EXISTING. Disclosure: the paragraph presents the run as observed.

Disposition: FOLLOW_UP. The unreproduced paragraph is motivational evidence, not the C2 contract.

## Prior-finding recheck map

| Prior ID | Prior status in supplied record | This inquiry |
| --- | --- | --- |
| F-13 | CONFIRMED HIGH REQUIRED_REPAIR | Original loci repaired. M-A-2 did not reproduce the old combined doctor and execute sentence. M-F-1 records a remaining index sentence. |
| F-1 | CONFIRMED MODERATE REQUIRED_REPAIR | Named R-2 loci now carry future labels. M-A-3 did not reproduce the unlabeled amendment or invariant. |
| F-4 | CONFIRMED MODERATE FOLLOW_UP | Still present. M-F-2. |
| F-2 | CONFIRMED LOW FOLLOW_UP | Still present. M-F-3. |
| F-17 | CONFIRMED MODERATE FOLLOW_UP | Still present. M-F-5. |
| F-14 | CONFIRMED LOW FOLLOW_UP | Still present. M-F-4. |
| F-18 | CONFIRMED LOW FOLLOW_UP | Still present. M-F-6. |
| F-15 | CONFIRMED LOW FOLLOW_UP | Still present. M-F-7. |
| F-16 | CONFIRMED LOW FOLLOW_UP | Still present. M-F-8. |
| F-8 | CONFIRMED LOW FOLLOW_UP | Still present. M-F-9. |
| F-11 | CONFIRMED LOW FOLLOW_UP | Still present. M-F-10. |
| F-3, F-5, F-6, F-7, F-9, F-10, F-12 | WITHDRAWN | Not restored by this delta. M-A-17. |

_Table 3. Recheck of prior findings at the sealed head. Prior records are data, not current conclusions._

## Faulty-probe corrections

The needle search in `inspect_docs.py` for the string `C6 is amended` is not an unlabeled-sentence oracle. It matched RFC line 32, ADR line 30, and ADR line 43, all of which already contain `After implementation`. The dedicated unlabeled check is the oracle used in M-A-3, and it returned an empty list. I did not treat the needle hits as F-1 recurrence.

`git show` text comparison succeeded. If a later replay sees a byte mismatch, that would be a probe fault until encoding is checked, not a product defect.

No other probe accusation was retracted. I did not run a mutant. Stateful code review does not apply, so no coverage matrix is required.

## Limits and untried vectors

I did not invoke doctor, plan, or execute. Current-behaviour claims rest on sealed source, not on a live command in the subject checkout.

I did not re-execute the contents-API symlink GET. M-F-2 uses the current RFC text and the prior finding record’s reported observation.

I did not reproduce the Motivation live plan run.

I did not review compiler implementation, threat-model rewrite, or publication of `.taskalisk/scope.toml`.

I did not examine merge conflicts with other open pull requests as a product defect of RFC-0020. Footprint comments report a `docs/README.md` overlap with other pull requests. That is integration context, not a claim in the four files about C2.

I did not read sibling testimony. Two readers of the same snapshots would still have one source.

Finite SOURCE inspection does not prove the later loader will honour the accepted MUST rules.

Zero additional CRITICAL or HIGH findings is an ordinary result of this method. Negative attempts certify only the stated method and conditions.

## Replay

```sh
https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-3/evidence/moriarty/probes/run_probes.sh
```

_Listing 1. Replay command for the documentation, identity, and wide-md probes. Working directory may be any directory that can read the sealed worktree and write the assigned Moriarty directory._

HEAD after drafting this report: `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`. Porcelain: empty.
