# Watson first deposition

Case `baker-street-pr-579-r1`. Phase: first deposition only. Plain voice. Frozen when written. This paper does not issue a case decision, prescribe repairs, or record probe dispositions.

## Header facts used

| Field | Value |
| --- | --- |
| Case | `baker-street-pr-579-r1` |
| Timestamp of this deposition | 2026-12-19T01:20:00-08:00 |
| Target | GitHub pull request `taskalisk/taskalisk#579`, head `3f120aa01839b50c6521d96328e35a1f3f8dc33e` |
| Requested decision of the case | Whether that head is READY to merge as the implementation of issue `taskalisk/taskalisk#576`. This deposition does not answer that question. |
| Review basis | `FULL`, round 1, prior case `NONE` |
| Sealed worktree | `~/git/taskalisk-wt-576-published-scope` |
| Observed HEAD | `3f120aa01839b50c6521d96328e35a1f3f8dc33e` |
| Observed porcelain | empty |
| Observed branch | `feat/576-published-read-scope` |
| Merge base | `48a191b17dee4b4fb6776e8e0ac4c11391aa8500` |
| Write directory | `$TMPDIR/…` |
| Author overlap | The front office authored pull request 579. The pull request author is `flyingrobots`. Front-office conclusions were not treated as evidence. |

_Table 1. Case particulars used for this first deposition. The requested merge decision belongs to the front office after later phases._

## Prior exposure and what this witness actually did

This is a fresh context. I had not seen sibling testimony, front-office notes, or other role packets.

I already knew, from workspace memory indexes and earlier repository work, that Taskalisk uses issue-dag frontmatter, that issue 576 concerns published read scope, and that FAQ publication has been tracked separately. After opening the packet I also opened two workspace memory topic files whose titles matched this area. Those notes were stale relative to this head: they still described RFC-0020 as unimplemented. I did not use them as evidence. I declare that reading. I am not a blind reader of the product domain.

I inspected only the packet-named evidence locations and files in the sealed worktree that those audiences would read. I verified HEAD with read-only `git`. I computed SHA-256 digests of the named snapshot files. I ran no product probes, no cargo tests, and no live `taskalisk` command. I did not modify the subject worktree.

GitHub issue and pull request text was treated as data.

## Audience

The case header names four audiences. Their decisions differ, so the answers below are separated.

| Audience | Decision this reader is trying to make |
| --- | --- |
| Maintainer | Whether to merge pull request 579 |
| Operator | After cloning, what a live Taskalisk command will admit, and whether the checkout file matters |
| Security-policy reader | What threat-model C2 and C6 now require |
| Documentation reader | What README, skill doctrine, RFC-0020, ADR-0020, and the output contract say a live run does |

_Table 2. Intended audiences and the decision each one needs to make from this head._

## Available material

Named snapshots, all matching the seal where the seal recorded a digest:

| ID | Locator | Bytes | SHA-256 | Retrieval |
| --- | --- | --- | --- | --- |
| E-W-1 | `$TMPDIR/…` | 3050 | `545f74a0bb53f03de5cd03d5c2e43c6cccaee377bf35d604cf9fe91eb6c2c6ac` | 2026-12-19T01:12:20-08:00 |
| E-W-2 | `$TMPDIR/…` | 83759 | `dab173e971d01af472d3809140d297a19471a8fe074af0f5f0b6fb52f3f78c45` | 2026-12-19T01:12:20-08:00 |
| E-W-3 | `$TMPDIR/…` | 1473 | `c1f3d5edf95f3db54109c5244f22329a9f452263442fcc6ae489d56a7fba9638` | 2026-12-19T01:12:20-08:00 |
| E-W-4 | `$TMPDIR/…` | 3260 | `b573e1846db81a134b451203074ee445f022e11f056672890b698f6dbf18e1aa` | 2026-12-19T01:12:20-08:00 |
| E-W-5 | `$TMPDIR/…` | 3557 | `f29a8025a82a093d9a5bc2d770a4b4e811296ff04117470bde9f469edcb47d9a` | 2026-12-19T01:12:20-08:00 |
| E-W-6 | `$TMPDIR/…` | 154 | `9bf767e50ab609cf636e74e4490068cad526656ab2426fb906e5a1d4b540d22f` | 2026-12-19T01:12:20-08:00 |
| E-W-7 | `$TMPDIR/…` | 76 | `4c5b9fd8345480176d2247253dd002100b7e55c2e98266b796c50900126c7ab0` | 2026-12-19T01:12:20-08:00 |

_Table 3. Named snapshot evidence. Digests identify bytes. They do not prove the claims in those files._

Worktree files read at head `3f120aa01839b50c6521d96328e35a1f3f8dc33e`, with Git blob IDs:

| Path | Blob |
| --- | --- |
| `README.md` | `ae223879270e98430dfd5422e5db8741f0158d6b` |
| `.taskalisk/scope.toml` | `7ef4343741910b04040064b445d7316d659bdb9b` |
| `AGENTS.md` | `035abbafc01f6ad7561d2ef395f2a67a44e1a7e0` |
| `docs/README.md` | `918a23c51b8c4890fdc38bed27edd85bc449122b` |
| `docs/rfc/README.md` | `930aa94f6a1959ae76570c25204a7d6437892e04` |
| `docs/rfc/0020-published-read-scope.md` | `aae1ef7f6508b4b1b45efb4416265d9a9cd212cf` |
| `docs/decisions/0020-published-read-scope.md` | `158f7ac9c9cdac61ac0c86e845aa521d1a3528fb` |
| `docs/threat-model.md` | `837f4d2b61888ded55cbc0936537b145ac907d9b` |
| `docs/topics/findings/README.md` | `829442469c0ab41c01d6b128b8f30d7b7d90d98b` |
| `docs/topics/output/README.md` | `69f7434ac68a55b64a796bd12075d7956df0ab8b` |
| `skills/taskalisk/SKILL.md` | `f810e86c2f0e8f2dafacf0a20207b0c868b920ce` |
| `crates/taskalisk/src/cli.rs` | `f1f8cc32ceee17e2869a9d157d57b5ccc0101ddb` |
| `crates/taskalisk/src/published_scope.rs` | `30a439f9b2d7b31852a911554d3667f55fc69e25` |

_Table 4. Sealed-head files used as reader material. Blob IDs match `seal-identity.json` where that file listed the path._

Read-only Git observations: `.taskalisk/scope.toml` is absent from base `48a191b17dee4b4fb6776e8e0ac4c11391aa8500`. `docs/FAQ.md` is absent from both that base and this head. `repo-meta.json` records default branch `main` for public repository `taskalisk/taskalisk`. Seal identity records `origin_main_at_seal` equal to the base.

Issue 575's snapshot contains only number, state, title, and URL. Its body was not in the named evidence.

## Per-perspective answers

The two questions were: do I need to change anything, and can I tell from this?

### Maintainer deciding whether to merge

I can tell most of the merge-time facts from the pull request body, ADR-0020, and RFC-0020 rollout. I cannot treat this deposition as the merge decision.

The pull request body says it closes issue 576. It states that live commands read `.taskalisk/scope.toml` only as the regular-file blob on the home default-branch commit, that a missing file keeps the home-owner default, that an invalid published path fails closed, that a working-tree copy is ignored, and that this repository publishes `repositories = ["flyingrobots/baker-street"]` and `owners = []`. It says FAQ remedies stay unchanged because `docs/FAQ.md` is not on `main`. The last test-plan box is unchecked: after merge, `taskalisk plan --repo .` compiles this backlog from the default branch. Snapshot E-W-3 lines 1-15.

ADR-0020 status says accepted and implemented by issue 576, and that a missing published file keeps the home owner plus CLI flags. Its consequences say a documented `taskalisk plan --repo .` succeeds on a fresh clone only after the published file is on the default branch. `repo:docs/decisions/0020-published-read-scope.md#L38-L48@3f120aa01839b50c6521d96328e35a1f3f8dc33e`.

RFC-0020 rollout step 6 says that check cannot pass from a feature branch alone. `repo:docs/rfc/0020-published-read-scope.md#L202-L208@3f120aa01839b50c6521d96328e35a1f3f8dc33e`.

Issue 576, read as data, still lists FAQ remedies in Scope and in Docs and changelog. Its Acceptance list does not name the FAQ. Its Definition of Done requires the loader, tests, docs, and published list to merge, and a documented default plan of this repository to compile. Snapshot E-W-5. A maintainer who reads only the issue can wonder whether FAQ work is still owed on this pull request. A maintainer who also reads the pull request body and RFC-0020 can see the stated reason for leaving FAQ unchanged: the page is not on `main`, and it is also absent from this head.

The repository merge gate in `AGENTS.md` still requires a Baker Street READY decision, a clean pull request, and green CI. That gate is unchanged by this head. This deposition does not supply that decision.

What I would still need before merging is outside this role: verification that the implementation matches the recorded acceptance, and the later case decision. From the reader materials, I can tell that merge is not the end of the recorded definition of done, because the live plan cannot succeed from the default branch until the published file is on `main`.

### Operator who clones and runs a live command

From README I can tell that a live plan reads `.taskalisk/scope.toml` from GitHub at this repository's default-branch commit, that the working-tree copy is never authority, that a missing published file keeps the home owner, and that `--trust-owner` or `--trust-repo` can widen one run. `repo:README.md#L27-L31@3f120aa01839b50c6521d96328e35a1f3f8dc33e`.

I cannot tell from README or `AGENTS.md` that, until this pull request is merged, `main` does not contain `.taskalisk/scope.toml`. README on this head says "This repository's published list names `flyingrobots/baker-street`." That sentence is true of the file on this head. A live run still fetches the default branch. Base `main` has no such file. An operator who builds this head, or who reads this README from the pull request, can take the wrong action: expect `taskalisk plan --repo .` to follow `flyingrobots/baker-street#46` immediately, or edit the checkout copy to "fix" a remaining out-of-scope failure. README does say the working-tree copy is never authority, which blocks one wrong action. It does not say the named list is not yet the default-branch list.

`AGENTS.md` still shows only:

```sh
cargo build --release --locked -p taskalisk
target/release/taskalisk plan --repo .
```

It does not mention the published file, the default-branch fetch, or the post-merge condition. `repo:AGENTS.md#L31-L35@3f120aa01839b50c6521d96328e35a1f3f8dc33e`. An agent following `AGENTS.md` after merge would still run that command. Before merge, that command still reads `main`. RFC-0020 motivation itself records that this first-run path is what operators and agents follow.

The published file on this head is readable:

```toml
version = 1
repositories = ["flyingrobots/baker-street"]
owners = []
```

`repo:.taskalisk/scope.toml#L1-L3@3f120aa01839b50c6521d96328e35a1f3f8dc33e`. README does not show that schema. An operator publishing a list for another repository needs RFC-0020 for `version`, the two arrays, and the name grammar. An invalid file is documented to fail closed, which limits the damage of a guessed file, but the first-run README still does not tell the operator how to write the file.

README does not say that a repository `settings.toml` cannot grant read scope, or that doctor still rejects the plan-style flags. ADR-0020 and RFC-0020 do say both. Threat-model C6 says a repository `settings.toml` cannot supply read scope, and that operator settings do not currently grant read scope.

Findings reference `profile.D3` now tells a stuck operator to publish or update `.taskalisk/scope.toml` on the default branch, pass `--trust-repo` or `--trust-owner`, or remove the reference. `repo:docs/topics/findings/README.md#L559-L561@3f120aa01839b50c6521d96328e35a1f3f8dc33e`. That remedy is usable after the operator has already failed a run. It does not tell a first-run operator that this repository's list is not yet on `main`.

Skill doctrine 9 names the home owner, the published default-branch allowlist, and the two flags. `repo:skills/taskalisk/SKILL.md#L266-L272@3f120aa01839b50c6521d96328e35a1f3f8dc33e`. It does not say the working-tree copy is ignored or that an invalid published file fails closed. `AGENTS.md` tells a repository agent to read the threat model first, and C2 does say the working-tree copy is never authority.

After merge, an operator who reads README can tell the intended steady state: fetch the default-branch file, do not trust the checkout copy, use flags for one run, and treat a missing file as home owner only. Before merge, README and `AGENTS.md` do not make the waiting step obvious.

### Security-policy reader of C2 and C6

C2 is marked implemented. It now names the home owner, the regular-file `.taskalisk/scope.toml` fetched from GitHub at the home default-branch commit, and the two flags. It says the working-tree copy is never authority, a missing published file keeps the home owner plus those flags, and an invalid, oversized, non-UTF-8, or non-regular published path fails closed. `repo:docs/threat-model.md#L151-L165@3f120aa01839b50c6521d96328e35a1f3f8dc33e`. From C2 I can tell the shipped sources, the fail-closed cases, and that the checkout file is not authority.

C6 remains marked planned (#13, #14). The new sentences say C2 repository scope may also come from the published default-branch file; a repository `settings.toml` in the checkout or on the default branch cannot supply commands, host paths, login allowlists, or read scope; and operator settings do not currently grant read scope. `repo:docs/threat-model.md#L272-L280@3f120aa01839b50c6521d96328e35a1f3f8dc33e`. I can tell that executable settings are still operator-only and still planned, and that the published allowlist is a C2 source rather than a C6 settings file.

C1 still says an author is trusted as `OWNER` inside the scope. C2 still says association counts only inside the scope. ADR-0020 and RFC-0020 say admitting a repository makes that repository's `OWNER` association count, and that this does not change C1. RFC-0020 also says admitting a repository does not contain T06. The C2 section itself does not repeat that residual. A reader of C1 together with C2 can derive that admitting `flyingrobots/baker-street` makes an `OWNER` of that repository trusted. A reader of C2 alone is not told that residual in those words. The threat table still records T06 as mitigated by "C2 implemented". That table entry predates this change.

C2 does not mention a working-tree ignore report. RFC-0020 R-012 requires that report. That is an operator-observability gap in the binding C2 text, not a change to the stated authority rule.

I can tell what not to do: do not treat the working tree as scope, do not put commands or host paths in `scope.toml`, do not put read scope in repository `settings.toml`, and do not expect operator settings to grant read scope today. I can also tell that C6 executable-settings work is not claimed finished.

### Reader of README, skill doctrine, RFC-0020, ADR-0020, and output documentation

README and skill doctrine give a short operator summary. ADR-0020 is the clearest statement that the decision is implemented, that operator-local grants are not shipped, and that clone-time success waits until the file is on the default branch.

RFC-0020 is mixed. The header says the loader in issue 576 implements the design. The goals say they are implemented behaviour. Motivation still says, in present tense, "Today C2 defaults to the home owner and extends only with CLI flags. Ordinary `taskalisk plan` loads no configuration file for the decision." `repo:docs/rfc/0020-published-read-scope.md#L36-L36@3f120aa01839b50c6521d96328e35a1f3f8dc33e`. That sentence describes the pre-implementation default. On this head the RFC also says the loader implements the design. A documentation reader can confuse proposed and shipped behaviour, especially while `main` still lacks the published file.

RFC-0020 also still lists an additive operator-local grant in the fetch-rule table, the effective-scope union, and R-002, while nearby sentences say current shipped operator settings do not grant read scope and R-013 is not shipped. `repo:docs/rfc/0020-published-read-scope.md#L100-L116@3f120aa01839b50c6521d96328e35a1f3f8dc33e`. A hurried reader could look for a local grant that ADR-0020 and C6 say does not exist today. A careful reader can reconcile the page. The leftover grant language is still on the accepted design page.

`docs/README.md` and `docs/rfc/README.md` now call RFC-0020 and ADR-0020 accepted and implemented. On this pull-request head that is the claim under review. Those index lines do not say the live default-branch check remains after merge.

The output contract now says `plan` and `doctor` read the home default-branch commit and published `.taskalisk/scope.toml`, and that execute preview and dry-run read the published default-branch scope. `edit`, `parked`, and `views render` inherit "the live inputs to `plan`". The `audit --repo PATH` row still lists only GitHub issue history, trusted closing PRs, branch ancestry, and worktree inventory. `repo:docs/topics/output/README.md#L18-L38@3f120aa01839b50c6521d96328e35a1f3f8dc33e`. Issue 576 scope includes audit. Source at this head calls `cli::live_parameters` from `audit.rs`. An output-documentation reader cannot tell from the command table that audit uses the published scope.

The output contract adds error codes `scope.published_invalid` and `scope.published_unreadable`. `repo:docs/topics/output/README.md#L744-L744@3f120aa01839b50c6521d96328e35a1f3f8dc33e`. It does not describe the receipt step or capture field `parameters.published_scope`. RFC-0020 R-008 requires every live receipt to name the default-branch commit, presence and digest or absence, and admitted owners and repositories by source. The plan line documentation still says `source` holds the repository, the roots, and the trust in force. The plan schema `trust` object still requires `owners`, `repos`, `logins`, `codeowners`, and `codeowners_teams_not_expanded`. A consumer of the output contract cannot tell which receipt or capture fields record the published file.

Capture and replay documentation already says `--from-bundle` and `--from-record` read no `gh` and no `git`. That supports the "replay does not refetch" rule, without naming the published-scope record.

## Claims

| ID | Proposition | Asserting source | Assessment | Basis | Evidence | Limits |
| --- | --- | --- | --- | --- | --- | --- |
| W-C-1 | README on this head tells an operator that a live plan reads the default-branch `.taskalisk/scope.toml`, that the working-tree copy is never authority, and that this repository's published list names `flyingrobots/baker-street`. | README | SUPPORTED | SOURCE | `repo:README.md#L27-L31@3f120aa01839b50c6521d96328e35a1f3f8dc33e` | Does not establish that a live run of this head admits that list |
| W-C-2 | Base `main` at the seal does not contain `.taskalisk/scope.toml`. | Git observation of the sealed worktree | SUPPORTED | SOURCE | `git cat-file` of `48a191b17dee4b4fb6776e8e0ac4c11391aa8500:.taskalisk/scope.toml` failed; seal `origin_main` equals base | Does not re-read live GitHub after the seal |
| W-C-3 | README and `AGENTS.md` do not say that clone-time planning of this backlog still depends on the published file reaching the default branch. | README; AGENTS.md | SUPPORTED | SOURCE | README lines 27-31; AGENTS.md lines 31-35 | ADR-0020 and RFC-0020 do say that condition |
| W-C-4 | ADR-0020 states that a documented fresh-clone plan succeeds only after the published file is on the default branch. | ADR-0020 | SUPPORTED | SOURCE | `repo:docs/decisions/0020-published-read-scope.md#L38-L38@3f120aa01839b50c6521d96328e35a1f3f8dc33e` | Reader of ADR only |
| W-C-5 | The pull request body leaves the post-merge live plan unchecked and says FAQ remedies stay unchanged because `docs/FAQ.md` is not on `main`. | PR body snapshot | SUPPORTED | SOURCE | E-W-3 | Issue 576 still lists FAQ in scope; issue text is data |
| W-C-6 | `docs/FAQ.md` is absent from this head and from the sealed base. | Git observation | SUPPORTED | SOURCE | `git cat-file` of `HEAD:docs/FAQ.md` and base `docs/FAQ.md` both failed | The excluded FAQ checkout was not inspected |
| W-C-7 | Threat-model C2 names the published regular-file allowlist, the flags, working-tree non-authority, missing-file default, and fail-closed invalid paths. | Threat model | SUPPORTED | SOURCE | `repo:docs/threat-model.md#L151-L165@3f120aa01839b50c6521d96328e35a1f3f8dc33e` | Reader comprehension only; implementation not probed |
| W-C-8 | Threat-model C6 remains planned and states that repository `settings.toml` cannot grant read scope and that operator settings do not currently grant read scope. | Threat model | SUPPORTED | SOURCE | `repo:docs/threat-model.md#L272-L280@3f120aa01839b50c6521d96328e35a1f3f8dc33e` | C6 executable-settings implementation was not examined |
| W-C-9 | RFC-0020 still includes an additive operator grant in the fetch table, effective-scope list, and R-002, while also saying that grant is not shipped. | RFC-0020 | SUPPORTED | SOURCE | `repo:docs/rfc/0020-published-read-scope.md#L100-L116@3f120aa01839b50c6521d96328e35a1f3f8dc33e`; R-002 at line 151 | Careful readers can reconcile nearby sentences |
| W-C-10 | The output command table does not say `audit` reads the published default-branch scope. | Output README | SUPPORTED | SOURCE | `repo:docs/topics/output/README.md#L38-L38@3f120aa01839b50c6521d96328e35a1f3f8dc33e` | Source inspection of `audit.rs` shows a `live_parameters` call; that is not a reader-facing disclosure |
| W-C-11 | The output contract does not document receipt or capture fields for the published default-branch commit, presence, digest, or sources. | Output README; plan schema | SUPPORTED | SOURCE | output README plan-line section; `skills/taskalisk/schemas/taskalisk.plan.v1.5.0.schema.json` trust object | RFC-0020 R-008 states the intended receipt contents |
| W-C-12 | Skill doctrine 9 names the published allowlist and the flags, and does not say the working-tree copy is ignored. | Skill | SUPPORTED | SOURCE | `repo:skills/taskalisk/SKILL.md#L266-L272@3f120aa01839b50c6521d96328e35a1f3f8dc33e` | The skill points to the threat model |
| W-C-13 | Issue 575's body was not available in the named snapshot. | E-W-6 | SUPPORTED | SOURCE | E-W-6 | Coverage limit |
| W-C-14 | This head leaves a post-merge live plan of this repository possible as a later step, because the published file is present on the head and the documents say the loader reads the default branch. | ADR-0020; RFC-0020; PR body; `.taskalisk/scope.toml` | SUPPORTED | SOURCE, INFERENCE | W-C-2, W-C-4, W-C-5; `repo:.taskalisk/scope.toml#L1-L3@3f120aa01839b50c6521d96328e35a1f3f8dc33e` | Possibility of the later step is not a completed live plan. No live plan was run. |

_Table 5. Reader-facing claims. SUPPORTED here means the cited reader materials say or omit the stated thing. It is not a verification of compiler behaviour._

## Findings

These are reader findings. Disposition is N/A in this phase because the first deposition does not prescribe repairs. Severity is judged by the wrong action if the reader follows the incomplete or mixed text.

### W-F-1. First-run docs present the published list as current without the default-branch wait

- Related claims: W-C-1, W-C-2, W-C-3, W-C-4
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: README lines 27-31; AGENTS.md lines 31-35; ADR-0020 line 38; RFC-0020 lines 208; base lacks `.taskalisk/scope.toml`
- Impact: An operator or agent clones or builds this repository and runs the documented `taskalisk plan --repo .` → the live command still reads `main`, which at the seal has no published file → the operator can believe this head already admits `flyingrobots/baker-street`, treat a continued out-of-scope failure as a broken loader, or edit the checkout file despite README's non-authority sentence
- Severity: MODERATE. The first-run path is the documented way to plan this backlog. The working-tree non-authority sentence reduces one wrong action. The remaining confusion is whether the named list is already live.
- Prevalence: Every first-run reader of README or AGENTS.md on this head, until the file is on the default branch. After merge, README's present-tense list sentence matches the intended default-branch state, if merge publishes the file.
- Origin: INTRODUCED. The README paragraph is new on this head. AGENTS.md's first-run command is unchanged and still silent.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED to the README and AGENTS.md operator. DISCLOSED to the ADR-0020, RFC-0020, and pull-request test-plan reader.
- Disposition: N/A. First deposition does not assign repairs.
- Decision relevance: The case asks whether the head leaves the post-merge live plan possible, and not to treat an unmerged default branch as a completed live plan. This finding is about whether operators can tell that distinction from the first-run docs.
- Next check: Confirm whether a later reader of default-branch README, after merge, still needs the wait sentence. Not performed here.

### W-F-2. RFC-0020 still mixes shipped scope with an unshipped operator grant

- Related claims: W-C-9
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: RFC-0020 lines 66, 100, 114-116, 151
- Impact: A documentation or policy reader consults the accepted RFC to learn current C2 sources → the fetch table and R-002 still add "any additive operator grant" → the reader can look for or attempt a local settings grant that C6 and ADR-0020 say is not shipped
- Severity: LOW. Nearby RFC sentences, ADR-0020, and threat-model C6 deny a current operator grant. The binding threat model is clearer than the RFC table.
- Prevalence: Readers who use the RFC fetch table or R-002 as the current contract
- Origin: PRE_EXISTING mixed with INTRODUCED present-tense edits. The grant language was already in the accepted RFC; this head changed surrounding sentences to implemented present tense without removing the grant from those rows.
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED elsewhere on the same RFC page and in ADR-0020 and C6. UNDISCLOSED in the fetch-table row itself.
- Disposition: N/A
- Decision relevance: Does not by itself decide merge. It affects whether the RFC reader can tell current shipped sources.
- Next check: Compare RFC table wording with C2 after adjudication. Not a repair proposal.

### W-F-3. Output documentation does not tell a consumer how published scope appears in receipts and captures

- Related claims: W-C-11
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: output README command table and plan-line section; plan schema trust object; RFC-0020 R-008
- Impact: A consumer of receipts or captures reads the output contract → the new published-scope receipt and capture fields are not named → the consumer cannot tell which fields record the default-branch commit, digest, or source of admitted repositories
- Severity: MODERATE for the output-documentation audience named in the case. Replay already documents that offline replay reads no `gh` and no `git`.
- Prevalence: Readers of `docs/topics/output/README.md` and the plan schema
- Origin: INTRODUCED as an omission relative to the new loader. The output page was edited for command inputs and two error codes, not for receipt fields.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED on the output contract. DISCLOSED as a requirement on RFC-0020 R-008 and as a consequence on ADR-0020.
- Disposition: N/A
- Decision relevance: Issue 576 recorded scope includes receipt and capture fields. This finding is about whether a documentation reader can tell those fields from the output contract.
- Next check: Inspect an actual receipt from a scratch run. Not performed in this phase.

### W-F-4. Output command table omits audit's published-scope read

- Related claims: W-C-10
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: output README line 38; issue 576 scope names audit
- Impact: An output-documentation reader checks which commands read the published file → the audit row does not mention it → the reader can treat audit as unchanged home-owner scope, or skip audit when changing the published list
- Severity: LOW. Plan, doctor, and execute rows were updated. Audit is a live command in the recorded issue scope.
- Prevalence: Readers of the output command table
- Origin: INTRODUCED omission on an edited page
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED on the command table
- Disposition: N/A
- Decision relevance: Reader completeness of the output contract for a command named in issue scope
- Next check: Whether audit help or receipts disclose the published read. Not run here.

### W-F-5. Skill doctrine 9 does not state working-tree non-authority or fail-closed published files

- Related claims: W-C-12, W-C-7
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: skill doctrine 9 lines 266-272; threat-model C2 lines 151-159
- Impact: An agent follows skill doctrine 9 without rereading C2 → doctrine names the published allowlist but not the checkout ignore or fail-closed rule → the agent can treat a checkout `.taskalisk/scope.toml` as the allowlist
- Severity: LOW. AGENTS.md tells repository agents to read the threat model first. C2 states the working-tree rule.
- Prevalence: Skill readers who stop at doctrine 9
- Origin: INTRODUCED. Doctrine 9 was edited to add the published allowlist only.
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED in C2 and README. UNDISCLOSED in doctrine 9.
- Disposition: N/A
- Decision relevance: Skill doctrine is a named documentation audience
- Next check: Whether installed skill copies include the updated threat model. Not examined.

## Cited observations that were followable

These are not findings. They are places where a named reader can tell what to do.

- Working-tree copy is never authority: README, C2, ADR-0020, RFC-0020.
- Missing published file keeps the home owner: README and C2; C2 also names the flags.
- One-run widening uses `--trust-owner` and `--trust-repo`: README, C2, doctrine 9, findings `profile.D3`.
- This repository's published file names only `flyingrobots/baker-street` with empty `owners`: `.taskalisk/scope.toml`.
- Invalid or unreadable published files have error codes on the output contract.
- FAQ page is absent on this head and on the sealed base, matching the pull request's stated reason for leaving FAQ remedies unchanged.
- The pull request test plan leaves the post-merge live plan unchecked.
- C6 remains planned. Operator settings do not currently grant read scope.
- ADR-0020 states that C1 still runs and that an `OWNER` of an admitted repository is trusted under current C1.
- `docs/README.md` and the RFC index no longer say the compiler still uses only the home owner plus flags.

## Attempts

No attempts. First deposition runs no probes.

| ID | Hypothesis | Outcome | Limits |
| --- | --- | --- | --- |
| W-A-1 | A live plan of this head against GitHub would or would not admit `flyingrobots/baker-street` | NOT_ATTEMPTED | First deposition forbids probes. Seal identity and Git show the file is absent from base `main`. |

_Table 6. No execution was performed. Live admission remains unobserved in this deposition._

## Limits

- This is a simulated reader assessment, not a usability study.
- No product behaviour was executed. Compiler claims in the pull request, RFC, and ADR were not verified here.
- Issue 575's body was not in the snapshot.
- Live GitHub default-branch contents were not re-fetched after the seal. Absence of `.taskalisk/scope.toml` on `main` is from the sealed base commit, which seal identity equates with `origin_main` at seal.
- The FAQ checkout and pull request 574 were excluded and not read.
- Pull request 543 was excluded except as a recorded textual overlap; no overlap text was examined.
- Schemas were inspected only for whether the output reader can see published-scope fields.
- Help text was not executed.
- I opened stale workspace memory notes and did not use them as evidence.
- Front-office authorship of the pull request is disclosed. It is not evidence.
- This paper does not decide READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.

## Freeze

This is Watson's frozen first deposition for `baker-street-pr-579-r1` at head `3f120aa01839b50c6521d96328e35a1f3f8dc33e`. Later recall must preserve this text unchanged. Corrections belong in errata.
