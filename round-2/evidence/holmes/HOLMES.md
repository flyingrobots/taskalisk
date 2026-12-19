# Holmes report: baker-street-pr-577-r2

This report is Holmes testimony for the sealed head. It is not the Agency decision. It does not issue a Repair Menu or a decision check.

## Case header

| Field | Value |
| --- | --- |
| Case ID | baker-street-pr-577-r2 |
| Timestamp | 2026-12-19T00:15:39-08:00 |
| Target | GitHub pull request taskalisk/taskalisk#577, head `2c22f8fbfbbf1975109a1cb547da3297700176fa` |
| Requested decision | Whether documentation pull request taskalisk/taskalisk#577 at the sealed head is READY to merge as the recorded acceptance of RFC-0020 and ADR-0020. Holmes does not issue that decision. |
| Audiences | Human maintainer deciding whether to merge a `.type` decision pull request; operator or agent who will later implement published read scope; reader of the documentation index, RFC index, ADR, and RFC; security-policy reader of C2 and C6 |
| Acceptance criteria | `docs/rfc/0020-published-read-scope.md` is the accepted Editor's Edition of RFC-0020. `docs/decisions/0020-published-read-scope.md` records ADR-0020 accepting that RFC. The RFC index and documentation index link both records. Implementation of the compiler is out of scope. Issue taskalisk/taskalisk#575 is data; recorded scope is the four documentation files. The requested decision is whether the documentation pull request is READY to merge as the recorded acceptance of RFC-0020 and ADR-0020. |
| Sealed basis | repository `taskalisk/taskalisk`; branch `docs/575-rfc-0020-published-read-scope`; base and merge-base `1b79921cbface19a81bad31c3d99b7a328f611c4`; head `2c22f8fbfbbf1975109a1cb547da3297700176fa`; dirty/untracked `NONE` |
| Review basis | `DELTA_ANCESTOR` from `7451764c719bca6dca909090cb9569fdf5bb30de` to `2c22f8fbfbbf1975109a1cb547da3297700176fa` |
| Prior case | baker-street-pr-577-r1 at `7451764c719bca6dca909090cb9569fdf5bb30de` |
| Scope | PR 577 documentation files and indexes; RFC-0020 and ADR-0020 as security-policy decision records; consistency with issue 575 recorded scope; internal coherence and distinguishability from current shipped behaviour; links, indexes, and reader comprehension of proposed versus implemented behaviour; the delta; every prior finding F-1 through F-12 rechecked at the sealed head |
| Exclusions | Compiler, doctor, execute, threat-model file rewrite, and `.taskalisk/scope.toml` implementation; FAQ checkout `~/git/taskalisk`; merging; healing the subject branch; round-1 testimony as authority |
| Tier | standard |
| Budget | Standard documentation and security-policy delta review of a four-file documentation pull request. Examine changed hunks, surrounding contracts, and every prior finding. Stop when remaining gaps are recorded as coverage limits. |
| Phase | initial inquiry |
| Plain voice | true |
| Write directory | `$TMPDIR/…` |
| Author overlap | Holmes did not author the pull request. Pull request author is flyingrobots. |
| Separation | Sibling testimony withheld. Prior finding records used only as recheck targets. |

## Reading and execution basis

Holmes inspected the Holmes packet, sealed snapshots, the delta, the base-to-head diff, prior finding records, GitHub metadata for pull request 577 and issue 575, surrounding contracts at the sealed worktree, and GitHub's published contents-API documentation. Holmes did not read sibling investigator directories, round-1 testimony, CASE_FILE, checker papers, or any draft decision.

Holmes did not modify `~/git/taskalisk-wt-rfc-0020`. Git inspection used `GIT_OPTIONAL_LOCKS=0`. After inquiry, `HEAD` remained `2c22f8fbfbbf1975109a1cb547da3297700176fa` and `git status --porcelain=v1` was empty.

Executed work was limited to bounded documentation probes in the Holmes write directory: scratch copies of the four pull-request files plus `docs/threat-model.md`, `wide-md --check`, a relative-link existence check against sealed Git objects, a grammar oracle matching L1, and needle checks on the sealed documentation bytes. Holmes did not run the Taskalisk binary, did not run a live GitHub plan, and did not fetch a live symlink through the contents API.

Already known before this case, then rechecked against sealed source: Taskalisk live plan default read scope is the home owner plus `--trust-owner` and `--trust-repo`; doctor does not take the plan-style identity-trust flags.

Handling event: `docs_probe.py` recorded process cwd `~/git/taskalisk`. The probe read scratch copies and Holmes evidence only. It did not read or write that checkout.

## Evidence manifest

| ID | Locator | Saved path | Digest | Bytes | Retrieval |
| --- | --- | --- | --- | --- | --- |
| E-H-1 | Holmes packet | `$TMPDIR/…` | sha256 `653ca75c0028ab7b048ccd866f0a01d0089a05bb0b684bd43c201e3e3db643d8` | 41572 | case packet |
| E-H-2 | Delta | `$TMPDIR/…` | sha256 `7046788d2e3e9005266f0b21ebe4a12d41a769feade9165d8caafce1e196a8fd` | 33899 | matches `git diff` of the two heads |
| E-H-3 | Base-to-head diff | `$TMPDIR/…` | sha256 `9d80d0e45af28a8be05e040c6c125e9f96752dfe0731c111c40af7c3f88952cb` | 27415 | supplied evidence |
| E-H-4 | Prior findings | `$TMPDIR/…` | sha256 `c2fb46b84a913cefb9f6a7b306dc5e520510de4b77ffd9776076238e5e93946e` | 3762 | recheck records, not current conclusions |
| E-H-5 | Snapshot manifest | `$TMPDIR/…` | sha256 `31137d3dcf91d2923101aeef4c1f973243884e7ce6fca65124096dd6d896cc16` | 2105 | all 12 snapshots matched sealed blobs |
| E-H-6 | Commits | `$TMPDIR/…` | sha256 `eb1364dad9b0ef26847805b3473e204029164b884f1c6cd72324759e4cce193f` | 209 | two commits on the branch |
| E-H-7 | PR 577 metadata | `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-2/evidence/holmes/evidence/pr-577.json` | sha256 `812fd6790150ec45fcbe85aa841a81e41d319d116f4714b6f48836b60d30a7b6` | 2929 | gh, mutable |
| E-H-8 | Issue 575 metadata | `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-2/evidence/holmes/evidence/issue-575.json` | sha256 `dd60d08f659e2249a5ef22b640f9b013f918549561078b42ecc12950ee660095` | 2833 | gh, mutable |
| E-H-9 | GitHub contents API docs | `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-2/evidence/holmes/evidence/github-contents-api-docs.txt` | sha256 `2c1649145473f9486f8928b2b6dcd24143000bb371788301c7ef6190779f3475` | 26786 | fetched from `https://docs.github.com/en/rest/repos/contents?apiVersion=2022-11-28` |
| E-H-10 | Probe script | `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-2/evidence/holmes/probes/docs_probe.py` | sha256 `e6fb41039200872e095f8981b89e6e9305c39124b4cf4564416e082ee3034a65` | 7848 | Holmes probe |
| E-H-11 | Probe output | `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-2/evidence/holmes/probes/docs_probe.out.json` | sha256 `9ed38432ea8860948544351e2d5bca26e00eb95dfa912d7ab273c191cae38aab` | 20183 | EXECUTED |
| E-H-12 | Sealed-tree link check | `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-2/evidence/holmes/probes/link_check.json` | sha256 `a39abc05db77a4caaaee0a6da9a238505398dcf81471c501eb4f408d344c6373` | 12742 | EXECUTED; 62 links, 0 missing |
| E-H-13 | `wide-md --check` stderr | `https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-2/evidence/holmes/probes/wide-md-check.stderr` | sha256 `a210f1e3dd328011321ae081ff0729b910ab1e935a08196df1a72db66c2dc2cc` | 47 | EXECUTED; exit 0; `0 would change, 4 unchanged, 0 failed` |

Sealed documentation blobs at head `2c22f8fbfbbf1975109a1cb547da3297700176fa`:

| Path | Git blob | sha256 of bytes |
| --- | --- | --- |
| `docs/README.md` | `318564b9520696fc6ebc5035f63af1b1b3635566` | `b60e7f800844c5f025f634e9399c1d238e5fb7c523dea4417ed3793c82741779` |
| `docs/rfc/README.md` | `9b52572fc91d1f8f36d0015f073b402f8bc92609` | `7cc8c82481613d996bf326cbd6c6bddc05c5617183affcd7be4c07be715e3bad` |
| `docs/rfc/0020-published-read-scope.md` | `e5d44abb328e8c5c9dd2f7370c16b59bed9fc027` | `ea66f5947c472cc7c877100fe3efcd92bd8610af5e650a746b0282364159b5ce` |
| `docs/decisions/0020-published-read-scope.md` | `b9efa163145022267b5e237858a7e9511531f818` | `8d508e9d889b4569075ad43d4aa2e0f6e093da6be7e96ea08efd337e857bf42b` |
| `docs/threat-model.md` | `d1f5b40e201edb116762fddb2713065388844f8b` | `e60863cee713e4ff2b69e15aef4384f48fc1d3fc3c6e277b3a5bbd1c745b9e86` |

Surrounding source objects inspected at the same head: `crates/issue-dag-core/src/reference.rs` `02f28f01cc8c3c099632ae1a64e853f7294d5ac5`; `crates/issue-dag-core/src/observation.rs` `077d96623468b36e1255e45750d45bc75bd798ab`; `crates/taskalisk/src/cli.rs` `fd5c51069154d0dc055847a99696f34643e8d1d3`; `crates/taskalisk/src/doctor.rs` `18878780ed8bd081313ff4af003ee0f1f224902a`; `crates/taskalisk/src/preflight.rs` `46fd6011549189b6b0bd4ea2fa4cdecacef6e8d5`; `docs/topics/findings/README.md` `b3cb7d40fd38f25fc412c2e017dc9c5bdb49b031`.

Worktree identity: repository worktree `~/git/taskalisk-wt-rfc-0020`; merge-base of base and head is the sealed base; prior head is an ancestor of the sealed head. Pull request 577 files versus `main` are the four documentation paths. The delta changed those same four files. At the sealed head, `docs/FAQ.md`, `FAQ.md`, `CODEOWNERS`, `.github/CODEOWNERS`, `docs/CODEOWNERS`, `.taskalisk/scope.toml`, and `.taskalisk/settings.toml` are absent.

## Claims

### H-C-1

- Proposition: `docs/rfc/0020-published-read-scope.md` at the sealed head is labelled the accepted Editor's Edition of RFC-0020 and states that the page is future required behaviour, not current shipped behaviour.
- Asserting source: issue 575 acceptance; ADR-0020 decision line; RFC banner.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/rfc/0020-published-read-scope.md#L22@2c22f8fbfbbf1975109a1cb547da3297700176fa`; frontmatter `status: accepted`, `stage: accepted`, `accepted: 2026-12-19`.
- Reasoning: The RFC file uses the words Editor's Edition and distinguishes future required behaviour from shipped behaviour.
- Limits: Label presence is not a judgment that every later sentence keeps that distinction.

### H-C-2

- Proposition: `docs/decisions/0020-published-read-scope.md` records ADR-0020 accepting RFC-0020 (Editor's Edition).
- Asserting source: issue 575 acceptance; ADR decision section.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/decisions/0020-published-read-scope.md#L26-L34@2c22f8fbfbbf1975109a1cb547da3297700176fa`.
- Reasoning: The decision section says "Accept RFC-0020 (Editor's Edition)." Status says accepted as future required behaviour, not implemented, awaiting human merge.
- Limits: The record is on an unmerged pull request. Merge is outside this inquiry.

### H-C-3

- Proposition: The RFC index and the documentation index link both RFC-0020 and ADR-0020.
- Asserting source: issue 575 acceptance.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:docs/rfc/README.md#L33@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:docs/README.md#L34-L35@2c22f8fbfbbf1975109a1cb547da3297700176fa`; E-H-12.
- Reasoning: Both indexes name and link both records. Relative links resolve at the sealed head.
- Limits: Link existence is not a judgment of the job text beside each link.

### H-C-4

- Proposition: Pull request 577 changes only the four files named in issue 575 scope.
- Asserting source: issue 575 scope; packet acceptance criteria.
- Assessment: SUPPORTED
- Basis: SOURCE, REPORTED
- Evidence: `git diff --name-status` of base to head; E-H-7 files list.
- Reasoning: The pull request adds the RFC and ADR and modifies the two indexes. No compiler, doctor, execute, threat-model, or `.taskalisk/scope.toml` path is in the diff.
- Limits: GitHub file metadata is REPORTED. Local git name-status is SOURCE.

### H-C-5

- Proposition: At the sealed head, live planning still builds read scope from the home owner plus plan CLI flags, current threat-model C2 and C6 are unchanged by this pull request, and current operator settings do not grant read scope.
- Asserting source: RFC and ADR current-behaviour sentences; threat model; `cli::parameters`; `settings.rs`.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:crates/taskalisk/src/cli.rs#L1653-L1669@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:docs/threat-model.md#L151-L161@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:docs/threat-model.md#L268-L272@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:crates/taskalisk/src/runner/settings.rs#L203-L213@2c22f8fbfbbf1975109a1cb547da3297700176fa`.
- Reasoning: Plan parameters insert the home owner and CLI trust owners and repositories. Settings admit agents, C1 `trust` logins, concurrency, sandbox, broker, and disk. There is no read-scope field. The threat-model file is not in the pull-request diff.
- Limits: Source inspection, not a live plan execution.

### H-C-6

- Proposition: Until a later implementation, live planning, doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`.
- Asserting source: `repo:docs/rfc/0020-published-read-scope.md#L30@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:docs/decisions/0020-published-read-scope.md#L22@2c22f8fbfbbf1975109a1cb547da3297700176fa`.
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: H-C-5 for plan; `repo:crates/taskalisk/src/doctor.rs#L236@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:crates/taskalisk/src/doctor.rs#L277-L280@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:crates/taskalisk/src/doctor.rs#L549@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:crates/taskalisk/src/preflight.rs#L58-L66@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:crates/taskalisk/src/preflight.rs#L289-L292@2c22f8fbfbbf1975109a1cb547da3297700176fa`.
- Reasoning: Plan accepts those flags. Live doctor builds parameters from default CLI arguments, so the scope is the home owner only. Doctor treats `--trust-owner` as unrecognized. Doctor `--trust-repo` belongs to `--repository-moves`. Execute accepts `--trust` logins and has no `--trust-owner` or `--trust-repo`. Execute preflight builds parameters from default arguments plus C1 trust logins.
- Limits: Source inspection of the sealed compiler. H-F-1 records the contradiction.

### H-C-7

- Proposition: Doctor and execute preflight still build a home-owner-only scope, and doctor rejects the plan-style flag.
- Asserting source: ADR Context; RFC Motivation.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: same doctor and preflight citations as H-C-6; `repo:docs/decisions/0020-published-read-scope.md#L18@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:docs/rfc/0020-published-read-scope.md#L38@2c22f8fbfbbf1975109a1cb547da3297700176fa`.
- Reasoning: This matches the compiler. It contradicts H-C-6's asserting sentences in the same records.
- Limits: "Plan-style flag" covers `--trust-owner` and plan `--trust-repo`. Doctor `--trust-repo` exists only under `--repository-moves`.

### H-C-8

- Proposition: Current C1 trusts `authorAssociation` `OWNER` inside an admitted repository, and admitting a repository makes that OWNER association count.
- Asserting source: RFC and ADR C1 sentences after the delta.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/threat-model.md#L107-L116@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:docs/threat-model.md#L83@2c22f8fbfbbf1975109a1cb547da3297700176fa`; RFC residual-risk paragraph.
- Reasoning: Current C1 trusts OWNER inside the C2 scope. T06 is the High threat that a trusted issue can reference a repository where the attacker is OWNER. The repaired RFC and ADR now state that fact.
- Limits: This is current shipped C1, which the decision says it does not change.

### H-C-9

- Proposition: The accepted fetch rule admits only the regular-file blob at `.taskalisk/scope.toml` on the pinned default-branch commit, and a contents-API response is usable only when it is that blob.
- Asserting source: RFC fetch rule; R-001; Q-005; ADR decision paragraph.
- Assessment: REFUTED as a sufficient implemented test; the intended prohibition of followed content is stated.
- Basis: SOURCE, REPORTED
- Evidence: `repo:docs/rfc/0020-published-read-scope.md#L90-L94@2c22f8fbfbbf1975109a1cb547da3297700176fa`; E-H-9 lines 15 and 21.
- Reasoning: The RFC requires the regular-file blob at that path and says followed content is never parsed. It also permits the contents API when the response is a regular-file blob. GitHub documents that if the path is a symlink whose target is a normal file in the repository, the contents API responds with the content of the file. A followed response can therefore look like a regular-file blob of another path. The "response is that regular-file blob" test does not, by itself, establish that the bytes are the blob at `.taskalisk/scope.toml`.
- Limits: GitHub behaviour is taken from GitHub's documentation, not from a live symlink fetch in this case. The RFC's claim that a followed response reports the symlink blob identity was not independently executed.

### H-C-10

- Proposition: `--trust-owner` takes an L1 name and `--trust-repo` takes `owner/repo` with two L1 parts, matching the grammar RFC-0020 now requires of the published parser.
- Asserting source: RFC published-file grammar; R-014.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:crates/issue-dag-core/src/reference.rs#L72-L81@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:crates/issue-dag-core/src/observation.rs#L20-L29@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:crates/taskalisk/src/cli.rs#L464-L469@2c22f8fbfbbf1975109a1cb547da3297700176fa`; E-H-11 grammar cases.
- Reasoning: `is_name` is `1*(ALPHA / DIGIT / "_" / "." / "-")`. `Repo::parse` requires two such names joined by one `/`. The RFC grammar matches that implementation. The probe oracle rejected empty, whitespace, `*`, URL-shaped, three-segment, and bare-repository samples.
- Limits: The executed oracle is a Python restatement of the inspected Rust grammar, not an invocation of the compiler.

### H-C-11

- Proposition: The RFC validation strategy no longer cites observable cases in an original draft absent from the sealed tree.
- Asserting source: prior F-6; current validation section.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: RFC validation strategy; E-H-11 needle `rfc_original_draft: false`.
- Reasoning: The phrase "original draft" is absent. Validation now lists falsifiers and named acceptance cases that live on the RFC page.
- Limits: The listed cases are future implementation tests. This pull request does not add those tests.

### H-C-12

- Proposition: The RFC now distinguishes a confirmed missing published path from an unreadable or other contents error.
- Asserting source: prior F-7; current fetch rule and table.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: RFC fetch rule absence paragraph and observation table; R-002; R-003.
- Reasoning: Absence is a confirmed missing path after successful repository and commit reads. Other contents errors fail closed, including a 404 that is not a confirmed missing path.
- Limits: The goal sentence still says an unreadable published file fails closed. That sentence does not call a confirmed missing path unreadable.

### H-C-13

- Proposition: `README.md` and `AGENTS.md` show a build step and then a plan command, and this head has no FAQ page.
- Asserting source: RFC Motivation.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:README.md#L22-L25@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:AGENTS.md#L32-L35@2c22f8fbfbbf1975109a1cb547da3297700176fa`; sealed-tree absence of `docs/FAQ.md` and `FAQ.md`.
- Reasoning: Both files show `cargo build --release --locked -p taskalisk` and then a `target/release/taskalisk plan --repo .` command. README adds `--human`. No FAQ page exists at this head.
- Limits: The Motivation paraphrase omits README's `--human`. That omission is not the prior false claim that those files begin with `taskalisk plan --repo .`.

### H-C-14

- Proposition: A present working-tree `.taskalisk/scope.toml` is ignored as authority and reported as ignored, as one rule.
- Asserting source: prior F-10; current fetch rule, table, R-012, and validation.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: RFC lines for working-tree ignore; R-012 MUST; validation bullet.
- Reasoning: The prior three-way notice is now one MUST report when the copy exists and was ignored.
- Limits: Future behaviour. Current compiler does not load that file.

### H-C-15

- Proposition: On 2026-12-19 the installed 0.1.0 binary, run as `taskalisk plan --repo . --human` from a checkout of this repository against live GitHub, exited 2 with the finding and remedy text named in RFC Motivation.
- Asserting source: RFC Motivation.
- Assessment: UNRESOLVED
- Basis: NONE for the historical run; SOURCE for surrounding present facts.
- Evidence: RFC Motivation paragraph; H-C-13; `repo:crates/taskalisk/src/cli.rs#L1630-L1642@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:docs/topics/findings/README.md#L559-L560@2c22f8fbfbbf1975109a1cb547da3297700176fa`.
- Reasoning: The first-run command shape, missing FAQ, D3 "widen the read scope" text, and `frontmatter.invalid` remedy "fix each frontmatter.violation finding" are inspectable. The live exit, finding names, and remedy wording of that 0.1.0 run were not reproduced here.
- Limits: Packet execution notes say live GitHub planning is not required for this documentation decision. H-F-6 records the unreproduced citation.

### H-C-16

- Proposition: Today's shipped D3 text still says to widen the read scope or remove the reference, and the published-file remedy is future behaviour.
- Asserting source: RFC error-text section.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/topics/findings/README.md#L559-L560@2c22f8fbfbbf1975109a1cb547da3297700176fa`; RFC error-text section.
- Reasoning: The findings page still gives that D3 remedy. Some current CLI scope errors already name `--trust-owner` or `--trust-repo`, including plan root rejection and edit. The RFC now labels the published-file remedy as future.
- Limits: Source inspection of current remedy text, not a live doctor run.

### H-C-17

- Proposition: After the delta, accepted C2 sources, the core invariant, R-013, and the future C6 amendment name the same four future sources: home owner, published regular-file allowlist, CLI flags, and an additive operator-local grant.
- Asserting source: prior F-2 repair; current RFC policy and ADR future C2 sources.
- Assessment: SUPPORTED for those named sentences; other RFC sentences still omit the operator grant.
- Basis: SOURCE
- Evidence: RFC C2 amended future; C6 amended future; core invariant; R-013; ADR future C2 sources; H-F-3 for remaining omissions.
- Reasoning: The prior HIGH contradiction among those four loci is closed at those loci. Goals, validation, rollout step 2, and R-010 still omit the grant.
- Limits: Omission in a MAY requirement's surrounding acceptance text is a remaining internal inconsistency, recorded as H-F-3.

### H-C-18

- Proposition: Merging this documentation pull request does not change the compiler, the threat model, or clone-time planning.
- Asserting source: RFC executive summary; ADR consequences; PR body.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: H-C-4; H-C-5.
- Reasoning: The diff is documentation only. Shipped scope construction and the threat-model file are unchanged.
- Limits: This does not decide whether the recorded acceptance text is coherent enough to merge.

### H-C-19

- Proposition: This repository currently publishes no CODEOWNERS file.
- Asserting source: RFC residual risk; Q-004.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: sealed-tree absence of `CODEOWNERS`, `.github/CODEOWNERS`, and `docs/CODEOWNERS`.
- Reasoning: Those three C18 paths are absent at the sealed head.
- Limits: Other files could theoretically contain CODEOWNERS text; C18 names those three paths.

### H-C-20

- Proposition: `wide-md --check` reports that the four pull-request documentation files would not change, and every relative Markdown link in those four files resolves at the sealed head.
- Asserting source: PR body test claim for `wide-md`; reader navigation.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-H-11; E-H-12; E-H-13.
- Reasoning: `wide-md --check` exited 0 on scratch copies. The sealed-tree link check found 62 links and 0 missing targets.
- Limits: Scratch copies, not an in-place run on the subject worktree. External `http` links were not fetched.

### H-C-21

- Proposition: The author's pull-request body claim that live planning still uses the home owner plus CLI flags, and that threat-model C2 and C6 remain binding until a later change, is true for plan and for the threat-model file.
- Asserting source: PR 577 body.
- Assessment: SUPPORTED for plan and the threat-model file.
- Basis: SOURCE, REPORTED
- Evidence: H-C-5; E-H-7.
- Reasoning: The body does not repeat the false doctor/execute flags sentence. The RFC and ADR do.
- Limits: PR body test counts (`python3 -m unittest discover -s tests` 188 tests) were not re-executed. Those counts are REPORTED.

### H-C-22

- Proposition: The future C2 source list in the accepted records includes an additive operator-local grant whenever a published file is missing.
- Asserting source: R-002; fetch table missing-path row.
- Assessment: CONTESTED
- Basis: SOURCE
- Evidence: R-002 and fetch table include the grant; Goals, validation, and rollout step 2 omit it.
- Reasoning: The RFC does not state one missing-file default.
- Limits: R-013 is MAY. If the grant is unimplemented, the omitted sentences match a no-grant run. R-002 still requires the grant when present.

## Findings

### H-F-1

- Related claims/contracts: H-C-6, H-C-7; RFC executive summary; ADR context paragraph; threat-model C2; issue 545 as cited by the records; acceptance obligation that the recorded policy be distinguishable from current shipped behaviour.
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: `repo:docs/rfc/0020-published-read-scope.md#L30@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:docs/rfc/0020-published-read-scope.md#L38@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:docs/decisions/0020-published-read-scope.md#L18@2c22f8fbfbbf1975109a1cb547da3297700176fa`; `repo:docs/decisions/0020-published-read-scope.md#L22@2c22f8fbfbbf1975109a1cb547da3297700176fa`; doctor and preflight citations in H-C-6.
- Impact: A security-policy reader or later implementer reads the "until implementation" sentences → treats doctor and execute preflight as already accepting `--trust-owner` and `--trust-repo` → takes a wrong current-scope action, or records a false shipped-policy fact in the acceptance documents. Doctor rejects `--trust-owner`. Execute has no such flags. ADR Context and RFC Motivation in the same files state the true home-owner-only gap.
- Severity: HIGH. The records are the security-policy acceptance of current versus future C2. The false sentence is in the repair text that was meant to state shipped behaviour. Impact if a reader relies on it is a serious integrity failure of that record.
- Prevalence: The false sentence appears in the RFC executive summary and the ADR current-behaviour paragraph. The true home-owner-only statement appears in ADR Context and RFC Motivation. A reader can meet either sentence.
- Origin: INTRODUCED. These files and sentences are part of this pull request. The delta retained the false grouping of doctor and execute with plan flags.
- Intentionality: UNKNOWN. The repair text states an intended distinction; the remaining sentence is not evidence of intent to misstate doctor and execute.
- Disclosure: UNDISCLOSED to the merge audience as a remaining defect. The same files also contain the true doctor/execute gap, so a complete reader can see both statements.
- Disposition: REQUIRED_REPAIR
- Decision relevance: The requested decision is merge as recorded acceptance of RFC-0020 and ADR-0020. A recorded acceptance that misstates current doctor and execute C2 behaviour fails the distinguishability obligation in scope.
- Next check: After any edit, re-read every current-behaviour sentence against `doctor.rs` live parameter construction and `preflight.rs` argument and parameter construction.

### H-F-2

- Related claims/contracts: H-C-9; prior F-4; RFC fetch rule; R-001; Q-005; ADR fail-closed sentence; GitHub contents API.
- Status: CONFIRMED
- Basis: SOURCE, REPORTED
- Evidence: RFC fetch rule; E-H-9: "If the content is a symlink and the symlink's target is a normal file in the repository, then the API responds with the content of the file." Raw media type: "Returns the raw file contents for files and symlinks."
- Impact: A later implementer follows the RFC permission to use the contents API when the response is a regular-file blob → GitHub returns another path's file bytes for a symlink at `.taskalisk/scope.toml` → the planner can parse followed content as the published allowlist, which is C2 authority.
- Severity: HIGH. This is the published-input integrity rule of a security-policy decision. The delta named the follow hazard and still left a contents-API test that GitHub's documented follow can satisfy.
- Prevalence: The permission sentence is in the accepted fetch rule. Implementation is future. Prevalence today is the presence of the defective acceptance test, not a shipped loader.
- Origin: INTRODUCED. The prior edition named a contents-API fetch. The repair added the regular-file rule and the contents-API permission.
- Intentionality: NO as to allowing followed content. The RFC says followed content is never parsed. The remaining defect is the insufficient contents-API test.
- Disclosure: DISCLOSED in part: the RFC states that the contents API follows an in-repository symlink. The remaining hole is that the permitted contents-API test does not detect that follow when GitHub returns file content.
- Disposition: REQUIRED_REPAIR
- Decision relevance: Acceptance of RFC-0020 as the Editor's Edition includes the fetch rule implementers will follow. A fetch rule that still permits a contents-API read GitHub documents as returning another file's bytes fails the published-input contract.
- Next check: A bounded contents-API fetch of a symlink-to-file path on a throwaway public repository, recording media type, `type`, `sha`, and returned bytes. Not executed here.

### H-F-3

- Related claims/contracts: H-C-17, H-C-22; prior F-2; R-002; R-010; R-013; Goals; validation; rollout.
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: RFC Goals missing-file bullet; validation missing-file bullet; rollout step 2 "A missing file keeps the home-owner default."; R-010 "published-file or CLI grant"; error-text sentence that includes the operator grant if R-013 is implemented; R-002 and the missing-path table row that include the grant.
- Impact: An implementer uses Goals, validation, rollout, or R-010 as the acceptance list → omits the additive operator grant from missing-file scope or from the out-of-scope remedy → implements a future C2 union different from R-002, the fetch table, the core invariant, and the error-text section.
- Severity: MODERATE. The core C2, invariant, R-013, and future C6 sentences now agree. Remaining omissions are bounded to missing-file defaults and the MUST remedy list. They can still produce the wrong future scope or remedy.
- Prevalence: Four RFC loci omit the grant; four other loci include it.
- Origin: INTRODUCED. The operator grant is part of the accepted future design in this pull request. The delta aligned some loci and left others.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED as a remaining contradiction.
- Disposition: REQUIRED_REPAIR
- Decision relevance: The accepted Editor's Edition must be internally coherent. An implementer cannot satisfy both the missing-file goal and R-002 if R-013 is later implemented.
- Next check: After any edit, list every missing-file and out-of-scope-remedy sentence and compare it with R-002, R-010, R-013, and the fetch table.

### H-F-4

- Related claims/contracts: prior F-1; RFC executive summary C6 sentence; core invariant; ADR consequences C6 bullet; threat-model C2 and C6.
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: `repo:docs/rfc/0020-published-read-scope.md#L32@2c22f8fbfbbf1975109a1cb547da3297700176fa` "C6 is amended"; `repo:docs/rfc/0020-published-read-scope.md#L144@2c22f8fbfbbf1975109a1cb547da3297700176fa` core invariant in the present tense, without a future label; `repo:docs/decisions/0020-published-read-scope.md#L43@2c22f8fbfbbf1975109a1cb547da3297700176fa` "C6 is amended"; current threat-model C2 and C6 unchanged.
- Impact: A security-policy reader reads an unlabeled amendment sentence → treats C6 or the core invariant as already changed → obeys a policy the threat-model file does not yet contain. Nearby sentences say the threat model remains binding and the decision is not implemented.
- Severity: MODERATE. The prior HIGH present-tense live-fetch description is largely repaired. Remaining unlabeled amendment sentences are a bounded impairment because the same pages also say the amendments are future and the current threat model remains binding.
- Prevalence: Three unlabeled present-tense amendment or invariant sentences remain, against multiple future/not-implemented labels.
- Origin: INTRODUCED, residual after the F-1 repair.
- Intentionality: UNKNOWN
- Disclosure: Partially disclosed by surrounding future-behaviour labels.
- Disposition: REQUIRED_REPAIR
- Decision relevance: Scope requires the recorded policy to be distinguishable from current shipped behaviour. Unlabeled "C6 is amended" sentences still speak as current policy.
- Next check: Search the four files for present-tense amendment and fetch language that lacks a future or "until implementation" label.

### H-F-5

- Related claims/contracts: prior F-11 restated; H-C-15; RFC Motivation.
- Status: CONFIRMED as an unreproduced citation; the historical run itself remains UNRESOLVED.
- Basis: SOURCE for the citation; NONE for the run.
- Evidence: RFC Motivation; H-C-15.
- Impact: A reader treats the 2026-12-19 0.1.0 live-run paragraph as verified observation → relies on exit status, finding names, and remedy wording that this inquiry did not reproduce.
- Severity: LOW. The surrounding first-run facts are source-supported. The unreproduced paragraph is motivational evidence, not the C2 contract.
- Prevalence: One Motivation paragraph.
- Origin: INTRODUCED. The date and command were updated in the delta; the run remains unreproduced here.
- Intentionality: UNKNOWN
- Disclosure: The RFC presents the run as fact. This inquiry discloses that it did not reproduce it.
- Disposition: FOLLOW_UP
- Decision relevance: Does not by itself prevent a documentation acceptance decision if the contract text is otherwise coherent. It remains a coverage limit on the Motivation anecdote.
- Next check: Reproduce `taskalisk plan --repo . --human` with the installed 0.1.0 binary from a scratch checkout, preserving stdout, stderr, exit, and receipt identity. Not executed here.

### H-F-6

- Related claims/contracts: ADR decision fail-closed list; RFC R-001; validation list.
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: ADR "A symlink, directory, or submodule at the published path fails closed."; RFC R-001 "other non-regular object"; validation list names symlink, directory, or submodule and does not name other non-regular objects.
- Impact: An implementer follows the ADR or validation list → fails closed on symlink, directory, and submodule only → may accept another non-regular object that R-001 rejects.
- Severity: LOW. The RFC fetch rule and R-001 already require other non-regular objects to fail closed. The ADR and validation list are narrower summaries.
- Prevalence: ADR decision paragraph and RFC validation list.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED as a narrower summary.
- Disposition: FOLLOW_UP
- Decision relevance: LOW follow-up. The RFC MUST rule remains the wider contract.
- Next check: Compare ADR and validation fail-closed lists with R-001 after any edit.

## Prior findings rechecked at the sealed head

These rows recheck F-1 through F-12. They are not current conclusions copied from round 1.

| Prior ID | Prior mechanism | Recheck at sealed head | Current local ID |
| --- | --- | --- | --- |
| F-1 | Accepted records described live fetch and amended C2/C6 in the present tense while the compiler and threat model were unchanged. | Largely repaired: Editor's Edition banner, future/not-implemented labels, indexes, and ADR status now say the behaviour is future and current C2/C6 remain binding. Residual unlabeled "C6 is amended" and present-tense core invariant remain. Separate remaining defect: current doctor/execute behaviour is misstated. | Residual: H-F-4. New current-behaviour defect: H-F-1. |
| F-2 | Accepted C2 source list, core invariant, R-013, and C6 status sentences contradicted one another. | Those named loci now include the operator grant and label R-013 and C6 as future. Remaining omissions in Goals, validation, rollout step 2, and R-010. | Residual: H-F-3. |
| F-3 | Residual-risk and C1 sentences claimed publishing never trusts authors and that C1 contains a malicious list, while current C1 trusts OWNER. | Repaired. RFC and ADR now say C1 still runs, admitting a repository makes OWNER count, and T06 is not contained by admission. Matches current C1. | None. |
| F-4 | RFC named a contents-API fetch and also said the GitHub blob is the only published input; contents API can follow a symlink. | Partially repaired: regular-file blob, fail-closed non-regular objects, digest of bytes parsed. Remaining hole: contents API still permitted when the response is a regular-file blob, while GitHub documents that a symlink to a file returns the file content. | H-F-2. |
| F-5 | Parser rejection list did not require current L1 and owner/repo grammar. | Repaired. Grammar matches `is_name` and `Repo::parse`. R-014 added. | None. |
| F-6 | Validation cited an original draft absent from the tree. | Repaired. "original draft" is gone. Cases are on the RFC page. | None. |
| F-7 | Goal said unreadable fails closed; fetch table treated HTTP 404 as absence. | Repaired at the fetch rule: confirmed missing path versus other contents errors. | None. |
| F-8 | Motivation cited README, AGENTS, and a FAQ as beginning with `taskalisk plan --repo .`. | Repaired. Motivation now cites the build step and says this head has no FAQ. | None. |
| F-9 | RFC file did not use the words Editor's Edition. | Repaired. Banner present. | None. |
| F-10 | Working-tree notice stated three ways. | Repaired. One MUST report when a working-tree copy exists and was ignored. | None. |
| F-11 | Motivation reported a live 0.1.0 plan run the prior case did not reproduce. | Still unreproduced. Date and command were updated. | H-F-5. |
| F-12 | Error-text section described future remedies without an implementation-status label. | Repaired. Future remedies labelled; today's D3 text identified. | None. |

## Attempts

### H-A-1

- Hypothesis: The four documentation files contain relative links that do not resolve at the sealed head.
- Attacked contract: indexes and records must be readable from the documentation tree.
- Method/setup/inputs/oracle/control: extract Markdown links from sealed blobs; resolve relative to each page; `git cat-file -e` at the sealed head. Control: RFC and ADR self-links and index links.
- Outcome: NOT_REPRODUCED. 62 links, 0 missing.
- Finding IDs: none
- Artifacts: E-H-12
- Limits: External URLs not fetched. Frontmatter `related` entries that are not Markdown links were checked only for `../threat-model.md` and `README.md` by path inspection.

### H-A-2

- Hypothesis: `wide-md --check` would rewrite the four files.
- Attacked contract: PR body claim; documentation wrapping.
- Method/setup/inputs/oracle/control: scratch copies under the Holmes write directory; `wide-md --check` on the four files. Oracle: exit 0 and "0 would change".
- Outcome: NOT_REPRODUCED. Exit 0. `wide-md: 0 would change, 4 unchanged, 0 failed`.
- Finding IDs: none
- Artifacts: E-H-11, E-H-13
- Limits: Scratch copies. Subject worktree not written.

### H-A-3

- Hypothesis: RFC L1 grammar rejects the shapes R-014 says to reject and accepts the first published name.
- Attacked contract: R-014; CLI grammar.
- Method/setup/inputs/oracle/control: Python oracle matching inspected `is_name` and `Repo::parse`; samples listed in E-H-11.
- Outcome: NOT_REPRODUCED as a grammar mismatch. Accepted names passed; empty, space, `*`, URL, three-segment, bare repo, and owner-with-slash failed.
- Finding IDs: none
- Artifacts: E-H-10, E-H-11
- Limits: Oracle is not the compiler.

### H-A-4

- Hypothesis: Current doctor and execute use home owner plus `--trust-owner` and `--trust-repo`.
- Attacked contract: RFC and ADR current-behaviour sentences.
- Method/setup/inputs/oracle/control: read doctor parse, doctor live parameters, execute parse, execute preflight parameters. Oracle: flags accepted and inserted into `read_scope`.
- Outcome: CONFIRMED_FINDING. The hypothesis is false. H-F-1.
- Finding IDs: H-F-1
- Artifacts: source citations in H-C-6
- Limits: Source inspection, not a CLI invocation.

### H-A-5

- Hypothesis: GitHub contents API returns only the blob at the requested path, so a regular-file response is the published blob.
- Attacked contract: RFC fetch rule contents-API permission.
- Method/setup/inputs/oracle/control: read GitHub REST contents documentation. Oracle: whether a symlink to a file can return file content.
- Outcome: CONFIRMED_FINDING. GitHub documents that a symlink whose target is a normal file returns the file content. H-F-2.
- Finding IDs: H-F-2
- Artifacts: E-H-9
- Limits: Documentation, not a live API call. RFC claim about reported symlink blob identity not executed.

### H-A-6

- Hypothesis: Reproduce the Motivation live 0.1.0 plan run.
- Attacked contract: RFC Motivation historical claim.
- Method: not run. Packet says live GitHub planning is not required. Running the product against the subject checkout would write receipts.
- Outcome: NOT_ATTEMPTED
- Finding IDs: H-F-5
- Artifacts: none
- Limits: Historical claim remains UNRESOLVED.

### H-A-7

- Hypothesis: Live contents-API fetch of a symlink-to-file path.
- Attacked contract: H-F-2
- Method: not run. Would need a repository with a controlled symlink and network writes or a public fixture. Not available as a bounded sealed-tree probe.
- Outcome: NOT_ATTEMPTED
- Finding IDs: H-F-2 rests on GitHub documentation plus the RFC text.
- Artifacts: E-H-9
- Limits: Live confirmation remains a next check.

## Coverage limits

- Compiler, doctor, execute, threat-model rewrite, and `.taskalisk/scope.toml` implementation were inspected only as current shipped contracts. They were not reviewed as implementation work.
- Live GitHub planning was not executed. H-C-15 and H-F-5 remain unreproduced.
- GitHub contents-API symlink following was not executed against a live repository. H-F-2 uses GitHub's published documentation.
- The RFC claim that a followed contents response reports the symlink blob identity was not independently executed.
- Author test counts in the pull-request body were not re-run.
- Round-1 testimony, sibling reports, CASE_FILE, and checker papers were not read.
- Packet `evidence_locations` listed round-1 Holmes and Moriarty evidence paths. Those paths were not read.
- The stateful code review reference was not included in the Holmes packet and was not applied.
- FAQ checkout `~/git/taskalisk` was not used as evidence. Probe cwd recorded that path; the probe did not read it.
- Documentation standards that describe only default-branch living references were applied only as context. RFC and ADR pages are decision records for future behaviour, labelled as such except where findings say otherwise.
- No claim is made that every sentence in the 225-line RFC was exhaustively enumerated beyond the delta hunks, prior findings, acceptance criteria, and surrounding contracts named here.

## Next checks

- Re-read current-behaviour sentences against doctor and execute after any documentation edit.
- Decide a fetch method that can prove the bytes are the regular-file blob at `.taskalisk/scope.toml`, and remove or qualify the contents-API permission accordingly.
- Align missing-file and R-010 sentences with R-002 and R-013.
- Label remaining present-tense C6 and core-invariant sentences as future, or otherwise bind them to the later threat-model update.
- Optionally reproduce the Motivation live run and a contents-API symlink fetch under bounded controls.

## Local ID list

| ID | Severity | Status | Disposition |
| --- | --- | --- | --- |
| H-F-1 | HIGH | CONFIRMED | REQUIRED_REPAIR |
| H-F-2 | HIGH | CONFIRMED | REQUIRED_REPAIR |
| H-F-3 | MODERATE | CONFIRMED | REQUIRED_REPAIR |
| H-F-4 | MODERATE | CONFIRMED | REQUIRED_REPAIR |
| H-F-5 | LOW | CONFIRMED | FOLLOW_UP |
| H-F-6 | LOW | CONFIRMED | FOLLOW_UP |

Zero Agency decision is issued in this report.
