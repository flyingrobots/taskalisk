# Current findings

Head examined: `2c22f8fbfbbf1975109a1cb547da3297700176fa`.
Decision: CHANGES_REQUIRED.
Review basis: DELTA_ANCESTOR from `7451764c719bca6dca909090cb9569fdf5bb30de`.
Round: 2 of `github:taskalisk/taskalisk/pull/577`.

The four documentation files record RFC-0020 as the accepted Editor's Edition, ADR-0020 accepts that RFC, and both indexes link both records. The pull request changes only those four files. Merging would not change the compiler or the threat-model file. The recorded acceptance is not READY, because two findings still make current shipped behaviour indistinguishable from the accepted text.

Path to READY: complete R-1 for F-13, then R-2 for F-1. Proposed repairs remain unapplied. This case does not edit the subject branch and does not merge.

## Required repairs

**F-13. HIGH. CONFIRMED. REQUIRED_REPAIR. Repair R-1.**
RFC line 30 and ADR line 22 say that until implementation, live planning, doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`. RFC line 38 and ADR line 18 say doctor and execute preflight still build a home-owner-only scope. Sealed `doctor.rs` builds live parameters from default CLI arguments. Doctor treats `--trust-owner` as unrecognized and rejects `--trust-repo` outside `--repository-moves`. Execute preflight copies C1 login trust only and builds scope from default arguments. A security-policy reader, later implementer, or operator who takes the false sentence as current C2 command behaviour takes a wrong action. A maintainer who merges the current text records a false description of shipped C2. An open HIGH finding prevents READY.

R-1: rewrite RFC line 30 and ADR line 22 so live planning keeps the home owner plus the two flags, while live doctor and execute preflight are stated as home-owner-only and doctor is stated to reject the plan-style flags. Leave RFC line 38 and ADR line 18 as the matching true statements.

**F-1. MODERATE. CONFIRMED. REQUIRED_REPAIR. Repair R-2.**
The round-2 delta labelled the accepted design as future required behaviour and said threat-model C2 and C6 remain binding. RFC line 32 and ADR line 43 still say "C6 is amended" without a future label on those sentences. RFC line 144 states the core invariant in the present tense. A security-policy reader who stops at those sentences can treat the C6 amendment or the invariant as already shipped. Nearby banners restore the distinction for a full-page reader. The assigned scope still requires the recorded policy to be distinguishable from shipped behaviour.

R-2: label RFC line 32, RFC line 144, and ADR line 43 as future, matching the policy-amendments section. Current threat-model C2 and C6 text stay unchanged.

## Batched follow-ups

These findings do not by themselves decide READY. Open HIGH F-13 still does.

**F-4. MODERATE. FOLLOW_UP. Repair R-3.** The fetch rule names the contents-API symlink follow, requires a regular-file blob, and says followed content is never parsed. Moriarty reproduced that a contents GET of `skills/taskalisk/references/threat-model.md` returns HTTP 200, `type: file`, the symlink blob SHA, and the target bytes. `type: file` does not distinguish that followed response. The accepted MUST already forbids parsing followed content. The later loader owns the named discriminator. Holmes charged this HIGH REQUIRED_REPAIR. This case keeps MODERATE FOLLOW_UP because implementation is out of scope.

**F-17. MODERATE. FOLLOW_UP. Repair R-4.** README.md and AGENTS.md still omit the trust flags on the first-run command. This gap is pre-existing. Issue 575 leaves those pages out of this pull request. The decision records disclose the gap.

**F-2. LOW. FOLLOW_UP. Repair R-5.** Goals, validation, rollout step 2, and R-010 omit the additive operator grant that R-002 and the fetch table include. R-013 is optional future behaviour. Current shipped settings grant no read scope.

**F-14. LOW. FOLLOW_UP. Repair R-6.** ADR line 28 and the RFC validation fail-closed list omit "other non-regular object", which R-001 requires.

**F-18. LOW. FOLLOW_UP. Repair R-7.** The pull-request changelog line accepts a published allowlist without saying it is unimplemented. The documentation-index RFC row opens with "a repository may publish" and then states the current-compiler rule.

**F-15. LOW. FOLLOW_UP. Repair R-8.** ADR Status correctly says the decision awaits human merge. After that merge, the same sentence would be stale unless edited.

**F-16. LOW. FOLLOW_UP. Repair R-9.** ADR-0020 names RFC-0020 without a Markdown hyperlink. Both indexes already link the RFC.

**F-8. LOW. FOLLOW_UP. Repair R-10.** Motivation cites the README plan command without `--human`.

**F-11. LOW. FOLLOW_UP. Repair R-11.** Motivation reports a 2026-12-19 installed 0.1.0 live plan run that this case did not reproduce.

## Withdrawn at this head

F-3, F-5, F-6, F-7, F-9, F-10, and F-12 are withdrawn as repaired. OWNER-after-admission and T06 are now stated. Grammar matches L1. The original-draft citation is gone. Confirmed missing path is distinguished from other contents errors. The RFC banner uses Editor's Edition. Working-tree ignore is one MUST report. Error text labels future remedies and current D3 text.

## Checks

- Decision check: FRESH_AGENT. Recommendation: issue as drafted. FAILS: none.
- Fresh blind code pass: not performed. The change is documentation only.
- Stateful code review: not applicable.
- Live GitHub planning: not executed. The Motivation run remains unreproduced.
- Doctor and execute: SOURCE inspection of sealed parse and parameter construction.
- Contents-API symlink follow: executed by Moriarty at the sealed head.
- `wide-md --check` on scratch copies: 0 would change.
- Relative links in the four files: 62 checked, 0 missing.
- Author test counts and CI completeness: not re-run; coverage limit for this documentation decision.
- Subject branch: not edited. Merge: not performed.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
