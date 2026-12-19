# Watson first deposition

Case: `baker-street-pr-577-r3`  
Role: Watson, first deposition only  
Phase: initial inquiry  
Voice: plain  
Timestamp: 2026-12-19T00:40:00-08:00  
Target: GitHub pull request `taskalisk/taskalisk#577`, sealed head `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`  
Review basis: `DELTA_ANCESTOR` from `2c22f8fbfbbf1975109a1cb547da3297700176fa` to `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`  
Write directory: `$TMPDIR/…`  
This file is frozen first-deposition testimony. It is not a Repair Menu, not a recall, and not an Agency decision.

## Prior exposure

This context received the Watson packet and the listed sealed evidence. It did not receive sibling Holmes or Moriarty testimony, checker output, frozen papers, or r1/r2 investigator papers.

I did not open `~/git/taskalisk`. I did not write the subject worktree.

I read `$TMPDIR/…` as prior-round data for delta recheck. I did not read `$TMPDIR/…`.

While inventorying the authorized GitHub comments snapshot, I saw opening lines of a public round-2 case post and of later repair-claim comments. I treated those comments as data. I did not use them as current conclusions.

I already knew this repository is Taskalisk and that the assignment named RFC-0020. I did not load workspace memory topic files for this deposition.

Packet SHA-256 matched the assignment: `45e5738da7bcbbd099f35f4198417acaed88ff6a5fad686351c9b04134f348e1`.

## Audience

The assigned audiences, kept separate where their decisions differ:

1. Human maintainer deciding whether to merge a `.type` decision pull request.
2. Operator or agent who will later implement published read scope.
3. Reader of the documentation index, RFC index, ADR, and RFC.
4. Security-policy reader of C2 and C6.

The assignment also asked me to separate later implementer from operator. I do that below.

## Available material

Read:

- Packet `$TMPDIR/…`
- Snapshots under `$TMPDIR/…`, matching the sealed HEAD blobs in `manifest-snapshots.json`
- `docs/rfc/0020-published-read-scope.md` blob `143323855965f0f772fb1014abb1fe54a0af406e`, SHA-256 `8c77ee9fe0f23513caa2ada884f888d0c1a56d33d3849d641651d22a62d210c4`, 19949 bytes
- `docs/decisions/0020-published-read-scope.md` blob `07daca88a61ff297c4f3f9bdadd51570c2aae53f`, SHA-256 `c6d5b9ccad013ee07a7ab1220a24c492d5d75e5ce76863d21b4bf4ffcc0fb3c0`, 3955 bytes
- `docs/rfc/README.md` blob `9b52572fc91d1f8f36d0015f073b402f8bc92609`, SHA-256 `7cc8c82481613d996bf326cbd6c6bddc05c5617183affcd7be4c07be715e3bad`, 5216 bytes
- `docs/README.md` blob `318564b9520696fc6ebc5035f63af1b1b3635566`, SHA-256 `b60e7f800844c5f025f634e9399c1d238e5fb7c523dea4417ed3793c82741779`, 6507 bytes
- `docs/threat-model.md` blob `d1f5b40e201edb116762fddb2713065388844f8b` for current C1, C2, and C6 text
- Current-behaviour sources: `doctor.rs` blob `18878780ed8bd081313ff4af003ee0f1f224902a`, `preflight.rs` blob `46fd6011549189b6b0bd4ea2fa4cdecacef6e8d5`, `cli.rs` blob `fd5c51069154d0dc055847a99696f34643e8d1d3`, `settings.rs` blob `6bcbd3e80349a90624ff15f1fef08796587b5ac9`, `reference.rs` blob `02f28f01cc8c3c099632ae1a64e853f7294d5ac5`
- `README.md` blob `9c7f6c0a14d5671c552201a8d7f66ceea3d42631`, `AGENTS.md` blob `035abbafc01f6ad7561d2ef395f2a67a44e1a7e0`, `skills/taskalisk/SKILL.md` blob `ad6bd604716eb6e5e0c7f655ef150a4b27b64f74`
- `docs/topics/findings/README.md` blob `b3cb7d40fd38f25fc412c2e017dc9c5bdb49b031` for shipped D3 text
- Delta `delta-2c22f8fb-to-1a8cea36.diff` SHA-256 `a8b7b79de0e5189b06bd953c3bda8333c677d56c297270ec1372cefa3793eaf1`
- Base-to-head `diff-base-to-head.diff` SHA-256 `a69200a8748350b7de92453591178226d229f7c881c64fabd550175e95f75339`
- Prior findings `r2-findings.json` SHA-256 `4b51e8357a4c48788592a74f3a897d36fcd63d7d0c1a7573d9a5511f03a42db8`
- GitHub snapshots `pr-577.json`, `issue-575.json`, `pr-577-comments.json`, `pr-577-reviews.json`, `pr-body.sha256`
- `seal-identity.json`, `manifest-snapshots.json`

Live GitHub metadata, with the required home and config environment, showed pull request 577 still open at head `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`. Computed PR body SHA-256 matched `9bdfab4d2b9e9c3e5ec5f2bef6d18b19ca5016d465e98e81c76f15df32f34fc9`. Reviews snapshot was `[]`.

Not read: Holmes, Moriarty, checker, frozen, r1/r2 investigator papers, `r2-case.json`.

## Method

I read the four in-scope documentation files at the sealed head, both indexes, the changed hunks, surrounding contracts, and every prior finding not marked WITHDRAWN. I compared current-behaviour sentences with sealed doctor, execute preflight, plan CLI, and operator-settings source. I ran no product probes, no `wide-md`, no live `taskalisk plan`, and no GitHub contents-API experiment. Source inspection is SOURCE. Historical executions reported in the RFC or in prior finding records remain REPORTED or unreproduced here.

Issue 575, the pull-request body, and comments were read as data.

## Seal at start

Worktree `~/git/taskalisk-wt-rfc-0020`:

- HEAD `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`
- porcelain empty
- prior head `2c22f8fbfbbf1975109a1cb547da3297700176fa` is an ancestor
- one commit in the delta: `1a8cea36 docs: state current doctor and execute read scope accurately`
- files changed in the delta: the RFC and the ADR only
- files changed versus base `1b79921cbface19a81bad31c3d99b7a328f611c4`: the four in-scope documentation files

## What the delta changed

The delta rewrote five sentences.

RFC line 30 now says live planning still uses the home owner plus `--trust-owner` and `--trust-repo`; live doctor and execute preflight still build a home-owner-only scope; doctor rejects the plan-style flags.

RFC line 32 now says that after implementation, C6 is amended so C2 may also come from the published allowlist.

RFC line 144 now labels the core invariant `(future)` and starts it with “After implementation”.

ADR line 22 now matches the repaired RFC current-behaviour sentences.

ADR lines 30 and 43 now say that after implementation, C6 is amended.

The indexes did not change in this delta.

## Per-perspective answers

### Maintainer deciding whether to merge

I can tell what merge would record. The RFC calls itself the Editor’s Edition, accepted, and future required behaviour, not current shipped behaviour. The ADR accepts that RFC as future required behaviour, not implemented, awaiting human merge. Both indexes link both records. The RFC index says accepted, not yet implemented. Merging these pages would not, by the pages’ own words, change the compiler, the threat model, or clone-time planning.

I can also tell that current planning, doctor, and execute are not described as the same command. RFC line 30 and ADR line 22 now separate planning flags from home-owner-only doctor and execute preflight. A maintainer who reads those two records can distinguish recorded future policy from shipped behaviour.

What I still cannot treat as done by this merge: clone-time `taskalisk plan --repo .` on this backlog, publication of `.taskalisk/scope.toml`, a threat-model rewrite, or doctor/execute sharing the future loader. The pages say those come later. README and AGENTS first-run commands remain outside this pull request’s file set.

Issue 575’s recorded acceptance items, read as data, are the Editor’s Edition RFC, ADR-0020 accepting it, and index links to both records. Those documentary items are visible on the sealed pages. This deposition does not decide merge readiness.

### Operator who must act today

If I only need to know what to run today, the accepted pages tell me not to look for `.taskalisk/scope.toml` as current authority. Live planning still uses the home owner plus the two trust flags. Doctor and execute preflight still build a home-owner-only scope. Doctor rejects the plan-style flags. Current operator settings do not grant read scope. Threat-model C2 and C6 remain binding.

If I follow only README or AGENTS first-run commands, those pages still omit `--trust-repo`. The RFC discloses that gap. Merging this documentation change does not close it.

I would not treat the documentation-index RFC row as a complete operator runbook. That row still says the current compiler uses the home owner plus CLI flags. The RFC and ADR now say doctor and execute do not.

### Later implementer

I can follow the future design: fetch the regular-file blob at `.taskalisk/scope.toml` from GitHub at the default-branch commit; never parse the working tree or repository `settings.toml`; fail closed on unreadable or invalid published input; keep C1 after admission; leave C6 executable settings in operator files; treat R-013 as a MAY local grant.

I would still need the RFC MUST rows, not only the ADR or the validation list, for the wider fail-closed set and for the additive operator grant. The contents-API sentence still allows the contents API when the response is the regular-file blob, and it still does not name a discriminator that separates a followed symlink response from that blob. The same page already says followed content is never parsed.

The ADR names RFC-0020 and does not hyperlink the RFC file. Both indexes do link the RFC.

### Reader of the indexes, ADR, and RFC

The indexes link both records. The RFC index says accepted, not yet implemented, and that current planning still uses the home owner plus CLI flags. The documentation-index ADR row says the same about current live planning. The documentation-index RFC row says the current compiler still uses the home owner plus CLI flags.

The RFC opens with a future-behaviour banner. The ADR Status says accepted as future required behaviour, not implemented, awaiting human merge.

A reader who follows the links can tell proposed behaviour from shipped behaviour. A reader who stops at an index row, the changelog line, or ADR Status after a later merge can still miss a distinction. Those remaining gaps are recorded below.

### Security-policy reader of C2 and C6

Until a later threat-model change, the ADR tells me to obey current threat-model C2 and C6. Current C2 is the home owner, extended with `--trust-owner` and `--trust-repo`. Current C6 keeps executable settings in the operator configuration directory and is marked planned in the threat model. The RFC and ADR now label the C6 amendment and the core invariant as future, and they say the published file is a C2 declaration only.

I would not treat RFC-0020 as already rewriting C2 or C6. The pages say the amendments take effect when the later implementation updates the threat model.

Current source inspection supports the repaired current-behaviour sentences: plan unions home owner with CLI trust owners and repositories; live doctor builds parameters from default CLI arguments; doctor treats `--trust-owner` as unrecognized and rejects `--trust-repo` outside `--repository-moves`; execute preflight copies C1 login trust only and builds scope from default arguments; shipped operator settings have a login `trust` list and no read-scope grant.

## Cited observations

O-1. `repo:docs/rfc/0020-published-read-scope.md#L22@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` states Editor’s Edition, accepted design, future required behaviour, not current shipped behaviour.

O-2. `repo:docs/rfc/0020-published-read-scope.md#L30@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` and `repo:docs/decisions/0020-published-read-scope.md#L22@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` distinguish current planning flags from home-owner-only doctor and execute preflight, and say doctor rejects the plan-style flags.

O-3. At prior head `2c22f8fbfbbf1975109a1cb547da3297700176fa`, those same lines said live planning, doctor, and execute preflight still used the home owner plus the two flags.

O-4. `repo:docs/rfc/0020-published-read-scope.md#L32@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`, `#L144`, and `repo:docs/decisions/0020-published-read-scope.md#L30@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` and `#L43` now carry “After implementation”. RFC line 144 also carries `(future)`.

O-5. `repo:crates/taskalisk/src/cli.rs#L1653-L1668@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` builds plan read scope from the home owner plus `trust_owners` and `trust_repos`. `Arguments` derives Default, so those lists are empty unless flags are present.

O-6. `repo:crates/taskalisk/src/doctor.rs#L234-L237@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` treats `--trust-owner` as unrecognized. `#L277-L280` rejects `--trust-repo` outside `--repository-moves`. `#L545-L549` builds live parameters from `cli::Arguments::default()`.

O-7. `repo:crates/taskalisk/src/preflight.rs#L58-L66@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` accepts execute `--trust` and does not list `--trust-owner` or `--trust-repo`. `#L289-L292` copies C1 login trust into default arguments and builds parameters from that.

O-8. `repo:crates/taskalisk/src/runner/settings.rs#L203-L213@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` admits operator `trust` logins and no read-scope field. `#L327-L331` refuses settings inside the worktree. `#L382-L383` notices checkout `.taskalisk/settings.toml` with `symlink_metadata`.

O-9. `repo:docs/threat-model.md#L151-L161@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` is current C2: home owner plus the two flags. `#L268-L272` is current C6, marked planned.

O-10. `repo:docs/rfc/README.md#L33@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` and `repo:docs/README.md#L34-L35@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` link RFC-0020 and ADR-0020.

O-11. Sealed HEAD has no FAQ path, no `.taskalisk/scope.toml`, and no root, `.github`, or `docs` CODEOWNERS file.

O-12. `repo:README.md#L22-L25@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` shows `target/release/taskalisk plan --repo . --human`. `repo:AGENTS.md#L32-L35@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` shows `target/release/taskalisk plan --repo .`. Neither shows `--trust-repo`.

O-13. `repo:docs/topics/findings/README.md#L559-L560@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` still tells the reader to widen the read scope or remove the reference. `repo:crates/taskalisk/src/cli.rs#L1966@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` already names `--trust-owner` or `--trust-repo` for a root outside scope.

O-14. Pull-request changelog line, body SHA-256 `9bdfab4d2b9e9c3e5ec5f2bef6d18b19ca5016d465e98e81c76f15df32f34fc9`: “Added: RFC-0020 and ADR-0020 accept a published default-branch read-scope allowlist (taskalisk/taskalisk#575).”

## Claims

### W-C-1

Proposition: RFC-0020 at the sealed head is presented as the accepted Editor’s Edition and as future required behaviour, not current shipped behaviour.  
Asserting source: RFC frontmatter and line 22; issue 575 acceptance item, as data.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: O-1; RFC frontmatter `status: accepted`, `stage: accepted`.  
Limits: Presentation is not a human merge.

### W-C-2

Proposition: ADR-0020 at the sealed head records acceptance of RFC-0020 as future required behaviour.  
Asserting source: ADR lines 22, 26, and 49.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: ADR line 26 “Accept RFC-0020 (Editor’s Edition).” Status line 49.  
Limits: ADR Status still says awaiting human merge.

### W-C-3

Proposition: The RFC index and documentation index link both RFC-0020 and ADR-0020.  
Asserting source: issue 575 acceptance item, as data; the two indexes.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: O-10.  
Limits: ADR-0020 itself still names RFC-0020 without a Markdown hyperlink. See W-F-7.

### W-C-4

Proposition: The claimed F-13 repair is present: RFC line 30 and ADR line 22 now say current live planning keeps the home owner plus the two flags, while live doctor and execute preflight build a home-owner-only scope, and doctor rejects the plan-style flags.  
Asserting source: prior required repair R-1, as data; sealed RFC and ADR.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: O-2, O-3.  
Limits: The indexes were not part of that claimed repair and did not change in this delta.

### W-C-5

Proposition: Those repaired current-behaviour sentences match sealed plan, doctor, and execute-preflight source.  
Asserting source: RFC line 30 and ADR line 22.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: O-5, O-6, O-7.  
Reasoning: Plan scope is home owner plus CLI trust owners and repositories. Live doctor and execute preflight construct scope from default arguments, which add only the home owner. Doctor does not accept `--trust-owner`. Doctor accepts `--trust-repo` only with `--repository-moves`, which is not plan-style live scope widening. Execute has no plan-style trust flags.  
Limits: Source inspection only. No command was executed in this deposition. Doctor’s `--trust-repo` for repository-moves is a separate diagnostic, which the phrase “plan-style flags” can cover for a reader who continues to line 30’s planning sentence.

### W-C-6

Proposition: The claimed F-1 repair is present: RFC line 32, RFC line 144, and ADR line 43 now label the C6 amendment or the core invariant as future.  
Asserting source: prior required repair R-2, as data; sealed RFC and ADR.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: O-4. ADR line 30 is also labelled “After implementation”.  
Limits: RFC line 32 and ADR line 43 use “After implementation” rather than the parenthetical `(future)` used in the policy-amendments section. A reader of those sentences can still tell the amendment is not current.

### W-C-7

Proposition: The recorded future policy is internally coherent on the core C2 sources: home owner, published regular-file allowlist, CLI flags, and additive operator-local grant; working tree and repository `settings.toml` are not authority.  
Asserting source: RFC effective-scope section, policy amendments, core invariant, ADR future C2 sources.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: RFC lines 108-116, 140-144; ADR lines 28-32.  
Limits: Some later lists omit the operator grant. See W-F-2. Coherence of the core contract is not completeness of every summary list.

### W-C-8

Proposition: The recorded policy is distinguishable from current shipped behaviour on the accepted RFC and ADR pages.  
Asserting source: merge-as-acceptance criterion in the case header.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: O-1, O-2, O-4, O-9; RFC lines 44, 116, 134, 136-138; ADR lines 38 and 45.  
Limits: Distinguishability is weaker on the documentation-index RFC row, ADR Status after a later merge, and the changelog line. Those are recorded as findings below. This claim is about the accepted RFC and ADR pages.

### W-C-9

Proposition: Current shipped operator settings do not grant read scope.  
Asserting source: RFC line 116, ADR line 22.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: O-8.  
Limits: Settings source only. No settings file was loaded in this deposition.

### W-C-10

Proposition: Shipped D3 text still says to widen the read scope or remove the reference, and some current CLI scope errors already name the trust flags.  
Asserting source: RFC line 134.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: O-13.  
Limits: I did not inventory every CLI error string.

### W-C-11

Proposition: The 2026-12-19 installed 0.1.0 live plan run reported in RFC Motivation exited 2 with the named finding and remedy wording.  
Asserting source: RFC line 38.  
Assessment: UNRESOLVED  
Basis: NONE  
Evidence: The sentence is present. This deposition did not reproduce the run.  
Limits: Surrounding inspectable facts, such as README/AGENTS command text and doctor source, do not verify that historical execution.

### W-C-12

Proposition: Compiler implementation is absent from this pull request’s file set.  
Asserting source: case header; issue 575 scope, as data.  
Assessment: SUPPORTED  
Basis: SOURCE  
Evidence: Base-to-head diff names only the four documentation files.  
Limits: File-set observation only.

## Prior findings rechecked

Prior records are data, not current conclusions. WITHDRAWN findings F-3, F-5, F-6, F-7, F-9, F-10, and F-12 were not reopened. Spot inspection found the repaired loci those withdrawals cited still carry the later wording: C1 OWNER language, L1 grammar, Editor’s Edition banner, working-tree ignore notice, and future-labelled error text.

| Prior ID | Prior status | Reader recheck at sealed head | Local mapping |
| --- | --- | --- | --- |
| F-13 | CONFIRMED, HIGH, REQUIRED_REPAIR | Prior mechanism is absent from RFC line 30 and ADR line 22. Repaired sentences match source. | W-C-4, W-C-5 |
| F-1 | CONFIRMED, MODERATE, REQUIRED_REPAIR | Prior unlabeled C6 and invariant sentences now carry a future label. | W-C-6 |
| F-4 | CONFIRMED, MODERATE, FOLLOW_UP | Fetch rule still permits the contents API when the response is the regular-file blob, without a named discriminator for a followed symlink response. | W-F-1 |
| F-2 | CONFIRMED, LOW, FOLLOW_UP | Operator grant still omitted from goals, validation, rollout step 2, and R-010. | W-F-2 |
| F-11 | CONFIRMED, LOW, FOLLOW_UP | Motivation still reports an unreproduced live run. | W-F-3 |
| F-8 | CONFIRMED, LOW, FOLLOW_UP | RFC still cites `plan --repo .` while README shows `--human`. | W-F-4 |
| F-14 | CONFIRMED, LOW, FOLLOW_UP | ADR and validation list still omit “other non-regular object”. | W-F-5 |
| F-15 | CONFIRMED, LOW, FOLLOW_UP | ADR Status still awaits human merge. Accurate before merge. | W-F-6 |
| F-16 | CONFIRMED, LOW, FOLLOW_UP | ADR still names RFC-0020 without a hyperlink. | W-F-7 |
| F-17 | CONFIRMED, MODERATE, FOLLOW_UP | README and AGENTS first-run commands still omit `--trust-repo`. Out of this pull request’s file set. | W-F-8 |
| F-18 | CONFIRMED, LOW, FOLLOW_UP | Changelog line and the opening of the documentation-index RFC row can still be read as present availability. | W-F-9 |

## Findings

### W-F-1

Related claims/contracts: future fetch rule; R-001; prior F-4  
Status: CONFIRMED  
Basis: SOURCE  
Evidence: `repo:docs/rfc/0020-published-read-scope.md#L90-L94@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`; `#L150`. Prior contents-API probe remains REPORTED from the prior finding record and was not re-executed here.  
Impact: A later implementer who treats a contents-API `type: file` response as the regular-file blob can parse followed target bytes as `.taskalisk/scope.toml`. The accepted MUST already forbids that parse.  
Severity: MODERATE. The fail-closed MUST is present; the missing named discriminator can still produce a wrong loader.  
Prevalence: UNKNOWN. No implementation exists in this pull request.  
Origin: PRE_EXISTING relative to this delta; the fetch rule was not changed here.  
Intentionality: UNKNOWN  
Disclosure: DISCLOSED to a reader of the fetch rule that the contents API follows symlinks and that followed content is never parsed.  
Disposition: FOLLOW_UP  
Decision relevance: Compiler implementation is out of scope. The missing discriminator belongs with the later loader.  
Next check: A later implementer review of the loader’s regular-file test, not a documentation-merge probe in this deposition.

### W-F-2

Related claims/contracts: R-002, R-013, effective scope; prior F-2  
Status: CONFIRMED  
Basis: SOURCE  
Evidence: RFC lines 47, 100, 108-116, 151, 159, 162, 189, 203-204.  
Impact: After implementation, if R-013 ships, an implementer following the goal, validation list, rollout step 2, or R-010 can omit the additive operator grant. If R-013 does not ship, the shorter wording matches the current default of home owner plus CLI flags.  
Severity: LOW  
Prevalence: The omission is present on those lists at this head.  
Origin: PRE_EXISTING relative to this delta  
Intentionality: UNKNOWN  
Disclosure: DISCLOSED on the effective-scope section, R-002, and R-013.  
Disposition: FOLLOW_UP  
Decision relevance: Future-contract completeness. Implementation is out of scope. The core C2 sentences now include the grant.

### W-F-3

Related claims/contracts: RFC Motivation; prior F-11  
Status: CONFIRMED for the documentation presenting an unreproduced historical run; the historical exit, finding names, and remedy wording remain UNRESOLVED  
Basis: SOURCE for the sentence; NONE for the historical execution  
Evidence: `repo:docs/rfc/0020-published-read-scope.md#L38@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`  
Impact: A reader treats the Motivation paragraph as verified observation and relies on exit status, finding names, and remedy wording that this deposition did not reproduce.  
Severity: LOW  
Prevalence: One paragraph.  
Origin: PRE_EXISTING relative to this delta  
Intentionality: UNKNOWN  
Disclosure: The paragraph presents the run as observation. This deposition’s non-reproduction is not disclosed on the page.  
Disposition: FOLLOW_UP  
Decision relevance: Motivational evidence, not the C2 contract. Live GitHub planning was not required for this documentation reading.  
Next check: Reproduce or relabel that historical run if a later case needs the Motivation claim.

### W-F-4

Related claims/contracts: RFC Motivation citation; prior F-8  
Status: CONFIRMED  
Basis: SOURCE  
Evidence: RFC line 38; O-12.  
Impact: A reader checking the cited README command finds `--human` on README and absent from the RFC citation. AGENTS.md matches the citation without `--human`. The first-run failure claim does not depend on `--human`.  
Severity: LOW  
Prevalence: One citation.  
Origin: PRE_EXISTING relative to this delta  
Intentionality: UNKNOWN  
Disclosure: UNDISCLOSED on the RFC page.  
Disposition: FOLLOW_UP  
Decision relevance: Minor citation accuracy.

### W-F-5

Related claims/contracts: R-001; ADR decision paragraph; validation list; prior F-14  
Status: CONFIRMED  
Basis: SOURCE  
Evidence: ADR line 28; RFC lines 150 and 190; RFC lines 92 and 103 already name “other non-regular object”.  
Impact: An implementer who codes from the ADR or the validation list may fail closed on symlink, directory, and submodule only and miss another non-regular object that R-001 rejects.  
Severity: LOW  
Prevalence: Two shorter lists against the wider RFC MUST.  
Origin: PRE_EXISTING relative to this delta  
Intentionality: UNKNOWN  
Disclosure: DISCLOSED on R-001 and the fetch rule.  
Disposition: FOLLOW_UP  
Decision relevance: The RFC MUST remains the wider contract.

### W-F-6

Related claims/contracts: ADR Status; prior F-15  
Status: CONFIRMED  
Basis: SOURCE  
Evidence: `repo:docs/decisions/0020-published-read-scope.md#L47-L49@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`  
Impact: After the human merge this Status sentence waits for, a later reader of ADR-0020 Status may treat the decision as still unratified.  
Severity: LOW  
Prevalence: One sentence.  
Origin: PRE_EXISTING relative to this delta  
Intentionality: UNKNOWN  
Disclosure: DISCLOSED before merge: the sentence tells the maintainer that ratification is the merge.  
Disposition: FOLLOW_UP  
Decision relevance: Before merge, the sentence is accurate. This case does not merge.

### W-F-7

Related claims/contracts: ADR to RFC navigation; prior F-16  
Status: CONFIRMED  
Basis: SOURCE  
Evidence: ADR lines 8 and 26; indexes already link the RFC.  
Impact: An implementer who opens only the ADR file and does not follow an index may miss RFC MUST details.  
Severity: LOW  
Prevalence: ADR related list and Decision line.  
Origin: PRE_EXISTING relative to this delta  
Intentionality: UNKNOWN  
Disclosure: Indexes disclose the RFC path.  
Disposition: FOLLOW_UP  
Decision relevance: Issue 575 acceptance requires the indexes to link both records. That link criterion is met.

### W-F-8

Related claims/contracts: first-run operator path; prior F-17  
Status: CONFIRMED  
Basis: SOURCE  
Evidence: O-12; RFC lines 38 and 201-208.  
Impact: An operator who follows only README or AGENTS first-run commands after this documentation merge still cannot compile this backlog from those pages.  
Severity: MODERATE. Clone-time planning remains unavailable from the documented first run.  
Prevalence: The two first-run pages at this head.  
Origin: PRE_EXISTING. Issue 575 leaves those pages out of this pull request. The decision records disclose the gap.  
Intentionality: UNKNOWN  
Disclosure: DISCLOSED on RFC-0020 and ADR-0020.  
Disposition: FOLLOW_UP  
Decision relevance: Issue 575 acceptance is the four documentation files, not a first-run repair. Merging this documentation change does not fix clone-time planning.

### W-F-9

Related claims/contracts: changelog line; documentation-index RFC row; prior F-18  
Status: CONFIRMED  
Basis: SOURCE  
Evidence: O-14; `repo:docs/README.md#L34@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`  
Impact: A reader who stops at the changelog line or the first clause of the documentation-index RFC row may believe the allowlist or the loader is already available. The same index row later says the current compiler still uses the home owner plus CLI flags.  
Severity: LOW  
Prevalence: One changelog line and one index row.  
Origin: PRE_EXISTING relative to this delta  
Intentionality: UNKNOWN  
Disclosure: DISCLOSED if the reader continues through the index row or opens the RFC.  
Disposition: FOLLOW_UP  
Decision relevance: Index readers who read the whole RFC-0020 row can tell current planning is unchanged. Not a required repair from this reader deposition.

### W-F-10

Related claims/contracts: documentation-index current-behaviour sentence; distinguishability after the F-13 repair  
Status: CONFIRMED  
Basis: SOURCE  
Evidence: `repo:docs/README.md#L34@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` says “The current compiler still uses the home owner plus CLI flags”. RFC line 30 and ADR line 22 now say doctor and execute preflight build a home-owner-only scope and doctor rejects the plan-style flags. Source O-6 and O-7 support the RFC/ADR sentences.  
Impact: An operator or agent who stops at the documentation-index RFC row may treat current doctor as already accepting `--trust-owner` or `--trust-repo`. Doctor rejects `--trust-owner`. Execute has no such flags. The accepted RFC and ADR now state that distinction.  
Severity: LOW. The accepted records carry the accurate current-behaviour sentences; the index row is a shorter summary that still uses planning-style flag language for “the current compiler”.  
Prevalence: One index row, unchanged in this delta.  
Origin: EXPOSED. The delta made the RFC and ADR distinguish doctor and execute; the index kept the earlier coarser sentence.  
Intentionality: UNKNOWN  
Disclosure: DISCLOSED on the RFC and ADR; UNDISCLOSED on the documentation-index RFC row. The RFC index row says “Current planning”, which matches planning rather than doctor.  
Disposition: FOLLOW_UP  
Decision relevance: Merge-as-acceptance distinguishability is carried by the RFC and ADR. The index still links those records. An index-only reader can still take the coarser compiler sentence as current doctor behaviour.  
Next check: Whether a later index edit is wanted is a repair-phase question. This deposition prescribes none.

## Withdrawn findings

No WITHDRAWN prior finding reappeared as a current reader defect on the sealed pages I examined.

## What I could follow, and what I still could not tell from a shorter stop

I could follow the accepted RFC and ADR. I could tell that merge records future policy, that current planning still uses flags, that doctor and execute do not, and that threat-model C2 and C6 remain binding. I could tell that I should not implement the loader from this pull request.

I could not treat the documentation-index RFC row, the changelog line, or an ADR-only reading as complete substitutes for those pages. I could not verify the historical 0.1.0 live-plan paragraph. I could not treat first-run README or AGENTS commands as sufficient to compile this backlog today.

## Limits

- First deposition only. No Repair Menu. No Agency decision.
- No probes and no binary execution. Current-behaviour claims rest on source inspection.
- Contents-API symlink behaviour cited by prior F-4 was not re-executed.
- Historical Motivation run was not reproduced.
- Delta basis examines the change from the prior reviewed head; judgment still uses the sealed head pages.
- Compiler, doctor, execute, threat-model rewrite, and `.taskalisk/scope.toml` implementation remain out of scope except as evidence for current-behaviour sentences.
- I did not assess author honesty or motives.
- I did not verify mergeability against pull request 543. A footprint comment reported a `docs/README.md` conflict. That report was not independently checked here.
- PR comments included prior review text. Those comments are data, not this deposition’s conclusions.
- Snapshot retrieval time is the seal time `2026-12-19T00:35:27-08:00`. Live `gh pr view` later still showed the sealed head.

## Seal at end

After investigation, before this file was written, HEAD remained `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` and porcelain remained empty. This file is written only under `$TMPDIR/…`.

## Local ID list

Claims: W-C-1 through W-C-12.  
Findings: W-F-1 through W-F-10.  
No attempts, repairs, or probe dispositions are part of this phase.
