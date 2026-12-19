# Provisional findings

Case: baker-street-pr-577-r2
Sealed head: 2c22f8fbfbbf1975109a1cb547da3297700176fa
Prior head: 7451764c719bca6dca909090cb9569fdf5bb30de
This paper is provisional adjudication for Watson recall. It is not the Agency decision.
Front office reopened the cited RFC, ADR, doctor, and preflight bytes before writing these rows.

## Mapping

| Global | Local |
| --- | --- |
| F-13 | H-F-1, M-F-1 |
| F-1 | H-F-4, M-F-2, W-F-1 |
| F-4 | H-F-2, M-F-3 |
| F-2 | H-F-3, M-F-4, W-F-6 |
| F-11 | H-F-5, M-C-9 |
| F-8 | M-F-5 |
| F-14 | H-F-6 |
| F-15 | W-F-2 |
| F-16 | W-F-4 |
| F-17 | W-F-3 |
| F-3, F-5, F-6, F-7, F-9, F-10, F-12 | repaired at this head; WITHDRAWN |

## F-13 Current doctor and execute scope is stated two incompatible ways

Status: CONFIRMED
Severity: HIGH
Disposition: REQUIRED_REPAIR
Basis: SOURCE
Sources: RFC line 30; RFC line 38; ADR line 18; ADR line 22; doctor.rs diagnose_live; preflight.rs parameters.

RFC line 30 and ADR line 22 say that until implementation, live planning, doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`. The same records also say doctor and execute still build a home-owner-only scope. Sealed `doctor.rs` builds live parameters from default CLI arguments. Doctor treats `--trust-owner` as unrecognized and rejects `--trust-repo` outside `--repository-moves`. Execute preflight copies C1 login trust only and builds scope from default arguments. A security-policy reader or later implementer who takes the false present-tense sentence as current C2 command behaviour takes a wrong action. Open HIGH findings prevent READY.

## F-1 Residual present-tense C6 amendment and core invariant

Status: CONFIRMED
Severity: MODERATE
Disposition: REQUIRED_REPAIR
Basis: SOURCE
Sources: RFC lines 22, 30, 32, 138, 144; ADR lines 30, 43, 45.

The delta labelled the accepted design as future required behaviour and said threat-model C2 and C6 remain binding. RFC line 32 and ADR line 43 still say "C6 is amended" without a future label. The core invariant is written as current fact. A security-policy reader who stops at those sentences can treat the C6 amendment or the invariant as already shipped. Nearby banners restore the distinction for a full-page reader. The assigned scope still requires the recorded policy to be distinguishable from shipped behaviour.

Prior F-1 live-fetch present tense is largely repaired. This row is the residual.

## F-4 Contents-API permission still lacks a discriminator the response exposes

Status: CONFIRMED
Severity: MODERATE
Disposition: FOLLOW_UP
Basis: SOURCE, EXECUTED
Sources: RFC lines 90-94; R-001; Moriarty contents probe of `skills/taskalisk/references/threat-model.md`.

The repaired fetch rule names the follow hazard, requires a regular-file blob, and says followed content is never parsed. Moriarty reproduced that GitHub contents GET of an in-repository symlink returns HTTP 200, `type: file`, the symlink blob SHA, and the target bytes. The contents-API permission still says the API may be used when the response is a regular-file blob. `type: file` does not distinguish that followed response. R-001 already requires fail-closed handling of a symlink. Implementation is out of scope. The residual discriminator belongs with the later loader, unless a later round treats the remaining sentence as a required design repair.

Holmes charged this HIGH REQUIRED_REPAIR from GitHub documentation. Moriarty charged MODERATE FOLLOW_UP from an executed contents response. Front office keeps MODERATE FOLLOW_UP for this documentation merge because the accepted MUST rule already forbids parsing a symlink, and compiler implementation is out of scope.

## F-2 Missing-file and R-010 sentences omit the optional operator grant

Status: CONFIRMED
Severity: LOW
Disposition: FOLLOW_UP
Basis: SOURCE
Sources: RFC goals line 47; R-002; R-010; R-013; validation line 189; rollout step 2.

R-002, the fetch table, effective scope, and the error-text section include an additive operator grant. Goals, validation, rollout step 2, and R-010 omit it. R-013 is MAY and is labelled future. Current shipped settings grant no read scope. An implementer can read R-002 and R-013 as controlling. The omissions are a future-contract completeness gap, not a current shipped-policy contradiction.

## F-11 Historical 2026-12-19 installed-binary run is unreproduced

Status: CONFIRMED as an evidence gap
Severity: LOW
Disposition: FOLLOW_UP
Basis: NONE for the run
Sources: RFC line 38.

The Motivation paragraph now cites a 2026-12-19 run. This case did not reproduce it.

## F-8 Motivation omits README `--human`

Status: CONFIRMED
Severity: LOW
Disposition: FOLLOW_UP
Basis: SOURCE
Sources: RFC line 38; README.md lines 22-25; AGENTS.md lines 32-35.

The repaired Motivation cites the build step and FAQ absence. It still paraphrases the plan command without README's `--human`.

## F-14 ADR and validation fail-closed lists omit other non-regular objects

Status: CONFIRMED
Severity: LOW
Disposition: FOLLOW_UP
Basis: SOURCE
Sources: ADR line 28; RFC validation list; R-001.

R-001 fails closed on other non-regular objects. The ADR and validation summaries name symlink, directory, and submodule only.

## F-15 ADR Status will be stale after human merge

Status: CONFIRMED
Severity: LOW
Disposition: FOLLOW_UP
Basis: SOURCE, INFERENCE
Sources: ADR lines 47-49.

The Status sentence correctly says the decision awaits human merge. After that merge, the same sentence would remain unless edited.

## F-16 ADR body does not hyperlink RFC-0020

Status: CONFIRMED
Severity: LOW
Disposition: FOLLOW_UP
Basis: SOURCE
Sources: ADR-0020 full page; both indexes.

Both indexes link the RFC. The ADR body names RFC-0020 without a Markdown hyperlink.

## F-17 First-run README and AGENTS pages still omit the trust flags

Status: CONFIRMED
Severity: MODERATE
Disposition: FOLLOW_UP
Basis: SOURCE
Sources: README.md; AGENTS.md; RFC Motivation and rollout.

This is the pre-existing first-run gap. Issue 575 leaves README and AGENTS.md out of this pull request. The decision records disclose the gap.

## Withdrawn at this head

| ID | Reason |
| --- | --- |
| F-3 | RFC and ADR now state OWNER-after-admission and T06. |
| F-5 | RFC grammar now matches L1 and `owner/repo`. |
| F-6 | Original-draft citation is gone; cases are on the RFC page. |
| F-7 | Confirmed missing path is distinguished from other contents errors. |
| F-9 | RFC banner uses Editor's Edition. |
| F-10 | Working-tree ignore is one MUST report. |
| F-12 | Error text now labels future remedies and current D3 text. |

## Path toward READY

Required repairs: F-13, F-1.
Follow-ups: F-4, F-2, F-11, F-8, F-14, F-15, F-16, F-17.

Open HIGH F-13 prevents READY.
