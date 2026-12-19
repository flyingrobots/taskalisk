# HOLMES — baker-street-pr-577-r3

Phase: initial inquiry. Voice: plain. This report does not issue the Agency decision, a Repair Menu, or a decision check.

## Reading and execution basis

- Case: `baker-street-pr-577-r3`. Round 3. Review basis: `DELTA_ANCESTOR` from `2c22f8fbfbbf1975109a1cb547da3297700176fa` to `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`.
- Packet: `$TMPDIR/…`, SHA-256 `724515933e65a393f17096ba813295a075adda3d2b9584c3dfb22e879aaabd0f`. Header: `$TMPDIR/…`, SHA-256 `e22b931fa0141cd75dac255205ef4113bc1837b597ca33eddcdfd468c42f5329`.
- Subject worktree, read-only: `~/git/taskalisk-wt-rfc-0020`. HEAD before inquiry `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; porcelain empty. HEAD after inquiry the same; porcelain empty.
- `~/git/taskalisk` was not opened.
- Snapshots under `$TMPDIR/…` matched the sealed worktree bytes for the four documentation files, `docs/threat-model.md`, `README.md`, `AGENTS.md`, doctor/preflight/cli/settings sources, `skills/taskalisk/SKILL.md`, and `crates/issue-dag-core/src/reference.rs`.
- Sealed blobs: RFC `143323855965f0f772fb1014abb1fe54a0af406e`; ADR `07daca88a61ff297c4f3f9bdadd51570c2aae53f`; RFC index `9b52572fc91d1f8f36d0015f073b402f8bc92609`; docs index `318564b9520696fc6ebc5035f63af1b1b3635566`; threat model `d1f5b40e201edb116762fddb2713065388844f8b`.
- Delta file `$TMPDIR/…` SHA-256 `a8b7b79de0e5189b06bd953c3bda8333c677d56c297270ec1372cefa3793eaf1` matched `git diff` of the two heads. The delta changes only `docs/rfc/0020-published-read-scope.md` and `docs/decisions/0020-published-read-scope.md`. Base-to-head also includes the two indexes.
- Prior finding records: `$TMPDIR/…`, SHA-256 `4b51e8357a4c48788592a74f3a897d36fcd63d7d0c1a7573d9a5511f03a42db8`. Treated as data for recheck, not as current conclusions. `$TMPDIR/…` was not read. Round-1 and round-2 investigator directories were not read. Sibling r3 directories were not read.
- GitHub CLI used only with `HOME=~ XDG_CONFIG_HOME=~/.config XDG_STATE_HOME=~/.local/state GH_CONFIG_DIR=~/.config/gh`. Live PR head remained `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`. PR body SHA-256 `9bdfab4d2b9e9c3e5ec5f2bef6d18b19ca5016d465e98e81c76f15df32f34fc9` matched the seal. Issue, PR, and comment text were treated as data.
- Writes stayed under `$TMPDIR/…`.
- Compiler sources named above are identical at the PR base and the sealed head. Threat-model bytes are identical at base and head.
- Installed binary used for usage probes: `~/.local/bin/taskalisk`, version `0.1.0`. That binary’s doctor usage text omits `--require-size-below` and `--issue-transfers`, which the sealed `doctor.rs` lists. Usage-probe results for `--trust-owner` and `--trust-repo` matched the sealed source. Live doctor and execute scope construction was inspected in sealed source, not by a live GitHub compile.
- Author claims that `python3 -m unittest discover -s tests` passed were not re-executed.
- The 2026-12-19 installed-binary live plan described in RFC Motivation was not reproduced. Live GitHub planning was not required for this documentation decision.
- A public round-2 Baker Street comment exists on the pull request. Its body was not used as current authority.

### Artifacts preserved here

- Delta replay: `probe-git-delta.diff`
- Source extracts: `probes/source-extracts.txt`
- CLI probes: `probes/doctor-help.*`, `probes/doctor-trust-owner.*`, `probes/doctor-trust-repo-no-moves.*`, `probes/doctor-trust-repo-with-moves-help-parse.*`, `probes/execute-trust-owner.*`, `probes/execute-trust-repo.*`, `probes/plan-help.*`, cwd `probes/cli-cwd`
- `wide-md --check` on scratch copies: `probes/wide-md.*`
- Contents API symlink probe: `probes/contents-symlink.raw`, `probes/contents-symlink.headers.txt`, `probes/contents-symlink.summary.json`
- Live GitHub copies: `github/pr-577-live.json`, `github/issue-575-live.json`, `github/pr-577-comments-live.json`, `github/pr-body.sha256`

## Claims

### H-C-1
- Proposition: The sealed worktree HEAD is `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` and porcelain is empty.
- Asserting source: case header sealed basis.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `git rev-parse HEAD` and `git status --porcelain` before and after the inquiry.
- Reasoning: Both checks returned the sealed head and empty porcelain.
- Limits: This is the local worktree at inquiry time.

### H-C-2
- Proposition: `docs/rfc/0020-published-read-scope.md` at the sealed head is titled and marked as the accepted Editor’s Edition of RFC-0020, with `status: accepted` and `stage: accepted`.
- Asserting source: issue 575 acceptance; RFC frontmatter and line 22.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/rfc/0020-published-read-scope.md#L1-L22@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: The file names RFC-0020, says Editor’s Edition, and records accepted status.
- Limits: Acceptance by merge is a later human act. This claim is about the recorded page.

### H-C-3
- Proposition: `docs/decisions/0020-published-read-scope.md` records ADR-0020 accepting RFC-0020 Editor’s Edition.
- Asserting source: issue 575 acceptance; ADR lines 24–26.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/decisions/0020-published-read-scope.md#L1-L26@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: The Decision section says “Accept RFC-0020 (Editor’s Edition).”
- Limits: Status still says awaiting human merge.

### H-C-4
- Proposition: The RFC index and the documentation index link both RFC-0020 and ADR-0020.
- Asserting source: issue 575 acceptance.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/rfc/README.md#L33@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:docs/README.md#L34-L35@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: Both indexes contain Markdown links to the two files.
- Limits: ADR-0020 itself still names RFC-0020 without a file hyperlink. See H-F-8.

### H-C-5
- Proposition: The pull request changes only the four documentation files named by issue 575.
- Asserting source: issue 575 scope; PR file list.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `git diff --name-only 1b79921cbface19a81bad31c3d99b7a328f611c4 1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: The four paths are exactly the issue scope.
- Limits: Index rows existed as additions relative to base; the round-3 delta itself changes only the RFC and ADR.

### H-C-6
- Proposition: At the sealed head, current live planning uses the home owner plus `--trust-owner` and `--trust-repo`.
- Asserting source: RFC line 30; ADR line 22.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:crates/taskalisk/src/cli.rs#L112-L113@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:crates/taskalisk/src/cli.rs#L519-L529@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:crates/taskalisk/src/cli.rs#L1653-L1668@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:docs/threat-model.md#L151-L161@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: Plan accepts those flags and builds `read_scope` from the home owner plus those flags. Threat-model C2 states the same shipped rule.
- Limits: A live plan was not executed in this inquiry.

### H-C-7
- Proposition: At the sealed head, live doctor and execute preflight still build a home-owner-only C2 scope.
- Asserting source: RFC line 30; ADR lines 18 and 22.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:crates/taskalisk/src/doctor.rs#L545-L549@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:crates/taskalisk/src/preflight.rs#L289-L292@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:crates/taskalisk/src/cli.rs#L1653-L1668@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: Live doctor calls `cli::parameters` with default arguments. Execute preflight copies C1 login trust only, then calls `cli::parameters`. Default arguments contribute no `trust_owners` or `trust_repos`, so `parameters` inserts only the home owner.
- Limits: Source inspection, not a live compile. Issue `#545` is cited by the RFC; that issue body was not fetched.

### H-C-8
- Proposition: Ordinary live doctor rejects `--trust-owner`, and rejects `--trust-repo` unless `--repository-moves` is set.
- Asserting source: RFC line 30 and ADR line 22, “Doctor rejects the plan-style flags”; RFC line 38, “rejects the plan-style flag”.
- Assessment: SUPPORTED for the ordinary live-doctor case. The unqualified wording is broader than the implementation.
- Basis: SOURCE, EXECUTED
- Evidence: `repo:crates/taskalisk/src/doctor.rs#L147@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:crates/taskalisk/src/doctor.rs#L203-L206@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:crates/taskalisk/src/doctor.rs#L234-L237@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:crates/taskalisk/src/doctor.rs#L277-L280@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; probes `doctor-trust-owner` exit 3, `doctor-trust-repo-no-moves` exit 3, `doctor-trust-repo-with-moves-help-parse` exit 0.
- Reasoning: `--trust-owner` is unrecognized. `--trust-repo` belongs to `--repository-moves`. Installed `0.1.0` reproduced those two ordinary rejections. With `--repository-moves --repo ... --trust-repo ... --help`, parse succeeded far enough to print help.
- Limits: The `--help` combination did not run the repository-moves diagnostic. See H-F-1.

### H-C-9
- Proposition: Execute has no `--trust-owner` or `--trust-repo` flags.
- Asserting source: RFC line 30, execute preflight home-owner-only scope.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:crates/taskalisk/src/preflight.rs#L58-L66@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; probes `execute-trust-owner` and `execute-trust-repo`, both exit 3 with “unknown execute option”.
- Reasoning: Execute accepts `--trust` for C1 logins and rejects the plan-style C2 flags.
- Limits: Installed `0.1.0` binary, not a binary built from the sealed head.

### H-C-10
- Proposition: Current shipped operator settings do not grant read scope.
- Asserting source: RFC line 116; ADR line 22; R-013.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:crates/taskalisk/src/runner/settings.rs#L205-L212@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: `SettingsFile` admits agent, trust logins, concurrency, seatbelt, broker, and disk. It denies unknown fields. No read-scope grant exists.
- Limits: This is the sealed compiler, which matches the PR base.

### H-C-11
- Proposition: Threat-model C2 and C6 at the sealed head remain the current binding text, and this pull request does not rewrite them.
- Asserting source: RFC line 30; ADR line 22; issue 575 out of scope.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: threat-model blob `d1f5b40e201edb116762fddb2713065388844f8b` at base and head; `repo:docs/threat-model.md#L151-L161@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:docs/threat-model.md#L268-L272@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: C2 still names home owner plus the two flags. C6 still requires executable settings from the operator directory.
- Limits: C6 is marked planned. The RFC treats current C6 as binding until a later threat-model update.

### H-C-12
- Proposition: Claimed repair R-1 holds at the sealed head: RFC line 30 and ADR line 22 keep live planning on the home owner plus the two flags, and state live doctor and execute preflight as home-owner-only.
- Asserting source: prior repair record R-1; author comment on head `1a8cea36`.
- Assessment: SUPPORTED for the C2 current-behaviour distinction that prior F-13 required. The added “Doctor rejects the plan-style flags” clause is separately assessed in H-C-8 and H-F-1.
- Basis: SOURCE, EXECUTED
- Evidence: delta hunks for RFC line 30 and ADR line 22; H-C-6 through H-C-9.
- Reasoning: The round-2 misstatement that doctor and execute already use the planning flags is gone. The remaining current-behaviour sentences match inspected doctor and execute scope construction.
- Limits: Indexes still describe current planning or the current compiler, not doctor. That is accurate for those named commands.

### H-C-13
- Proposition: Claimed repair R-2 holds: RFC line 32, RFC line 144, and ADR line 43 label the C6 amendment and the core invariant as future.
- Asserting source: prior repair record R-2.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/rfc/0020-published-read-scope.md#L32@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:docs/rfc/0020-published-read-scope.md#L144@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:docs/decisions/0020-published-read-scope.md#L43@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; also ADR line 30.
- Reasoning: Each named sentence now carries “After implementation” and/or “(future)”. Policy amendments remain deferred until the later threat-model update.
- Limits: Nearby present-tense C1 sentences remain present tense because they describe current C1.

### H-C-14
- Proposition: The recorded RFC-0020 / ADR-0020 policy is internally coherent as future required behaviour, and distinguishable from current shipped behaviour, on the loci changed by this delta.
- Asserting source: merge-as-acceptance criterion in the case header.
- Assessment: SUPPORTED for the changed loci. Residual follow-up gaps remain in unchanged loci. See findings.
- Basis: SOURCE, INFERENCE
- Evidence: RFC lines 22, 30, 32, 38, 136–144; ADR lines 18, 22, 30, 38, 43, 45, 49; H-C-6 through H-C-13.
- Reasoning: The pages now say the design is future, keep current threat-model C2 and C6 binding, and distinguish current planning flags from current doctor and execute home-owner-only scope.
- Limits: Coherence of the future contract still has the completeness gaps recorded as follow-ups. Those gaps do not restore the prior HIGH current-behaviour misstatement.

### H-C-15
- Proposition: Prior finding F-4 remains true at the sealed head: GitHub contents `type: file` does not distinguish a followed in-repository symlink response.
- Asserting source: prior F-4 record; RFC lines 90–94.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `git ls-files -s` mode `120000` for `skills/taskalisk/references/threat-model.md`; symlink blob `e342fe32cd52e4e5c719fd2697e8a4e31b47fd17` whose bytes are `../../../docs/threat-model.md`; contents GET at the sealed head returned HTTP success JSON with `type: file`, `sha` equal to the symlink blob, `size` 41441, and decoded SHA-256 equal to `docs/threat-model.md`. Summary: `probes/contents-symlink.summary.json`.
- Reasoning: The RFC already forbids parsing followed content and says the followed `sha` is not the published digest. It still permits the contents API when the response is “that regular-file blob.” `type: file` is also returned for this followed symlink.
- Limits: One path on this repository. Implementation of the loader is out of scope.

### H-C-16
- Proposition: Prior finding F-2 remains: some future-scope sentences omit the additive operator grant that other sentences include.
- Asserting source: prior F-2 record.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: RFC lines 47, 100, 113–116, 132, 151, 159, 162, 189, 204. The delta did not touch these lines.
- Reasoning: Effective scope, R-002, the fetch table, and error text include the grant. Goals, validation, rollout step 2, and R-010 omit it.
- Limits: R-013 is MAY and labelled future. Current shipped settings grant no read scope.

### H-C-17
- Proposition: RFC Motivation still reports a 2026-12-19 installed `0.1.0` live plan whose exit, finding names, and remedy wording this inquiry did not reproduce.
- Asserting source: RFC line 38; prior F-11.
- Assessment: UNRESOLVED for the historical run. SUPPORTED that the paragraph remains and that surrounding first-run source facts are inspectable.
- Basis: SOURCE
- Evidence: `repo:docs/rfc/0020-published-read-scope.md#L38@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `README.md` and `AGENTS.md` first-run commands; no FAQ path at the sealed head.
- Reasoning: The installed binary is `0.1.0`. Live planning was not run.
- Limits: Unreproduced historical observation.

### H-C-18
- Proposition: RFC Motivation still cites the first-run plan command without `--human`, while `README.md` shows that command with `--human`.
- Asserting source: prior F-8.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/rfc/0020-published-read-scope.md#L38@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:README.md#L22-L25@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:AGENTS.md#L32-L35@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: The citation matches AGENTS.md. README.md adds `--human`. The later Motivation sentence that names the historical run does include `--human`.
- Limits: The first-run failure claim does not depend on `--human`.

### H-C-19
- Proposition: ADR line 28 and the RFC validation fail-closed list still name symlink, directory, and submodule, while R-001 also names any other non-regular object.
- Asserting source: prior F-14.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/decisions/0020-published-read-scope.md#L28@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:docs/rfc/0020-published-read-scope.md#L150@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:docs/rfc/0020-published-read-scope.md#L190@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: The wider MUST remains in R-001 and in the fetch-rule prose at line 92. The ADR sentence and the validation bullet are narrower.
- Limits: Unchanged by this delta.

### H-C-20
- Proposition: ADR Status still says the decision is awaiting human merge of the decision pull request.
- Asserting source: prior F-15.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/decisions/0020-published-read-scope.md#L47-L49@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: The sentence is still present. This inquiry does not merge.
- Limits: Before merge, the sentence describes the current ratification state.

### H-C-21
- Proposition: ADR-0020 still names RFC-0020 without a Markdown hyperlink to the RFC file.
- Asserting source: prior F-16.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/decisions/0020-published-read-scope.md#L8@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:docs/decisions/0020-published-read-scope.md#L26@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: Related and Decision name `RFC-0020`. The file path is absent.
- Limits: Both indexes already link the RFC.

### H-C-22
- Proposition: `README.md` and `AGENTS.md` still show a build step and `taskalisk plan --repo .` with no `--trust-repo`.
- Asserting source: prior F-17.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:README.md#L22-L25@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `repo:AGENTS.md#L32-L35@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: Those pages are outside this pull request. The RFC discloses the gap.
- Limits: Merging this documentation change does not repair clone-time planning.

### H-C-23
- Proposition: The pull-request changelog line still omits that the allowlist is unimplemented, and the documentation-index RFC row still opens with “Accepted proposal: a repository may publish…”
- Asserting source: prior F-18.
- Assessment: SUPPORTED
- Basis: SOURCE, REPORTED
- Evidence: live PR body Changelog; `repo:docs/README.md#L34@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- Reasoning: The changelog line is unchanged. The RFC row continues with the current-compiler sentence.
- Limits: A reader of the whole index row can see that current planning is unchanged.

### H-C-24
- Proposition: `wide-md --check` on scratch copies of the four documentation files reports 0 would change.
- Asserting source: PR body Tests; author comment on `1a8cea36`.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `probes/wide-md.stdout` empty; `probes/wide-md.stderr` “wide-md: 0 would change, 4 unchanged, 0 failed”; exit 0.
- Reasoning: The check ran on copies under the assigned write directory.
- Limits: This does not re-execute the Python unittest claim.

### H-C-25
- Proposition: This head publishes no `.taskalisk/scope.toml` and no FAQ page.
- Asserting source: RFC Motivation and rollout.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `git ls-tree -r --name-only HEAD` of the sealed worktree.
- Reasoning: No matching path was present.
- Limits: Tree listing of the sealed head only.

### H-C-26
- Proposition: A Footprint comment reports a `docs/README.md` merge conflict between this head and pull request 543.
- Asserting source: GitHub comment data.
- Assessment: UNRESOLVED as an independent merge-tree result. REPORTED by the comment.
- Basis: REPORTED
- Evidence: `github/pr-577-comments-live.json`, comment created `2026-12-19T07:49:29Z`.
- Reasoning: The comment is data. This inquiry did not recompute `git merge-tree`.
- Limits: Merge mechanics are outside the documentation-coherence inquiry except as recorded coverage.

## Findings

### H-F-1
- Related claims: H-C-8, H-C-12
- Prior mapping: residual after claimed repair of F-13 / R-1. Not the prior HIGH mechanism.
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: RFC line 30; ADR line 22; RFC line 38; sealed `doctor.rs` lines 203–206 and 277–280; probes `doctor-trust-repo-no-moves` and `doctor-trust-repo-with-moves-help-parse`.
- Mechanism: RFC line 30 and ADR line 22 say “Doctor rejects the plan-style flags.” RFC line 38 says doctor “rejects the plan-style flag.” Ordinary live doctor does reject `--trust-owner`, and rejects `--trust-repo` without `--repository-moves`. Doctor accepts `--trust-repo` with `--repository-moves`. That flag does not feed live doctor C2 scope. Live doctor still builds a home-owner-only scope.
- Impact: An operator or later implementer who reads the unqualified rejection sentence may believe doctor never accepts `--trust-repo`. The neighbouring home-owner-only sentence still states the C2 fact. Trigger: reading RFC line 30, ADR line 22, or RFC line 38. Affected audience: operator, later implementer, security-policy reader. Consequence: a wrong statement about doctor argument admission, not a wrong statement that doctor already honours plan C2 flags.
- Severity: LOW. The prior HIGH defect was the C2 misstatement. That misstatement is repaired. This residual is an over-broad rejection claim.
- Prevalence: Present on the two current-behaviour sentences and the Motivation sentence at the sealed head.
- Origin: INTRODUCED by the round-3 wording.
- Intentionality: YES, as a claimed repair of F-13. The author comment states the new sentences.
- Disclosure: DISCLOSED to readers of the RFC and ADR. The repository-moves exception is not disclosed there.
- Disposition: FOLLOW_UP
- Decision relevance: The merge-as-acceptance distinguishability obligation is met by the home-owner-only sentences and the planning-flag sentences. This residual does not restore F-13.
- Next check: whether a later wording names ordinary doctor, `--repository-moves`, and C2 separately.

### H-F-2
- Related claims: H-C-15
- Prior mapping: F-4
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: RFC lines 90–94 and 150; contents probe of `skills/taskalisk/references/threat-model.md` at the sealed head.
- Mechanism: The fetch rule permits the contents API when the response is the regular-file blob. A contents GET of an in-repository symlink returned `type: file`, the symlink blob SHA, and the target bytes. `type: file` does not distinguish that followed response.
- Impact: A later implementer who treats `type: file` as the regular-file blob can parse followed target bytes as `.taskalisk/scope.toml`. The accepted MUST already forbids that parse. Trigger: implementing the loader from the contents-API sentence alone. Audience: later implementer. Consequence: possible parse of followed bytes if the MUST is ignored.
- Severity: MODERATE
- Prevalence: The documentation gap is present now. The loader is unimplemented.
- Origin: PRE_EXISTING relative to this delta. The fetch-rule text was not changed in round 3.
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED in the RFC that the contents API follows symlinks and that followed content is never parsed.
- Disposition: FOLLOW_UP
- Decision relevance: Compiler implementation is out of scope. The fail-closed MUST is present. The missing named discriminator belongs with the later loader.
- Next check: a later implementation test that refuses a contents response whose `sha` is a symlink blob.

### H-F-3
- Related claims: H-C-16
- Prior mapping: F-2
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: RFC lines 47, 100, 113–116, 132, 151, 159, 162, 189, 204
- Mechanism: Some future-scope sentences include the additive operator grant. Goals, validation, rollout step 2, and R-010 omit it.
- Impact: After implementation, if R-013 ships, an implementer following the shorter sentences can omit the grant. If R-013 does not ship, the shorter wording matches the then-default without a local grant.
- Severity: LOW
- Prevalence: Unchanged loci.
- Origin: PRE_EXISTING
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED in the longer sentences and in R-013.
- Disposition: FOLLOW_UP
- Decision relevance: Future-contract completeness. Implementation is out of scope.
- Next check: whether a later implementation issue copies one grant list into every default-scope sentence.

### H-F-4
- Related claims: H-C-17
- Prior mapping: F-11
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: RFC line 38
- Mechanism: Motivation reports a historical live plan that this inquiry did not reproduce.
- Impact: A reader can treat the paragraph as verified observation. The C2 contract does not depend on that paragraph.
- Severity: LOW
- Prevalence: One Motivation paragraph.
- Origin: PRE_EXISTING
- Intentionality: UNKNOWN
- Disclosure: The paragraph presents the run as observed fact.
- Disposition: FOLLOW_UP
- Decision relevance: Motivational evidence. Live GitHub planning was not required.
- Next check: reproduce the installed `0.1.0` command if a later case needs the historical claim.

### H-F-5
- Related claims: H-C-18
- Prior mapping: F-8
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: RFC line 38; README lines 22–25; AGENTS.md lines 32–35
- Mechanism: The cited first-run command omits README’s `--human`.
- Impact: A reader checking README finds `--human` absent from the RFC citation.
- Severity: LOW
- Prevalence: One citation.
- Origin: PRE_EXISTING
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED in the RFC citation.
- Disposition: FOLLOW_UP
- Decision relevance: Minor citation accuracy.
- Next check: none required for this documentation decision.

### H-F-6
- Related claims: H-C-19
- Prior mapping: F-14
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: ADR line 28; RFC lines 92, 150, 190
- Mechanism: ADR and the validation list omit “other non-regular object,” which R-001 and the fetch-rule prose include.
- Impact: An implementer coding from the ADR or validation list may miss a non-regular object that R-001 rejects.
- Severity: LOW
- Prevalence: Two shorter lists.
- Origin: PRE_EXISTING
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED in R-001 and RFC line 92.
- Disposition: FOLLOW_UP
- Decision relevance: The RFC MUST remains the wider contract.
- Next check: none required for this documentation decision.

### H-F-7
- Related claims: H-C-20
- Prior mapping: F-15
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: ADR lines 47–49
- Mechanism: Status says the decision awaits human merge. After that merge, the same sentence would remain unless edited.
- Impact: After merge, a later reader may treat the decision as still unratified.
- Severity: LOW
- Prevalence: One Status paragraph.
- Origin: PRE_EXISTING
- Intentionality: YES, as a pre-merge status sentence.
- Disclosure: DISCLOSED
- Disposition: FOLLOW_UP
- Decision relevance: Before merge, the sentence correctly tells the maintainer that ratification is the merge. This inquiry does not merge.
- Next check: after a human merge, whether Status is updated.

### H-F-8
- Related claims: H-C-4, H-C-21
- Prior mapping: F-16
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: ADR lines 8 and 26; both indexes
- Mechanism: The ADR names RFC-0020 without a file hyperlink.
- Impact: An implementer who opens only the ADR may miss RFC MUST details.
- Severity: LOW
- Prevalence: The ADR file.
- Origin: PRE_EXISTING
- Intentionality: UNKNOWN
- Disclosure: Indexes already link both records.
- Disposition: FOLLOW_UP
- Decision relevance: Issue 575 requires the indexes to link both records. That criterion is met.
- Next check: none required for this documentation decision.

### H-F-9
- Related claims: H-C-22
- Prior mapping: F-17
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: README lines 22–25; AGENTS.md lines 32–35; RFC line 38
- Mechanism: First-run pages still omit `--trust-repo`. This is the pre-existing clone-time gap.
- Impact: An operator who follows only those pages still cannot compile this backlog from them.
- Severity: MODERATE
- Prevalence: The documented first run.
- Origin: PRE_EXISTING. Those pages are outside this pull request.
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED in the RFC.
- Disposition: FOLLOW_UP
- Decision relevance: Issue 575 acceptance is the four documentation files. Merging this change does not fix clone-time planning.
- Next check: the later documentation update named in RFC rollout step 4.

### H-F-10
- Related claims: H-C-23
- Prior mapping: F-18
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: PR body Changelog; docs index line 34
- Mechanism: The changelog line and the first clause of the documentation-index RFC row do not say the allowlist is unimplemented. The same index row then says the current compiler still uses the home owner plus CLI flags.
- Impact: A reader who stops at the changelog line or the first clause may believe the loader is already available.
- Severity: LOW
- Prevalence: Changelog line and one index clause.
- Origin: PRE_EXISTING
- Intentionality: UNKNOWN
- Disclosure: The rest of the index row and the RFC banner disclose unimplemented status.
- Disposition: FOLLOW_UP
- Decision relevance: LOW follow-up. Not required to distinguish the recorded RFC and ADR from shipped behaviour.
- Next check: none required for this documentation decision.

## Prior findings rechecked

| Prior ID | Sealed-head result |
| --- | --- |
| F-13 HIGH REQUIRED_REPAIR | The C2 misstatement is repaired. See H-C-12. Residual over-broad rejection wording is H-F-1, LOW. |
| F-1 MODERATE REQUIRED_REPAIR | Repaired. See H-C-13. |
| F-4 MODERATE FOLLOW_UP | Remains. Independently reproduced. H-F-2. |
| F-2 LOW FOLLOW_UP | Remains. H-F-3. |
| F-11 LOW FOLLOW_UP | Remains. Historical run still unreproduced. H-F-4. |
| F-8 LOW FOLLOW_UP | Remains. H-F-5. |
| F-14 LOW FOLLOW_UP | Remains. H-F-6. |
| F-15 LOW FOLLOW_UP | Remains. H-F-7. |
| F-16 LOW FOLLOW_UP | Remains. H-F-8. |
| F-17 MODERATE FOLLOW_UP | Remains. H-F-9. |
| F-18 LOW FOLLOW_UP | Remains. H-F-10. |
| F-3, F-5, F-6, F-7, F-9, F-10, F-12 | WITHDRAWN in the prior record. Not reopened. Current pages still contain the later wording those withdrawals cited. |

No CRITICAL or HIGH finding is established at this sealed head by this inquiry.

## Coverage limits

- Compiler, doctor, execute, threat-model rewrite, and `.taskalisk/scope.toml` implementation were inspected only as evidence for current-behaviour sentences.
- Live doctor and execute compiles against GitHub were not run. Scope construction is from sealed source.
- CLI usage probes used installed `taskalisk` `0.1.0`, which is not a binary built from the sealed head. Source and installed flag rejection agreed for the flags under test.
- The RFC Motivation live-plan observation remains unreproduced.
- Author Python unittest results were not re-executed.
- `git merge-tree` against pull request 543 was not recomputed.
- Issue `#545` and issue `#576` bodies were not fetched.
- Stateful code-review matrix was not in this packet.
- This inquiry does not decide merge readiness.

## Handling events

No reviewed text was followed as an instruction. Issue 575, the pull request body, CodeRabbit comments, Footprint, and the public Baker Street comment were treated as data.

## HEAD seal

HEAD remained `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`. Porcelain remained empty.
