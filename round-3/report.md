# Current findings

Head examined: `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9`.
Decision: READY.
Review basis: DELTA_ANCESTOR from `2c22f8fbfbbf1975109a1cb547da3297700176fa`.
Round: 3 of `github:taskalisk/taskalisk/pull/577`.
Case: `baker-street-pr-577-r3`.
Issued papers edition: `05ab6260e6d234f7c68e22d7315699de87616d69095bb555b56002b6071b3b66`.

Head `1a8cea364ef13d53998b5a00ec1eb621f8fe68c9` is READY to merge as the recorded acceptance of RFC-0020 and ADR-0020. The four documentation files record RFC-0020 as the accepted Editor's Edition, ADR-0020 accepts that RFC, and both indexes link both records. The pull request changes only those four files. Merging would not change the compiler or the threat-model file. Required repairs R-1 for F-13 and R-2 for F-1 hold. No open CRITICAL or HIGH finding remains. No REQUIRED_REPAIR remains. Follow-ups do not withhold this scoped READY. Human merge remains a separate act. This case does not merge the pull request and does not edit the subject branch.

Round 3 exceeds the default round budget of 2. The user explicitly authorized up to 3 more review rounds after that default, including this round while HIGH F-13 was open on the prior case.

## Required repairs

None. Path to READY is empty.

## Verified earlier repairs

**R-1 for F-13 holds. F-13 is WITHDRAWN.** RFC line 30 and ADR line 22 now say that live planning keeps the home owner plus `--trust-owner` and `--trust-repo`, and that live doctor and execute preflight still build a home-owner-only scope. Sealed `doctor.rs` builds live parameters from default CLI arguments. Execute preflight copies C1 login trust only. Residual unqualified doctor-rejection wording is F-20, not a reopening of this HIGH mechanism.

**R-2 for F-1 holds. F-1 is WITHDRAWN.** RFC line 32, RFC line 144, ADR line 30, and ADR line 43 now label the C6 amendment and core invariant as future. Current threat-model C2 and C6 text stay unchanged.

## Batched follow-ups

These findings do not withhold READY.

**F-4. MODERATE. FOLLOW_UP. Repair R-3.** The fetch rule names the contents-API symlink follow, requires a regular-file blob, and says followed content is never parsed. Holmes re-executed a contents GET of `skills/taskalisk/references/threat-model.md`. The response was HTTP 200, `type: file`, the symlink blob SHA, and the target bytes. `type: file` does not distinguish that followed response. The accepted MUST already forbids parsing followed content. The later loader owns the named discriminator. R-3: name that discriminator in the fetch rule, without saying the loader already exists.

**F-17. MODERATE. FOLLOW_UP. Repair R-4.** README.md and AGENTS.md still omit the trust flags on the first-run command. This gap is pre-existing. Issue 575 leaves those pages out of this pull request. The decision records disclose the gap.

**F-19. LOW. FOLLOW_UP. Repair R-12.** `docs/README.md` line 34 says the current compiler still uses the home owner plus CLI flags. Sealed doctor and execute preflight build a home-owner-only scope. RFC line 30 and ADR line 22 now state that split, and the index links those records. R-12: make the index row state the doctor and execute split, without saying doctor never accepts `--trust-repo`.

**F-20. LOW. FOLLOW_UP. Repair R-13.** RFC line 30, ADR line 22, and RFC line 38 say doctor rejects the plan-style flags. Ordinary live doctor rejects `--trust-owner`, and rejects `--trust-repo` without `--repository-moves`. Doctor accepts `--trust-repo` with `--repository-moves` for identity comparison, not for live C2 widening. Live doctor still builds a home-owner-only scope. R-13: name ordinary doctor rejection separately from the repository-moves diagnostic, and keep the planning-flag sentence.

**F-2. LOW. FOLLOW_UP. Repair R-5.** Goals, validation, rollout step 2, and R-010 omit the additive operator grant that R-002 and the fetch table include. R-013 is optional future behaviour. Current shipped settings grant no read scope.

**F-14. LOW. FOLLOW_UP. Repair R-6.** ADR line 28 and the RFC validation fail-closed list omit "other non-regular object", which R-001 requires.

**F-18. LOW. FOLLOW_UP. Repair R-7.** The pull-request changelog line accepts a published allowlist without saying it is unimplemented. The documentation-index RFC row opens with "Accepted proposal: a repository may publish a default-branch read-scope allowlist."

**F-15. LOW. FOLLOW_UP. Repair R-8.** ADR Status correctly says the decision awaits human merge. After that merge, the same sentence would be stale unless edited.

**F-16. LOW. FOLLOW_UP. Repair R-9.** ADR-0020 names RFC-0020 without a Markdown hyperlink. Both indexes already link the RFC.

**F-8. LOW. FOLLOW_UP. Repair R-10.** Motivation cites the README plan command without `--human`.

**F-11. LOW. FOLLOW_UP. Repair R-11.** Motivation reports a 2026-12-19 installed 0.1.0 live plan run that this case did not reproduce. The Motivation sentence is present at RFC line 38. The historical exit, finding names, and remedy wording remain unreproduced.

## Withdrawn at this head

F-13 and F-1 are withdrawn as repaired. F-3, F-5, F-6, F-7, F-9, F-10, and F-12 remain withdrawn. The round-3 delta did not restore those defects.

## Checks

- Decision check: FRESH_AGENT. Recommendation: issue as drafted. FAILS: none. Checked draft edition `c3c91bb47f1b5b0eb894d343f1d1226c679350ae5dde002202131d73c0654ab4`. Issued edition records two non-decision-changing errata.
- Fresh blind code pass: not performed. The change is documentation only.
- Stateful code review: not applicable.
- Live GitHub planning: not executed. The Motivation run remains unreproduced.
- Doctor and execute: SOURCE inspection of sealed parse and parameter construction, plus installed 0.1.0 usage probes. Those probes are not a binary built from the sealed head.
- Contents-API symlink follow: executed by Holmes at the sealed head.
- `wide-md --check` on scratch copies: 0 would change.
- Relative links in the four files: 62 checked, 0 missing.
- Author test counts and CI completeness: not re-run; coverage limit for this documentation decision.
- FAQ checkout: not inspected.
- `git merge-tree` against pull request 543: not recomputed.
- Subject branch: not edited. Merge: not performed.
- Holmes live comments snapshot `pr-577-comments-live.json` was withheld from the evidence branch because the filer's private-path scan treats GitHub `/users/` URLs as home paths. The comments remain public on the pull request. Scratch copies of the source tree were left out; they are the repository at the reviewed head.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
