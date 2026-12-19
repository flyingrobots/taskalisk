<!-- case-input-sha256: 05ab6260e6d234f7c68e22d7315699de87616d69095bb555b56002b6071b3b66 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-13",
    "local_ids": [
      "H-C-12",
      "W-C-4",
      "M-A-2"
    ],
    "mechanism": "Prior claim that RFC line 30 and ADR line 22 said current live planning, doctor, and execute preflight still used the home owner plus --trust-owner and --trust-repo, while sealed doctor and execute preflight built a home-owner-only scope.",
    "notes": "Withdrawn at this head. Claimed repair R-1 holds: live planning keeps the two flags; live doctor and execute preflight are stated as home-owner-only. Residual unqualified rejection wording is F-20, not a reopening of this HIGH mechanism. Severity retained as the round-2 recorded severity.",
    "severity": "HIGH",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L30@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/decisions/0020-published-read-scope.md#L22@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:crates/taskalisk/src/doctor.rs#L545-L549@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:crates/taskalisk/src/preflight.rs#L289-L292@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-1",
    "local_ids": [
      "H-C-13",
      "W-C-6",
      "M-A-3"
    ],
    "mechanism": "Prior residual present-tense C6 amendment and core-invariant sentences without a future label.",
    "notes": "Withdrawn at this head. Claimed repair R-2 holds. The named loci now carry After implementation and/or (future). Severity retained as the round-2 recorded severity.",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L32@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L144@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/decisions/0020-published-read-scope.md#L30@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/decisions/0020-published-read-scope.md#L43@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Compiler implementation is out of scope. The fail-closed MUST is present. The missing named discriminator belongs with the later loader.",
    "disclosure": "DISCLOSED in the RFC fetch rule.",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A later implementer who treats type: file as the regular-file blob can parse followed target bytes as .taskalisk/scope.toml. The accepted MUST already forbids that parse. Implementation is out of scope.",
    "intentionality": "NO as to allowing followed content. The RFC says followed content is never parsed.",
    "local_ids": [
      "H-F-2",
      "W-F-1",
      "M-F-2"
    ],
    "mechanism": "The fetch rule names the contents-API follow, requires a regular-file blob, and says followed content is never parsed. It still permits the contents API when the response is that regular-file blob. A contents GET of an in-repository symlink can return type: file, the symlink blob SHA, and the target bytes. type: file does not distinguish that followed response.",
    "notes": "Holmes independently re-executed the contents GET at this head. Moriarty used the prior reported observation. Front office keeps MODERATE FOLLOW_UP.",
    "origin": "PRE_EXISTING",
    "repair_id": "R-3",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L90-L94@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L150@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Future-contract completeness. R-002 and the fetch table already include the grant. Implementation is out of scope.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "After implementation, if R-013 ships, an implementer following the shorter sentences can omit the additive operator grant.",
    "local_ids": [
      "H-F-3",
      "W-F-2",
      "M-F-3"
    ],
    "mechanism": "R-002, the fetch table, effective scope, and the error-text section include an additive operator grant. Goals, validation, rollout step 2, and R-010 omit it. R-013 is MAY and is labelled future. Current shipped settings grant no read scope.",
    "origin": "PRE_EXISTING",
    "repair_id": "R-5",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L47@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L100@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L113-L116@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L151@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L159@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L189@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L204@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "NONE"
    ],
    "decision_relevance": "The unreproduced paragraph is motivational evidence, not the C2 contract. Live GitHub planning is not required for this documentation decision.",
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "impact": "A reader treats the Motivation paragraph as verified observation and relies on exit status, finding names, and remedy wording that this case did not reproduce.",
    "local_ids": [
      "H-F-4",
      "W-F-3",
      "M-F-10"
    ],
    "mechanism": "RFC Motivation reports a 2026-12-19 installed 0.1.0 live plan run that this case did not reproduce. Surrounding first-run source facts are inspectable. The historical exit, finding names, and remedy wording remain UNRESOLVED.",
    "origin": "PRE_EXISTING",
    "repair_id": "R-11",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L38@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Minor citation accuracy.",
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "impact": "A reader checking the cited README command finds --human absent from the RFC citation.",
    "local_ids": [
      "H-F-5",
      "W-F-4",
      "M-F-9"
    ],
    "mechanism": "Motivation paraphrases the plan command as target/release/taskalisk plan --repo . while README line 24 shows that command with --human. AGENTS.md matches the RFC citation.",
    "origin": "PRE_EXISTING",
    "repair_id": "R-10",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L38@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:README.md#L22-L25@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:AGENTS.md#L32-L35@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "LOW follow-up. The RFC MUST remains the wider contract.",
    "disposition": "FOLLOW_UP",
    "id": "F-14",
    "impact": "An implementer who codes from the ADR or validation list may miss another non-regular object that R-001 rejects.",
    "local_ids": [
      "H-F-6",
      "W-F-5",
      "M-F-4"
    ],
    "mechanism": "R-001 fails closed on a symlink, directory, submodule, or other non-regular object. ADR line 28 and the RFC validation fail-closed list name symlink, directory, and submodule only.",
    "origin": "PRE_EXISTING",
    "repair_id": "R-6",
    "severity": "LOW",
    "sources": [
      "repo:docs/decisions/0020-published-read-scope.md#L28@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L150@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L190@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "decision_relevance": "Before merge, the sentence correctly tells the maintainer that ratification is the merge. This case does not merge.",
    "disposition": "FOLLOW_UP",
    "id": "F-15",
    "impact": "After the human merge this Status sentence waits for, a later reader of ADR-0020 Status may treat the decision as still unratified.",
    "local_ids": [
      "H-F-7",
      "W-F-6",
      "M-F-7"
    ],
    "mechanism": "ADR Status says the decision is awaiting human merge of the decision pull request. After that merge, the same sentence would remain unless edited.",
    "origin": "INTRODUCED",
    "repair_id": "R-8",
    "severity": "LOW",
    "sources": [
      "repo:docs/decisions/0020-published-read-scope.md#L47-L49@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Issue 575 acceptance requires the indexes to link both records. That criterion is met.",
    "disposition": "FOLLOW_UP",
    "id": "F-16",
    "impact": "An implementer who opens only the ADR file and does not follow an index may miss RFC MUST details.",
    "local_ids": [
      "H-F-8",
      "W-F-7",
      "M-F-8"
    ],
    "mechanism": "ADR-0020 names RFC-0020 without a Markdown hyperlink to docs/rfc/0020-published-read-scope.md. Both indexes already link the RFC.",
    "origin": "INTRODUCED",
    "repair_id": "R-9",
    "severity": "LOW",
    "sources": [
      "repo:docs/decisions/0020-published-read-scope.md#L26@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/README.md#L33@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/README.md#L34-L35@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Issue 575 acceptance is the four documentation files, not a first-run repair. Merging this documentation change does not fix clone-time planning.",
    "disposition": "FOLLOW_UP",
    "id": "F-17",
    "impact": "An operator who follows only README or AGENTS first-run commands after this documentation merge still cannot compile this backlog from those pages.",
    "local_ids": [
      "H-F-9",
      "W-F-8",
      "M-F-5"
    ],
    "mechanism": "README.md and AGENTS.md still show a build step, then taskalisk plan --repo ., with no --trust-repo. This is the pre-existing first-run gap. Issue 575 leaves those pages out of this pull request. The decision records disclose the gap.",
    "origin": "PRE_EXISTING",
    "repair_id": "R-4",
    "severity": "MODERATE",
    "sources": [
      "repo:README.md#L22-L25@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:AGENTS.md#L32-L35@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L38@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "LOW follow-up. The same index row then states the current-compiler sentence. F-19 records the separate doctor and execute inaccuracy in that compiler sentence.",
    "disposition": "FOLLOW_UP",
    "id": "F-18",
    "impact": "A reader who stops at the changelog line or the first clause of the documentation-index RFC row may believe the allowlist or the loader is already available.",
    "local_ids": [
      "H-F-10",
      "W-F-9",
      "M-F-6"
    ],
    "mechanism": "The pull-request changelog line says RFC-0020 and ADR-0020 accept a published default-branch read-scope allowlist, without saying the allowlist is unimplemented. The documentation-index RFC row opens with Accepted proposal: a repository may publish a default-branch read-scope allowlist.",
    "origin": "PRE_EXISTING",
    "repair_id": "R-7",
    "severity": "LOW",
    "sources": [
      "repo:docs/README.md#L34@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "https://github.com/taskalisk/taskalisk/pull/577 body Changelog, SHA-256 9bdfab4d2b9e9c3e5ec5f2bef6d18b19ca5016d465e98e81c76f15df32f34fc9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Merge-as-acceptance distinguishability is carried by the accepted RFC and ADR. The index still links those records. This bounded index inaccuracy does not restore F-13.",
    "disclosure": "DISCLOSED on the RFC and ADR; UNDISCLOSED in the documentation-index RFC row.",
    "disposition": "FOLLOW_UP",
    "id": "F-19",
    "impact": "An operator or agent who stops at the documentation-index RFC row may treat current doctor or execute as already accepting --trust-owner or --trust-repo. A reader who opens the accepted RFC or ADR can recover the true split.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-10",
      "M-F-1"
    ],
    "mechanism": "docs/README.md line 34 says the current compiler still uses the home owner plus CLI flags. Sealed doctor and execute preflight build a home-owner-only scope. Doctor rejects --trust-owner. Execute has no such flags. RFC line 30 and ADR line 22 now state that split. The RFC index and the documentation-index ADR row speak of current planning, which matches plan.",
    "notes": "Raised in round 3 after the RFC and ADR were repaired. Holmes did not raise a separate finding. Front office keeps LOW FOLLOW_UP.",
    "origin": "EXPOSED",
    "repair_id": "R-12",
    "severity": "LOW",
    "sources": [
      "repo:docs/README.md#L34@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/README.md#L35@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/README.md#L33@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L30@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:crates/taskalisk/src/doctor.rs#L545-L549@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:crates/taskalisk/src/preflight.rs#L289-L292@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "The prior HIGH F-13 mechanism is repaired. This residual is an over-broad argument-admission sentence, not a false claim that doctor already honours plan C2 flags.",
    "disclosure": "DISCLOSED to readers of the RFC and ADR. The repository-moves exception is not named there.",
    "disposition": "FOLLOW_UP",
    "id": "F-20",
    "impact": "An operator who reads the unqualified rejection sentence may believe doctor never accepts --trust-repo. The neighbouring home-owner-only sentence still states the live C2 fact.",
    "intentionality": "YES as claimed R-1 wording",
    "local_ids": [
      "H-F-1"
    ],
    "mechanism": "RFC line 30, ADR line 22, and RFC line 38 say doctor rejects the plan-style flags. Ordinary live doctor does reject --trust-owner, and rejects --trust-repo without --repository-moves. Doctor accepts --trust-repo with --repository-moves for identity comparison, not for live C2 widening. Live doctor still builds a home-owner-only scope.",
    "notes": "Holmes charged LOW FOLLOW_UP. Watson and Moriarty treated repository-moves as a separate diagnostic covered by plan-style wording. Front office keeps CONFIRMED LOW FOLLOW_UP because the sentence is broader than ordinary-doctor rejection, while C2 distinguishability holds.",
    "origin": "INTRODUCED",
    "repair_id": "R-13",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L30@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/rfc/0020-published-read-scope.md#L38@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/decisions/0020-published-read-scope.md#L22@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:crates/taskalisk/src/doctor.rs#L203-L206@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:crates/taskalisk/src/doctor.rs#L277-L280@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "Prior claim that publishing never trusts authors and that C1 contains a malicious list, while current C1 trusts OWNER inside an admitted repository.",
    "notes": "Remains withdrawn. Round-3 inquiries found the repaired C1 sentences still present.",
    "severity": "HIGH",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L32@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9",
      "repo:docs/decisions/0020-published-read-scope.md#L34@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-5",
    "mechanism": "Prior claim that the RFC parser rejection list did not require current L1 and owner/repo grammar.",
    "notes": "Remains withdrawn.",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L81-L82@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-6",
    "mechanism": "Prior claim that validation cited an original draft absent from the sealed tree.",
    "notes": "Remains withdrawn.",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L185-L199@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-7",
    "mechanism": "Prior claim that the goal said unreadable fails closed while the fetch table treated HTTP 404 as absence.",
    "notes": "Remains withdrawn.",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L96-L105@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-9",
    "mechanism": "Prior claim that the RFC file did not use the words Editor's Edition.",
    "notes": "Remains withdrawn.",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L22@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-10",
    "mechanism": "Prior claim that the working-tree notice was stated three ways.",
    "notes": "Remains withdrawn.",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L94@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-12",
    "mechanism": "Prior claim that RFC error text described future published-file remedies without an implementation-status label.",
    "notes": "Remains withdrawn.",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L130-L134@1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
    ],
    "status": "WITHDRAWN"
  }
]
```
