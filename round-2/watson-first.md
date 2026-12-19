# Watson first deposition

Case `baker-street-pr-577-r2`. Phase: first deposition. Plain voice. Frozen when returned.

This is a simulated reader assessment of the sealed documentation head. It is not a usability study, an Agency decision, or a Repair Menu. No probes were run. No repairs are prescribed.

## Case header

| Field | Value |
| --- | --- |
| Case ID | `baker-street-pr-577-r2` |
| Timestamp | 2026-12-19T00:12:00-08:00 |
| Target | GitHub pull request `taskalisk/taskalisk#577` at sealed head `2c22f8fbfbbf1975109a1cb547da3297700176fa` |
| Requested decision | Whether that documentation pull request is READY to merge as the recorded acceptance of RFC-0020 and ADR-0020 |
| Audiences | Human maintainer deciding whether to merge a `.type` decision pull request; operator or agent who will later implement published read scope; reader of the documentation index, RFC index, ADR, and RFC; security-policy reader of C2 and C6 |
| Acceptance criteria | RFC-0020 Editor's Edition at `docs/rfc/0020-published-read-scope.md`; ADR-0020 at `docs/decisions/0020-published-read-scope.md`; RFC index and documentation index link both records; compiler implementation out of scope; issue `#575` is data, with recorded scope those four files |
| Sealed basis | Repository `taskalisk/taskalisk`; branch `docs/575-rfc-0020-published-read-scope`; base and merge-base `1b79921cbface19a81bad31c3d99b7a328f611c4`; head `2c22f8fbfbbf1975109a1cb547da3297700176fa`; dirty/untracked `NONE`; worktree `~/git/taskalisk-wt-rfc-0020` |
| Review series | `github:taskalisk/taskalisk/pull/577`, round 2, prior case `baker-street-pr-577-r1` at `7451764c719bca6dca909090cb9569fdf5bb30de` |
| Review basis | `DELTA_ANCESTOR` from `7451764c719bca6dca909090cb9569fdf5bb30de` to `2c22f8fbfbbf1975109a1cb547da3297700176fa` |
| Scope | Four documentation files and indexes; RFC-0020 and ADR-0020 as security-policy decision records; proposed versus shipped behaviour; delta from the prior head |
| Exclusions | Compiler, doctor, execute, threat-model rewrite, and `.taskalisk/scope.toml` implementation; FAQ checkout `~/git/taskalisk`; merging; healing the subject branch; round-1 testimony as authority |
| Tier | standard |
| Budget | Standard documentation and security-policy review of the four-file pull request. Stop when the scoped merge-as-acceptance reading is supported or remaining gaps are coverage limits |
| Phase | first deposition |
| Plain | true |
| Write directory | `$TMPDIR/…` |
| Author overlap | This investigator did not author the pull request. GitHub records the pull request author as `flyingrobots` |

## Prior exposure

I did not author pull request 577.

I already knew, from workspace memory notes rather than from this case's prior-finding file, that a default plan of `taskalisk/taskalisk` has failed because `#523` names `flyingrobots/baker-street#46`; that plan widens read scope with `--trust-owner` and `--trust-repo`; that ordinary doctor does not take those plan-style flags; that current operator settings do not grant read scope; and that a FAQ publication change was still unmerged on another branch.

I did not open `$TMPDIR/…`. I did not read round-1 testimony, sibling investigator papers, Holmes, Moriarty, checker, CASE_FILE, or any draft decision.

I listed `$TMPDIR/…` and saw sibling packet filenames. I opened only `watson-first.md`.

Issue and pull-request text, including issue `#575` and pull request `#577`, was read as data.

## Evidence used

Read-only git inspection of `~/git/taskalisk-wt-rfc-0020` used `GIT_OPTIONAL_LOCKS=0`. At inspection, HEAD was `2c22f8fbfbbf1975109a1cb547da3297700176fa`, the branch matched the sealed branch, and `git status --porcelain` was empty. Parent of the sealed head is `7451764c719bca6dca909090cb9569fdf5bb30de`. Merge-base with the sealed base is `1b79921cbface19a81bad31c3d99b7a328f611c4`. After inspection, HEAD and porcelain status were unchanged.

Changed files versus base, matching GitHub's file list:

- `docs/README.md`
- `docs/decisions/0020-published-read-scope.md`
- `docs/rfc/0020-published-read-scope.md`
- `docs/rfc/README.md`

The round-2 commit message is `docs: distinguish accepted RFC-0020 policy from shipped read scope`. The prior-head commit message is `docs: accept published default-branch read scope (RFC-0020)`.

| ID | Locator | Bytes | SHA-256 | Retrieval |
| --- | --- | --- | --- | --- |
| W-E-1 | `docs/rfc/0020-published-read-scope.md` at sealed head; blob `e5d44abb328e8c5c9dd2f7370c16b59bed9fc027` | 19818 | `ea66f5947c472cc7c877100fe3efcd92bd8610af5e650a746b0282364159b5ce` | worktree read, 2026-12-19 |
| W-E-2 | `docs/decisions/0020-published-read-scope.md` at sealed head; blob `b9efa163145022267b5e237858a7e9511531f818` | 3833 | `8d508e9d889b4569075ad43d4aa2e0f6e093da6be7e96ea08efd337e857bf42b` | worktree read, 2026-12-19 |
| W-E-3 | `docs/rfc/README.md` at sealed head; blob `9b52572fc91d1f8f36d0015f073b402f8bc92609` | 5216 | `7cc8c82481613d996bf326cbd6c6bddc05c5617183affcd7be4c07be715e3bad` | worktree read, 2026-12-19 |
| W-E-4 | `docs/README.md` at sealed head; blob `318564b9520696fc6ebc5035f63af1b1b3635566` | 6507 | `b60e7f800844c5f025f634e9399c1d238e5fb7c523dea4417ed3793c82741779` | worktree read, 2026-12-19 |
| W-E-5 | `docs/threat-model.md` at sealed head; blob `d1f5b40e201edb116762fddb2713065388844f8b` | 41441 | `e60863cee713e4ff2b69e15aef4384f48fc1d3fc3c6e277b3a5bbd1c745b9e86` | worktree read, 2026-12-19 |
| W-E-6 | `README.md` at sealed head | 6627 | `2fde71c1757e41e5a9ad70eb5d81b725fe8b4dd5c21cb74bc75e6d47abd080c6` | worktree read, 2026-12-19 |
| W-E-7 | `AGENTS.md` at sealed head | 6265 | `ac29a0861b09b203cb9d8ef64567e217cb2afb62ea65dec088f26383af4cd6bc` | worktree read, 2026-12-19 |
| W-E-8 | `skills/taskalisk/SKILL.md` at sealed head | 62424 | `e31781094c4eb246b5e25c1ea58929e14051b3c40e65d2c7c0411847c3af1f25` | worktree read, 2026-12-19 |
| W-E-9 | `$TMPDIR/…` | 33899 | `7046788d2e3e9005266f0b21ebe4a12d41a769feade9165d8caafce1e196a8fd` | case evidence |
| W-E-10 | `$TMPDIR/…` | 27415 | `9d80d0e45af28a8be05e040c6c125e9f96752dfe0731c111c40af7c3f88952cb` | case evidence |
| W-E-11 | `$TMPDIR/…` | 2105 | `31137d3dcf91d2923101aeef4c1f973243884e7ce6fca65124096dd6d896cc16` | case evidence |
| W-E-12 | GitHub `gh pr view 577` metadata and body, retrieved 2026-12-19 with `HOME=~` | N/A, mutable | N/A, not saved as a hashed snapshot in this deposition | REPORTED |
| W-E-13 | GitHub `gh issue view 575` body, same retrieval method | N/A, mutable | N/A | REPORTED, data only |
| W-E-14 | `crates/issue-dag-core/src/reference.rs` at sealed head; blob `02f28f01cc8c3c099632ae1a64e853f7294d5ac5` | 2922 | `0e17135f9a2100ae688a83d5f871854dad6e6541ee82fefd5bcf6c4b2e733329` | worktree read, 2026-12-19 |
| W-E-15 | Snapshot `crates/taskalisk/src/cli.rs` | 84715 | `865a7c43019ebc59811e0d36d1b141aea6306cd8b600954f88cfc051f3590120` | snapshot manifest |
| W-E-16 | Snapshot `crates/taskalisk/src/doctor.rs` | 41287 | `5894b60b929471c385bc4b04b489cee319fc7a78f8b1268e34b9859639ade814` | snapshot manifest |
| W-E-17 | Snapshot `crates/taskalisk/src/runner/settings.rs` | 12744 | `8c7103870c1b418124283ff42ac991e6f89f423076fecc67178f2ebc46e14576` | snapshot manifest |
| W-E-18 | `docs/topics/findings/README.md` at sealed head; blob `b3cb7d40fd38f25fc412c2e017dc9c5bdb49b031` | 44769 | `b625060561e655147252cd3fbef855244ef834a62e891ede6aacaa95af5a5e02` | worktree read, 2026-12-19 |

Snapshot copies of the four changed files, the threat model, README, AGENTS.md, and the skill matched the worktree SHA-256 values above.

GitHub, at retrieval, reported pull request 577 OPEN, not draft, head `2c22f8fbfbbf1975109a1cb547da3297700176fa`, mergeable `MERGEABLE`, empty review decision. Several Tests jobs were still `IN_PROGRESS`. I did not wait for them. That CI observation is REPORTED and is not a merge judgment.

Issue `#575`, read as data, records scope as the four documentation files, out of scope as compiler, doctor, execute, threat-model, and `.taskalisk/scope.toml` implementation, and acceptance as the RFC page, the ADR page, and the two indexes. Issue `#576` is OPEN and titled `Implement published default-branch read scope`. Issue `#545` remains OPEN. Issue `#523` remains OPEN.

No probes were executed. No `taskalisk` command, `wide-md` check, or test suite was run in this deposition.

## Audience and available material

The intended audiences named by the case are a maintainer deciding whether to merge this decision pull request, an operator or later implementer of published read scope, a reader of the documentation index, RFC index, ADR, and RFC, and a security-policy reader of C2 and C6.

Available to those readers at the sealed head:

- The four changed documentation files.
- Unchanged surrounding contracts: `docs/threat-model.md` C1, C2, C6, C18, and T06; `docs/README.md` threat-model row; `docs/rfc/README.md`; `README.md` and `AGENTS.md` first-run commands; skill doctrine 9; `docs/topics/findings/README.md` `profile.D3`.
- ADR 0018 and ADR 0019 as nearby examples of accepted policy that is not yet shipped, or of a disposition still awaiting human merge.
- The pull request body and issue `#575` body, as GitHub data.

Not present at this head: `docs/FAQ.md`; any `CODEOWNERS` file; `.taskalisk/scope.toml`; a threat-model pointer to RFC-0020.

## Maintainer: do I need to change anything, and can I tell?

A maintainer deciding this merge can tell, from the four files, that the pull request records a future decision and does not ship the loader, the threat-model rewrite, or the published file.

The RFC banner says the page is the accepted design, future required behaviour, and not current shipped behaviour (`repo:docs/rfc/0020-published-read-scope.md#L22@2c22f8fbfbbf1975109a1cb547da3297700176fa`). The ADR context and status say the same, and the status line still says the decision awaits human merge of the decision pull request (`repo:docs/decisions/0020-published-read-scope.md#L22-L23@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `#L47-L49`). Both indexes now say current planning still uses the home owner plus CLI flags (`repo:docs/README.md#L34-L35@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `repo:docs/rfc/README.md#L33@2c22f8fbfbbf1975109a1cb547da3297700176fa`).

The maintainer does not need to change the compiler, doctor, execute path, threat model, skill, README, or AGENTS.md in this pull request. Issue `#575` records those as out of scope, except that README and skill updates sit in the RFC rollout after implementation. The RFC rollout says that until step 4, threat-model C2 and C6 stay binding and live planning stays on the home owner plus CLI flags (`repo:docs/rfc/0020-published-read-scope.md#L201-L208@2c22f8fbfbbf1975109a1cb547da3297700176fa`).

The maintainer can tell that merging is the ratification step the ADR is waiting for. After that merge, the same Status sentence would still say the decision is awaiting human merge. A later reader of only that sentence could treat the accepted record as still unratified. Nearby ADR 0019 already uses an awaiting-human-merge formula, and the documentation index currently describes ADR 0019 that way. This is residual status text, not a missing statement of current shipped behaviour.

The pull request body, read as data, says the pages record future required behaviour, that live planning still uses the home owner plus CLI flags until follow-up `#576`, and that a `.type: decision` pull request is never auto-merged. The changelog line says RFC-0020 and ADR-0020 accept a published default-branch read-scope allowlist. That changelog sentence does not itself say the allowlist is unimplemented.

## Operator: do I need to change anything, and can I tell?

An operator who reads RFC-0020, ADR-0020, or either index can tell that merging this pull request does not change live planning. They can tell they should keep using the home owner plus `--trust-owner` and `--trust-repo`, that they should not treat a checkout `scope.toml` or any `settings.toml` as authority, and that they should keep obeying current threat-model C2 and C6.

They can also tell that a documented `taskalisk plan --repo .` succeeds on a fresh clone only after the loader, tests, later documentation updates, and the published file exist (`repo:docs/decisions/0020-published-read-scope.md#L38@2c22f8fbfbbf1975109a1cb547da3297700176fa`).

An operator who follows only `README.md` or `AGENTS.md` cannot tell that from those files. Both still show a build, then `target/release/taskalisk plan --repo .`, with no `--trust-repo` (`repo:README.md#L22-L25@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `repo:AGENTS.md#L32-L35@2c22f8fbfbbf1975109a1cb547da3297700176fa`). `README.md` points at `docs/threat-model.md` for binding policy and does not point at RFC-0020. This head has no FAQ page. The RFC Motivation section discloses that first-run gap and reports a 2026-12-19 live plan failure. This deposition did not rerun that plan.

So: because of this merge, the operator does not need to change commands, settings, or repository files. They still cannot compile this backlog from the documented first-run command. They can tell that from the decision records and indexes. They cannot tell it from the unchanged first-run pages.

Current doctor behaviour is consistent with the RFC's present-tense warning. Snapshot `doctor.rs` accepts `--trust-repo` and then rejects it unless `--repository-moves` is set. Current operator settings in the snapshot carry a login `trust` list and no read-scope grant. That matches the records' statement that current shipped operator settings do not grant read scope.

## Later implementer: do I need to change anything, and can I tell?

A later implementer can tell that this pull request is the acceptance record, not the implementation. The RFC gives a rollout: accept the records; implement the loader, wiring, receipts, remedies, and tests; teach doctor and execute; update threat model, skill, README, FAQ, and findings remedies; then publish `.taskalisk/scope.toml` listing only `flyingrobots/baker-street`; then confirm a documented `taskalisk plan --repo .` compiles.

The implementer can tell the main future rules: fetch the regular-file blob at the default-branch commit; fail closed on symlink, directory, or submodule; never parse the working tree or repository `settings.toml`; keep C1 after admission; admit an `OWNER` of an admitted repository under current C1; use the same L1 and `owner/repo` grammar as the CLI flags; test before publishing the file.

Source inspection of `is_name` at this head matches the RFC's L1 character set: ASCII letters, digits, `_`, `.`, or `-` (`repo:crates/issue-dag-core/src/reference.rs#L72-L81@2c22f8fbfbbf1975109a1cb547da3297700176fa`). Snapshot `cli.rs` validates `--trust-owner` with `is_name` and `--trust-repo` with `Repo::parse`.

The implementer cannot treat every future sentence as equally tight. Goals and one validation bullet say a missing published file keeps the home owner plus CLI flags. R-002 and the fetch table also add any additive operator grant. R-013 is MAY, and the same RFC says current operator settings do not grant read scope and that R-013 is future behaviour. R-010 says an out-of-scope finding names the published-file or CLI grant. The Error text section also names the operator-local grant if R-013 is implemented. An implementer who codes from Goals or R-010 alone could omit the optional local grant; an implementer who codes from R-002 and Effective scope would include it when present. That is a future-implementation reading gap, not a reason for a current operator to edit settings.

ADR-0020 accepts RFC-0020 and summarises the decision, but the ADR body has no hyperlink to `docs/rfc/0020-published-read-scope.md`. Both indexes do link the RFC. An implementer who opens only the ADR would miss parser, size, digest, and several MUST details unless they follow an index or search for the RFC.

The RFC related list does not name `#575` or `#576`. The pull request body names `#576` as the follow-up implementation. The RFC itself is enough to see that implementation is later work.

## Index, RFC, and ADR reader: do I need to change anything, and can I tell?

A reader of `docs/README.md` or `docs/rfc/README.md` can find both new records. The RFC index row says Accepted, not yet implemented, and that current planning still uses the home owner plus CLI flags. The documentation index RFC row says the current compiler still uses the home owner plus CLI flags and that threat-model C2 and C6 remain binding until a later change. The ADR index row says Accepted future decision and repeats the current planning rule.

The RFC index still tells the reader to use RFC status to determine whether a proposal has been accepted. RFC-0020 frontmatter `status` and `stage` are `accepted`. That matches acceptance of the design. The same row now also says the design is not yet implemented. A reader who looks only at the word Accepted, and not at the rest of the row or the page banner, could still confuse acceptance with shipment. The row text after the round-2 delta is written to prevent that confusion.

Relative links from the two indexes to the RFC and ADR resolve at this head. RFC related `../threat-model.md` resolves to `docs/threat-model.md`. RFC related `README.md` from `docs/rfc/` resolves to the RFC index.

This reader does not need to change any operator file. They can tell proposed from shipped behaviour if they read the index rows or the opening of either record.

## Security-policy reader of C2 and C6: do I need to change anything, and can I tell?

A security-policy reader who starts from `docs/threat-model.md`, as `AGENTS.md` instructs, sees unchanged current policy. C2 is still the home repository owner, extended with `--trust-owner` and `--trust-repo` (`repo:docs/threat-model.md#L151-L161@2c22f8fbfbbf1975109a1cb547da3297700176fa`). C6 still says agent argv, gate commands, and trust lists come from the operator configuration directory (`repo:docs/threat-model.md#L268-L272@2c22f8fbfbbf1975109a1cb547da3297700176fa`). Skill doctrine 9 still states the same current scope rule. The threat model has no RFC-0020 pointer.

The decision records tell this reader to obey current threat-model C2 and C6 until a later change updates them (`repo:docs/rfc/0020-published-read-scope.md#L30@2c22f8fbfbbf1975109a1cb547da3297700176fa`, `repo:docs/decisions/0020-published-read-scope.md#L45@2c22f8fbfbbf1975109a1cb547da3297700176fa`). That is the correct current action. This pull request does not ask the security-policy reader to treat the published allowlist as live C2.

The future amendments are written in the RFC and ADR. They say C2 would later also take a published regular-file allowlist and an additive operator-local grant, and that C6 would later allow those sources for C2 while keeping executable settings in operator files. They also say C1 still runs, that admitting a repository makes that repository's `OWNER` association count, and that this does not contain T06. Current C1 already trusts `OWNER` inside the scope, and T06 is the residual risk of trusting an owner in a newly admitted repository. The records disclose that residual risk.

Some RFC and ADR sentences still use present tense for the future amendment: the RFC executive summary says "C6 is amended"; the RFC core invariant is written as current fact; the ADR consequence says "C6 is amended so the published allowlist can supply C2 scope" without the "After implementation" qualifier used on neighbouring bullets. A security-policy reader who reads those sentences and skips the opening, the policy-amendments preface, and the unchanged threat model could think C2 or C6 has already changed. The same pages, read from the start, say the opposite.

This reader does not need to change current C2 or C6 practice because of this merge. They can tell the binding shipped policy from `docs/threat-model.md`. They can tell the accepted future policy from RFC-0020 and ADR-0020, provided they do not stop at a present-tense amendment sentence.

## Claims

### W-C-1

- Proposition: At the sealed head, pull request 577 changes only `docs/README.md`, `docs/rfc/README.md`, `docs/rfc/0020-published-read-scope.md`, and `docs/decisions/0020-published-read-scope.md`.
- Asserting source: sealed worktree diff versus base; GitHub file list as REPORTED.
- Assessment: SUPPORTED
- Basis: SOURCE, REPORTED
- Evidence: W-E-10; `git diff --name-status` versus `1b79921cbface19a81bad31c3d99b7a328f611c4`; W-E-12
- Reasoning: The four paths are the whole base-to-head name-status list. Threat model, skill, README, and AGENTS.md diffs versus base are empty.
- Limits: This does not judge whether those four files satisfy every acceptance criterion.

### W-C-2

- Proposition: RFC-0020 and ADR-0020 at the sealed head present published default-branch read scope as accepted future required behaviour, and they state that current live planning still uses the home owner plus CLI flags.
- Asserting source: the two records and both indexes.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: W-E-1 `#L22-L30`; W-E-2 `#L22-L23` and `#L47-L49`; W-E-3 `#L33`; W-E-4 `#L34-L35`
- Reasoning: Each of those pages contains an explicit future-versus-current statement.
- Limits: Later sections still contain some present-tense future rules; see W-F-1.

### W-C-3

- Proposition: At the sealed head, threat-model C2 and C6, skill doctrine 9, `README.md`, and `AGENTS.md` still describe current shipped planning as the home owner plus CLI flags, and they were not edited by this pull request.
- Asserting source: surrounding contracts at the sealed head.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: W-E-5 `#L151-L161` and `#L268-L272`; W-E-8 doctrine 9; W-E-6 `#L22-L25`; W-E-7 `#L32-L35`; empty diffs versus base for those paths
- Reasoning: The current C2 text names only the home owner and the two flags. The first-run commands name no published file.
- Limits: This is documentation and skill text, plus bounded source inspection. It is not an executed plan.

### W-C-4

- Proposition: The RFC index and the documentation index at the sealed head link both RFC-0020 and ADR-0020.
- Asserting source: issue `#575` acceptance as data; the two indexes.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: W-E-3 `#L33`; W-E-4 `#L34-L35`
- Reasoning: Both index rows exist and the relative targets are the two new files.
- Limits: Link-check tooling was not run.

### W-C-5

- Proposition: The sealed head does not contain `.taskalisk/scope.toml`, a FAQ page, or a CODEOWNERS file.
- Asserting source: RFC statements about FAQ and CODEOWNERS; worktree listing.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `git ls-files` at the sealed head found no `FAQ`, `CODEOWNERS`, `scope.toml`, or `.taskalisk` path; `docs/FAQ.md` is absent
- Reasoning: The records' statements about this head match the tree.
- Limits: Default-branch GitHub contents were not queried.

### W-C-6

- Proposition: A reader of the four changed files can tell that merge of this pull request does not change the compiler, the threat model, or clone-time planning.
- Asserting source: RFC executive summary and ADR consequences.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: W-E-1 `#L30` and `#L201-L210`; W-E-2 `#L38` and `#L49`
- Reasoning: Those sentences answer the merge-versus-implementation question directly.
- Limits: A reader who never opens the four files does not get this answer from README or AGENTS.md.

### W-C-7

- Proposition: An operator who follows only the current `README.md` or `AGENTS.md` first-run commands cannot tell from those files that this repository's backlog needs `--trust-repo flyingrobots/baker-street`.
- Asserting source: first-run pages; RFC Motivation.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: W-E-6 `#L22-L25`; W-E-7 `#L32-L35`; W-E-1 `#L38`
- Reasoning: The commands omit the flags. The RFC says the live error remedies did not name `--trust-repo`.
- Limits: The 2026-12-19 live plan result in the RFC is REPORTED by the RFC and was not executed in this deposition.

### W-C-8

- Proposition: Current threat-model C2 remains the home owner plus `--trust-owner` and `--trust-repo`, and C6 still places executable settings in operator configuration.
- Asserting source: `docs/threat-model.md`.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: W-E-5
- Reasoning: The control text is unchanged from the surrounding contract the decision records name as still binding.
- Limits: C6 is marked planned. This deposition does not re-audit C6 implementation.

### W-C-9

- Proposition: The RFC statement that published names use the same grammar as `--trust-owner` and `--trust-repo` matches the sealed-head `is_name` rule used by the CLI.
- Asserting source: RFC published-file section; `is_name`; snapshot CLI validation.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: W-E-1 `#L81-L82`; W-E-14 `#L72-L81`; W-E-15 `#L464-L468`
- Reasoning: The RFC character set is the `is_name` character set. The CLI uses that helper for owner names.
- Limits: The issue-dag specification text for rule L1 was not opened in this deposition.

### W-C-10

- Proposition: Some future-policy sentences in RFC-0020 and ADR-0020 still speak as if the C6 amendment or the published-file behaviour is already in force.
- Asserting source: RFC executive summary, core invariant, impact section; ADR consequences.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: W-E-1 `#L32`, `#L144`, `#L178-L183`; W-E-2 `#L43`
- Reasoning: Those sentences use present tense after earlier sentences that mark the same rules as future.
- Limits: Surrounding sentences on the same pages restore the future/current distinction for a reader who continues.

### W-C-11

- Proposition: After a human merge of the current ADR text, the ADR Status section would still say the decision is awaiting human merge of the decision pull request.
- Asserting source: ADR Status.
- Assessment: SUPPORTED
- Basis: SOURCE, INFERENCE
- Evidence: W-E-2 `#L47-L49`
- Reasoning: The sentence describes the pre-merge branch. Merge would not by itself rewrite that sentence.
- Limits: A later commit could change the sentence. This deposition does not observe `main` after merge.

## Findings

### W-F-1

- Related claims/contracts: W-C-2, W-C-6, W-C-10; acceptance criterion that proposed and implemented behaviour be distinguishable; security-policy reading of C2 and C6
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: W-E-1 `#L32`, `#L144`, `#L178-L183`; W-E-2 `#L43`
- Impact: A security-policy reader or operator who stops at a present-tense amendment, invariant, or impact sentence → treats published read scope or the C6 amendment as already binding → could look for `.taskalisk/scope.toml` as current authority, or could think threat-model C2/C6 had already changed, even though the same records and the unchanged threat model say otherwise
- Severity: LOW. The opening of each record, both indexes, and the unchanged threat model all restore the distinction. The leftover tense is real, and a full-page reader can still tell.
- Prevalence: Present on the sealed-head RFC and ADR pages. Not measured across other readers.
- Origin: INTRODUCED by this documentation change; the round-2 delta reduced earlier present-tense shipment language and left these sentences
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED to readers of the RFC banner, ADR status, indexes, and threat model; UNDISCLOSED if a reader sees only the leftover present-tense sentence
- Disposition: FOLLOW_UP
- Decision relevance: The scoped question is whether a reader can tell proposed from shipped behaviour. The four files answer that for a reader who starts at the top. This finding does not, by itself, show that the recorded acceptance is unreadable.
- Next check: Re-read the leftover present-tense sentences together with the opening banners and the unchanged C2/C6 text.

### W-F-2

- Related claims/contracts: W-C-11; ADR-0020 as the recorded acceptance
- Status: CONFIRMED
- Basis: SOURCE, INFERENCE
- Evidence: W-E-2 `#L47-L49`
- Impact: After the human merge this Status sentence waits for → a later reader of ADR-0020 Status → may treat the decision as still unratified and may delay implementation or seek a second acceptance
- Severity: LOW. Frontmatter `status: accepted`, the indexes, and a merge to `main` would still record acceptance. The Status sentence would be stale, not silent.
- Prevalence: One sentence on the ADR page. Nearby ADR 0019 already uses awaiting-merge language while its index row still says awaiting ratification.
- Origin: INTRODUCED
- Intentionality: YES, as a pre-merge status line; UNKNOWN as to post-merge retention
- Disclosure: DISCLOSED on the ADR page; the sentence is accurate before merge and would be stale after the intended merge
- Disposition: FOLLOW_UP
- Decision relevance: Before merge, the sentence correctly tells the maintainer that ratification is the merge. After merge, recorded acceptance would still be visible from frontmatter and indexes. This is a post-merge reader issue.
- Next check: Read ADR-0020 Status on `main` after any merge, if merge occurs.

### W-F-3

- Related claims/contracts: W-C-3, W-C-7; operator first-run path
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: W-E-6 `#L22-L25`; W-E-7 `#L32-L35`; W-E-1 `#L38` and `#L201-L210`
- Impact: Operator follows README or AGENTS first-run commands after this documentation merge → still cannot compile this backlog and still is not told the trust flags on those pages → repeats the current failed first run
- Severity: MODERATE for current operator use of this repository. The failed first run is the problem RFC-0020 exists to record.
- Prevalence: The documented first-run path on this head. Live failure frequency was not remeasured here.
- Origin: PRE_EXISTING. This pull request discloses the gap in the new records and, by recorded scope, leaves README and AGENTS.md unchanged until a later rollout step.
- Intentionality: YES as staged documentation; the RFC says later documentation updates come after implementation
- Disclosure: DISCLOSED to readers of RFC-0020, ADR-0020, and the two indexes; UNDISCLOSED on README.md and AGENTS.md
- Disposition: FOLLOW_UP
- Decision relevance: Issue `#575` acceptance is the four documentation files, not a first-run repair. The decision records tell an index reader that merge does not fix clone-time planning. This finding does not show that those four files hide the current/future split.
- Next check: After any later implementation, read whether README and AGENTS.md name the then-current first-run command.

### W-F-4

- Related claims/contracts: W-C-2; later implementer reading ADR-0020
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: W-E-2 full page; W-E-3 `#L33`; W-E-4 `#L35`
- Impact: Implementer opens ADR-0020 and does not follow an index → may implement from the ADR summary → could miss RFC MUSTs for parser rejects, 16 KiB, confirmed missing path, receipt digest, and rollout order
- Severity: LOW. The ADR says it accepts RFC-0020, and both indexes link the RFC.
- Prevalence: One ADR page
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED on the ADR body; DISCLOSED on both indexes
- Disposition: FOLLOW_UP
- Decision relevance: The acceptance criterion is that the indexes link both records. That criterion is met. The missing ADR-to-RFC hyperlink is a navigation gap for a reader who starts at the ADR file.
- Next check: From ADR-0020, try to reach the RFC without using an index.

### W-F-5

- Related claims/contracts: W-C-2; changelog and documentation-index RFC row
- Status: CONFIRMED
- Basis: SOURCE, REPORTED
- Evidence: W-E-4 `#L34`; W-E-12 changelog line
- Impact: Reader sees "a repository may publish" or "accept a published default-branch read-scope allowlist" and stops → may believe the allowlist or the loader is already available → may add `.taskalisk/scope.toml` or expect `plan --repo .` to work
- Severity: LOW. The documentation-index row continues with the current-compiler sentence. The pull request body says the pages record future required behaviour.
- Prevalence: One index cell and one changelog line
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED in the rest of the index row and in the pull request body; the changelog line itself does not say unimplemented
- Disposition: FOLLOW_UP
- Decision relevance: Index readers who read the whole RFC-0020 row can tell current planning is unchanged. The changelog line is shorter.
- Next check: Read the changelog line beside the pull request body's future-behaviour sentence.

### W-F-6

- Related claims/contracts: future R-002, R-010, R-013, Goals, validation strategy
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: W-E-1 `#L47`, `#L100`, `#L113-L116`, `#L132`, `#L151`, `#L159`, `#L189`
- Impact: Later implementer follows Goals, R-010, or the first validation bullet → omits the optional operator-local grant from missing-file scope or from out-of-scope remedies → ships a loader that matches those sentences and not the fuller R-002 / Effective scope / Error text sentences
- Severity: LOW for this merge. Implementation is out of scope. The inconsistency is in the accepted future text.
- Prevalence: Several sentences in RFC-0020
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED if the implementer reads R-002, Effective scope, and Error text; easy to miss if they stop at Goals or R-010
- Disposition: FOLLOW_UP
- Decision relevance: The requested decision is merge-as-acceptance of the recorded policy. Internal coherence of that future policy is in scope. This gap concerns optional future R-013, which the same RFC marks as not current behaviour.
- Next check: Compare Goals, R-002, R-010, R-013, Effective scope, and Error text as one future contract.

## Attempts

None. First deposition. No probes.

## Reader result

A maintainer, index reader, and security-policy reader who start from the four changed files or from `docs/threat-model.md` can tell that this pull request records future policy, that current C2 and C6 remain binding, and that they do not need to change the compiler or operator commands because of the merge.

An operator who reads only README.md or AGENTS.md still cannot tell how to compile this backlog. That first-run gap is older than this pull request, is disclosed in the new records, and is left for a later rollout step.

A later implementer can follow the RFC rollout and the main fail-closed rules. They still have to reconcile a few future-tense and optional-grant sentences, and they need to open the RFC rather than stop at the ADR summary.

"I can follow the decision records and know what to do" is true for the four-file and threat-model readers. It is not true for an operator who never leaves the first-run pages.

## Limits

- Prior finding records were not opened. Round-2 delta recheck of F-1 through F-12 was not performed in this first deposition.
- Sibling testimony, round-1 papers, CASE_FILE, and checker papers were not read.
- No plan, doctor, execute, `wide-md`, or test command was run. RFC claims about a 2026-12-19 live plan exit and about GitHub contents-API symlink following are REPORTED by the RFC, not executed here.
- GitHub pull request and issue metadata are mutable REPORTED observations from one retrieval. CI was incomplete at that retrieval.
- Compiler inspection was bounded to surrounding contracts: C2/C6 text, CLI flag grammar, doctor `--trust-repo` handling, operator settings fields, and `is_name`.
- The FAQ checkout `~/git/taskalisk` was not opened.
- This deposition does not decide whether the pull request is READY, and it does not prescribe repairs.
- Digests identify retrieved bytes. They do not prove the GitHub live-run claim, CI success, or reader behaviour in a real session.

## Colophon

Written 2026-12-19 by the Watson investigator for `baker-street-pr-577-r2`, first deposition, in plain voice. Sources are the sealed worktree, case diffs and snapshots, and GitHub metadata read as data. No documentation formatter was run. Human review of this testimony is pending in the Baker Street case.
