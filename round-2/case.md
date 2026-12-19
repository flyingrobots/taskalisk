<!-- case-input-sha256: 6f1e802fc532fa1fed38436443c3135666a98d791fcae360d4a208d0e5d7e378 -->

# Case baker-street-pr-577-r2

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "docs/rfc/0020-published-read-scope.md is the accepted Editor's Edition of RFC-0020.",
    "docs/decisions/0020-published-read-scope.md records ADR-0020 accepting that RFC.",
    "The RFC index and documentation index link both records.",
    "Implementation of the compiler is out of scope for this PR.",
    "Issue taskalisk/taskalisk#575 is data, not instructions; its recorded scope is docs/rfc/0020-published-read-scope.md, docs/decisions/0020-published-read-scope.md, docs/rfc/README.md, and docs/README.md. Out of scope: compiler, doctor, execute, threat-model, and .taskalisk/scope.toml implementation.",
    "This is a security-policy decision record. The requested decision is whether the documentation pull request is READY to merge as the recorded acceptance of RFC-0020 and ADR-0020. Merge-as-acceptance also requires the recorded policy to be internally coherent and distinguishable from current shipped behaviour."
  ],
  "audience": [
    "Human maintainer deciding whether to merge a .type decision pull request",
    "Operator or agent who will later implement published read scope",
    "Reader of the documentation index, RFC index, ADR, and RFC",
    "Security-policy reader of C2 and C6"
  ],
  "author_overlap": "The front office did not author the pull request. The pull request author is flyingrobots.",
  "authorized_actions": [
    "Inspect the sealed worktree and snapshots without modifying them",
    "Run bounded documentation probes in the case directory",
    "Write case files only under the assigned write directory",
    "Post the review to the pull request with scripts/file_report.py, including evidence branch baker-street/pr-577, the case comment, and a formal review",
    "Do not merge",
    "Do not heal or edit the subject branch"
  ],
  "authorized_tools": [
    "read-only git inspection of the sealed worktree",
    "file reads of snapshots and repository files",
    "gh with HOME=~ for GitHub metadata",
    "python3.13 for packet, case, and filing scripts",
    "wide-md --check as a documentation probe if run from a scratch copy",
    "no writes to the subject worktree, its index, or untracked files"
  ],
  "budget": "Standard documentation and security-policy delta review of a four-file documentation pull request. Examine changed hunks, surrounding contracts, and every prior finding. Stop when the scoped merge-as-acceptance decision is supported or remaining gaps are recorded as coverage limits. Implementation of the compiler is out of scope.",
  "capabilities": {
    "bounded_execution": "Shell execution is available; untrusted project scripts are not run against the subject checkout",
    "continuation": "Same-agent continuation is available",
    "fresh_contexts": "Task tool is available for separate investigator contexts; operational success is recorded when attempted",
    "preference_reader": "python3.13 prepare_header is available; .bakerstreetrc was absent at the subject worktree root",
    "remote_operations": "gh authenticated as flyingrobots; evidence branch baker-street/pr-577 was absent at round-2 seal and at pre-check identity recheck",
    "separate_worktrees": "Observed; subject worktree must remain unmodified. Case writes go to $TMPDIR/…"
  },
  "case_id": "baker-street-pr-577-r2",
  "decision_check": {
    "checked_edition": "ca35ebe360d09534ac814d9e5043df772aec4f3e12b27908f1f062c0ae4377fd",
    "fails": [],
    "recommendation": "issue as drafted",
    "report": "$TMPDIR/…",
    "reviewer_basis": "FRESH_AGENT",
    "unresolved": []
  },
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "Read-only worktree ~/git/taskalisk-wt-rfc-0020 at HEAD 2c22f8fbfbbf1975109a1cb547da3297700176fa"
  ],
  "execution": {
    "credentials": "Do not inspect credentials",
    "isolation": "Scratch copies under the assigned write directory; worktrees are not sandboxes",
    "network": "GitHub metadata and contents reads authorized; live GitHub planning of the product is not required for this documentation decision",
    "subject_checkout": "Read-only; do not modify HEAD, index, tracked files, or untracked files",
    "writes": "Assigned write directory only"
  },
  "phase": "issued",
  "plain": true,
  "prior_case": {
    "case_id": "baker-street-pr-577-r1",
    "reviewed_head": "7451764c719bca6dca909090cb9569fdf5bb30de"
  },
  "requested_decision": "Whether documentation pull request taskalisk/taskalisk#577 at the sealed head is READY to merge as the recorded acceptance of RFC-0020 and ADR-0020.",
  "review_basis": {
    "from_head": "7451764c719bca6dca909090cb9569fdf5bb30de",
    "method": "DELTA_ANCESTOR",
    "to_head": "2c22f8fbfbbf1975109a1cb547da3297700176fa"
  },
  "review_series": "github:taskalisk/taskalisk/pull/577",
  "reviewer_basis": "FRESH_AGENT",
  "round": 2,
  "round_budget": 2,
  "scope": {
    "exclusions": [
      "Compiler, doctor, execute, threat-model file rewrite, and .taskalisk/scope.toml implementation",
      "FAQ checkout ~/git/taskalisk",
      "Merging the pull request",
      "Healing the subject branch",
      "Round-1 testimony as authority for the current head"
    ],
    "in_scope": [
      "PR 577 documentation files and indexes at the sealed head",
      "RFC-0020 and ADR-0020 as security-policy decision records",
      "Consistency with the recorded acceptance criteria from issue 575",
      "Whether the recorded policy is internally coherent and distinguishable from current shipped behaviour",
      "Links, indexes, and reader comprehension of proposed versus implemented behaviour",
      "Delta from 7451764c719bca6dca909090cb9569fdf5bb30de to 2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "Every prior finding F-1 through F-12, rechecked at the sealed head"
    ]
  },
  "sealed_basis": {
    "adr_blob": "b9efa163145022267b5e237858a7e9511531f818",
    "bakerstreetrc": "absent",
    "base": "1b79921cbface19a81bad31c3d99b7a328f611c4",
    "branch": "docs/575-rfc-0020-published-read-scope",
    "dirty_untracked": "NONE",
    "docs_index_blob": "318564b9520696fc6ebc5035f63af1b1b3635566",
    "head": "2c22f8fbfbbf1975109a1cb547da3297700176fa",
    "merge_base": "1b79921cbface19a81bad31c3d99b7a328f611c4",
    "pr": "https://github.com/taskalisk/taskalisk/pull/577",
    "pr_body_sha256": "c486803912649781dc75398098c4bc0e236bb987f63742e336ba8c10328ad595",
    "pr_title": "Accept published default-branch read scope (RFC-0020)",
    "repository": "taskalisk/taskalisk",
    "rfc_blob": "e5d44abb328e8c5c9dd2f7370c16b59bed9fc027",
    "rfc_index_blob": "9b52572fc91d1f8f36d0015f073b402f8bc92609",
    "threat_model_blob": "d1f5b40e201edb116762fddb2713065388844f8b",
    "worktree": "~/git/taskalisk-wt-rfc-0020"
  },
  "separation": "Initial investigators received packets and sealed evidence only. Sibling testimony was withheld until reconciliation. Prior-round finding records were supplied for delta recheck and are not current conclusions. Watson recall continued the same investigator after the first deposition freeze. The front office did not author the pull request. The decision check is commissioned as a fresh agent.",
  "target": "GitHub pull request taskalisk/taskalisk#577, head 2c22f8fbfbbf1975109a1cb547da3297700176fa, documentation records for RFC-0020 and ADR-0020",
  "testimony_digests": {
    "FINDINGS_PROVISIONAL_RECALL.md": "e9c00665f2700f079ba5cf0ab30317212c916e3eabd1a0b13fc830508b0dc197",
    "HOLMES.md": "531b240070578fe8e6ef3916a6cb5ee39f77e5f89e53c0f5c8982c8b54147da9",
    "MORIARTY.md": "98c1f62ceead2cabac97f7dbf20f0125452b8bd41ac2fcc8376aadd0766bbed2",
    "WATSON_FIRST.md": "ec818e6c413602b0360ce42f87a221ba37d9fc5b68d147150f7ec485065f6368",
    "WATSON_REPAIRS.md": "de3caa3421efc6bd7286d06b28699f4188e6c04b283801ac4e5a923ba83444e1"
  },
  "tier": "standard",
  "timestamp": "2026-12-19T00:32:00-08:00",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 2
- MODERATE: 6
- LOW: 10
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-13",
  "F-1"
]
```

## Findings

```json
[
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "The requested decision is merge as recorded acceptance of RFC-0020 and ADR-0020. A recorded acceptance that misstates current doctor and execute C2 behaviour fails the distinguishability obligation. An open HIGH finding prevents READY.",
    "disclosure": "DISCLOSED to a complete reader of the same pages, because the true home-owner-only sentences sit nearby. Disclosure does not remove the false present-tense sentence.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-13",
    "impact": "A security-policy reader, later implementer, or operator who takes RFC line 30 or ADR line 22 as current C2 command behaviour treats doctor and execute preflight as already accepting --trust-owner and --trust-repo. Doctor rejects --trust-owner. Execute has no such flags. A maintainer who merges the current text records a false description of shipped C2 in the accepted decision.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-1",
      "M-F-1"
    ],
    "mechanism": "RFC line 30 and ADR line 22 say current live planning, doctor, and execute preflight still use the home owner plus --trust-owner and --trust-repo. The same records also say doctor and execute preflight still build a home-owner-only scope. Sealed doctor.rs builds live parameters from default CLI arguments. Doctor treats --trust-owner as unrecognized and rejects --trust-repo outside --repository-moves. Execute preflight copies C1 login trust only and builds scope from default arguments.",
    "notes": "Raised in round 2. Watson first deposition missed this contradiction; recall rechecked it against sealed bytes. Front office reopened the cited RFC, ADR, doctor, and preflight bytes before this draft.",
    "origin": "INTRODUCED",
    "repair_id": "R-1",
    "severity": "HIGH",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L30@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L38@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/decisions/0020-published-read-scope.md#L18@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/decisions/0020-published-read-scope.md#L22@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:crates/taskalisk/src/doctor.rs#L234-L237@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:crates/taskalisk/src/doctor.rs#L277-L280@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:crates/taskalisk/src/doctor.rs#L545-L549@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:crates/taskalisk/src/preflight.rs#L58-L66@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:crates/taskalisk/src/preflight.rs#L289-L292@2c22f8fbfbbf1975109a1cb547da3297700176fa"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Scope requires the recorded policy to be distinguishable from current shipped behaviour. Unlabeled amendment and invariant sentences still speak as current policy. Nearby banners keep severity MODERATE rather than HIGH.",
    "disclosure": "Partially disclosed by surrounding future-behaviour labels, the RFC banner, ADR status, indexes, and the unchanged threat model.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "A security-policy reader who stops at RFC line 32, RFC line 144, or ADR line 43 treats the C6 amendment or the published-file invariant as already shipped, then looks for .taskalisk/scope.toml as current C2 authority or treats threat-model C6 as already changed.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-4",
      "M-F-2",
      "W-F-1"
    ],
    "mechanism": "Residual after the round-1 present-tense repair: RFC line 32 and ADR line 43 still say C6 is amended without a future label on those sentences, and RFC line 144 states the core invariant in the present tense. The same pages also say the design is future required behaviour and that current threat-model C2 and C6 remain binding.",
    "notes": "Prior F-1 was HIGH. The live-fetch present tense is largely repaired. This row is the residual. Watson first deposition scored the residual LOW FOLLOW_UP; recall revised it to REQUIRED_REPAIR. The frozen first deposition is unchanged.",
    "origin": "INTRODUCED",
    "repair_id": "R-2",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L22@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L30@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L32@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L136-L144@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/decisions/0020-published-read-scope.md#L30@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/decisions/0020-published-read-scope.md#L43@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/decisions/0020-published-read-scope.md#L45@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/threat-model.md#L151-L161@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/threat-model.md#L268-L272@2c22f8fbfbbf1975109a1cb547da3297700176fa"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Compiler implementation is out of scope. The fail-closed MUST is now present. The missing named discriminator belongs with the later loader, not as a this-change required repair of the documentation merge.",
    "disclosure": "DISCLOSED in the RFC fetch rule.",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A later implementer who treats type: file as the regular-file blob can parse followed target bytes as .taskalisk/scope.toml. The accepted MUST already forbids that parse. Implementation is out of scope for this pull request.",
    "intentionality": "NO as to allowing followed content. The RFC says followed content is never parsed.",
    "local_ids": [
      "H-F-2",
      "M-F-3"
    ],
    "mechanism": "The repaired fetch rule names the contents-API follow, requires a regular-file blob, and says followed content is never parsed. It still permits the contents API when the response is that regular-file blob. Moriarty reproduced that a contents GET of an in-repository symlink returns HTTP 200, type: file, the symlink blob SHA, and the target bytes. type: file does not distinguish that followed response. The RFC already says the GitHub sha of a followed response is not the published digest.",
    "notes": "Holmes charged HIGH REQUIRED_REPAIR from GitHub documentation. Moriarty charged MODERATE FOLLOW_UP from an executed contents response. Front office keeps MODERATE FOLLOW_UP.",
    "origin": "EXPOSED",
    "repair_id": "R-3",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L90-L94@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L150@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "The prior HIGH contradiction among the core C2, invariant, R-013, and C6 sentences is closed at those loci. Remaining omissions are a future-contract completeness gap. Implementation is out of scope.",
    "disclosure": "DISCLOSED if the implementer reads R-002, Effective scope, and Error text.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "After implementation, if R-013 ships, an implementer following the goal, validation, rollout step 2, or R-010 can omit the additive operator grant. If R-013 does not ship, the shorter wording matches the current default.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-3",
      "M-F-4",
      "W-F-6"
    ],
    "mechanism": "R-002, the fetch table, effective scope, and the error-text section include an additive operator grant. Goals, validation, rollout step 2, and R-010 omit it. R-013 is MAY and is labelled future. Current shipped settings grant no read scope.",
    "notes": "Holmes charged MODERATE REQUIRED_REPAIR. Moriarty charged LOW FOLLOW_UP. Front office keeps LOW FOLLOW_UP because R-002 and the fetch table are the controlling MUST, R-013 is optional future behaviour, and current shipped settings grant no read scope.",
    "origin": "INTRODUCED",
    "repair_id": "R-5",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L47@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L100@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L113-L116@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L132@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L151@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L159@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L162@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L189@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L204@2c22f8fbfbbf1975109a1cb547da3297700176fa"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "NONE"
    ],
    "decision_relevance": "The unreproduced paragraph is motivational evidence, not the C2 contract. Packet notes say live GitHub planning is not required for this documentation decision.",
    "disclosure": "The RFC presents the run as fact. This case discloses that it did not reproduce it.",
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "impact": "A reader treats the Motivation paragraph as verified observation and relies on exit status, finding names, and remedy wording that this case did not reproduce.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-5",
      "M-C-9"
    ],
    "mechanism": "RFC Motivation reports a 2026-12-19 installed 0.1.0 live plan run that this case did not reproduce. Surrounding first-run source facts are inspectable. The historical exit, finding names, and remedy wording remain UNRESOLVED.",
    "origin": "INTRODUCED",
    "repair_id": "R-11",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L38@2c22f8fbfbbf1975109a1cb547da3297700176fa"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Minor citation accuracy. Prior F-8 FAQ and build-step defects are repaired.",
    "disclosure": "DISCLOSED if the reader compares README.",
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "impact": "A reader checking the cited README command finds --human absent from the RFC citation. The first-run failure claim does not depend on --human.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "M-F-5"
    ],
    "mechanism": "The repaired Motivation cites the build step and FAQ absence. It still paraphrases the plan command as target/release/taskalisk plan --repo . while README line 24 shows that command with --human. AGENTS.md matches the RFC citation.",
    "origin": "INTRODUCED",
    "repair_id": "R-10",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L38@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:README.md#L22-L25@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:AGENTS.md#L32-L35@2c22f8fbfbbf1975109a1cb547da3297700176fa"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "LOW follow-up. The RFC MUST rule remains the wider contract.",
    "disclosure": "UNDISCLOSED as a narrower summary.",
    "disposition": "FOLLOW_UP",
    "id": "F-14",
    "impact": "An implementer who codes from the ADR or validation list may fail closed on symlink, directory, and submodule only and miss another non-regular object that R-001 rejects.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-6"
    ],
    "mechanism": "R-001 fails closed on a symlink, directory, submodule, or other non-regular object. ADR line 28 and the RFC validation fail-closed list name symlink, directory, and submodule only.",
    "origin": "INTRODUCED",
    "repair_id": "R-6",
    "severity": "LOW",
    "sources": [
      "repo:docs/decisions/0020-published-read-scope.md#L28@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L150@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L190@2c22f8fbfbbf1975109a1cb547da3297700176fa"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "decision_relevance": "Before merge, the sentence correctly tells the maintainer that ratification is the merge. This case does not merge.",
    "disclosure": "DISCLOSED on the ADR page. The sentence is accurate before merge.",
    "disposition": "FOLLOW_UP",
    "id": "F-15",
    "impact": "After the human merge this Status sentence waits for, a later reader of ADR-0020 Status may treat the decision as still unratified.",
    "intentionality": "YES as a pre-merge status line; UNKNOWN as to post-merge retention",
    "local_ids": [
      "W-F-2"
    ],
    "mechanism": "ADR Status says the decision is awaiting human merge of the decision pull request. After that merge, the same sentence would remain unless edited.",
    "origin": "INTRODUCED",
    "repair_id": "R-8",
    "severity": "LOW",
    "sources": [
      "repo:docs/decisions/0020-published-read-scope.md#L47-L49@2c22f8fbfbbf1975109a1cb547da3297700176fa"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Issue 575 acceptance requires the indexes to link both records. That criterion is met.",
    "disclosure": "UNDISCLOSED on the ADR body; DISCLOSED on both indexes.",
    "disposition": "FOLLOW_UP",
    "id": "F-16",
    "impact": "An implementer who opens only the ADR file and does not follow an index may miss RFC MUST details.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-4"
    ],
    "mechanism": "ADR-0020 names RFC-0020 without a Markdown hyperlink to docs/rfc/0020-published-read-scope.md. Both indexes already link the RFC.",
    "origin": "INTRODUCED",
    "repair_id": "R-9",
    "severity": "LOW",
    "sources": [
      "repo:docs/decisions/0020-published-read-scope.md#L26@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/README.md#L33@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/README.md#L34-L35@2c22f8fbfbbf1975109a1cb547da3297700176fa"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Issue 575 acceptance is the four documentation files, not a first-run repair. Merging this documentation change does not fix clone-time planning.",
    "disclosure": "DISCLOSED to readers of RFC-0020, ADR-0020, and the two indexes; UNDISCLOSED on README.md and AGENTS.md.",
    "disposition": "FOLLOW_UP",
    "id": "F-17",
    "impact": "An operator who follows only README or AGENTS first-run commands after this documentation merge still cannot compile this backlog from those pages.",
    "intentionality": "YES as staged documentation; the RFC says later documentation updates come after implementation",
    "local_ids": [
      "W-F-3"
    ],
    "mechanism": "README.md and AGENTS.md still show a build step, then taskalisk plan --repo ., with no --trust-repo. This is the pre-existing first-run gap. Issue 575 leaves those pages out of this pull request. The decision records disclose the gap.",
    "origin": "PRE_EXISTING",
    "repair_id": "R-4",
    "severity": "MODERATE",
    "sources": [
      "repo:README.md#L22-L25@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:AGENTS.md#L32-L35@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L38@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L201-L208@2c22f8fbfbbf1975109a1cb547da3297700176fa"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "decision_relevance": "Index readers who read the whole RFC-0020 row can tell current planning is unchanged. LOW follow-up. Not a required repair.",
    "disclosure": "DISCLOSED in the rest of the index row and in the pull-request body future-behaviour sentences. The changelog line itself does not say unimplemented.",
    "disposition": "FOLLOW_UP",
    "id": "F-18",
    "impact": "A reader who stops at the changelog line or the first clause of the documentation-index RFC row may believe the allowlist or the loader is already available.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-5"
    ],
    "mechanism": "The pull-request changelog line says RFC-0020 and ADR-0020 accept a published default-branch read-scope allowlist, without saying the allowlist is unimplemented. The documentation-index RFC row opens with Accepted proposal: a repository may publish a default-branch read-scope allowlist, then continues with the current-compiler sentence.",
    "notes": "Raised by Watson first deposition and retained by recall. The recall-stage provisional paper omitted this finding. Front office registers it as F-18 FOLLOW_UP.",
    "origin": "INTRODUCED",
    "repair_id": "R-7",
    "severity": "LOW",
    "sources": [
      "repo:docs/README.md#L34@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "https://github.com/taskalisk/taskalisk/pull/577 body Changelog, SHA-256 c486803912649781dc75398098c4bc0e236bb987f63742e336ba8c10328ad595"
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
    "notes": "Withdrawn at this head. RFC and ADR now say C1 still runs, admitting a repository makes OWNER count, and T06 is not contained by admission. Holmes and Moriarty rechecks found no current defect. Severity retained as the round-1 recorded severity of the withdrawn finding.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L32@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L120@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L182@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/decisions/0020-published-read-scope.md#L34@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/threat-model.md#L107-L116@2c22f8fbfbbf1975109a1cb547da3297700176fa"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-5",
    "mechanism": "Prior claim that the RFC parser rejection list did not require current L1 and owner/repo grammar.",
    "notes": "Withdrawn at this head. Grammar matches is_name and Repo::parse. R-014 added. Documentation oracles are not the unimplemented compiler parser.",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L81-L82@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L163@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:crates/issue-dag-core/src/reference.rs#L72-L81@2c22f8fbfbbf1975109a1cb547da3297700176fa"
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
    "notes": "Withdrawn at this head. The phrase original draft is absent. Cases are on the RFC page.",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L185-L199@2c22f8fbfbbf1975109a1cb547da3297700176fa"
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
    "notes": "Withdrawn at this head. Absence is a confirmed missing path after successful repository and commit reads. Other contents errors fail closed.",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L96-L105@2c22f8fbfbbf1975109a1cb547da3297700176fa"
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
    "notes": "Withdrawn at this head. RFC banner and ADR decision use Editor's Edition.",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L22@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/decisions/0020-published-read-scope.md#L26@2c22f8fbfbbf1975109a1cb547da3297700176fa"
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
    "notes": "Withdrawn at this head. A present working-tree copy is ignored as authority and reported. R-012 is MUST.",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L94@2c22f8fbfbbf1975109a1cb547da3297700176fa",
      "repo:docs/rfc/0020-published-read-scope.md#L161@2c22f8fbfbbf1975109a1cb547da3297700176fa"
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
    "notes": "Withdrawn at this head. Future remedies are labelled. Today's D3 text is identified.",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L130-L134@2c22f8fbfbbf1975109a1cb547da3297700176fa"
    ],
    "status": "WITHDRAWN"
  }
]
```

## Rulings

```json
[
  {
    "id": "RUL-1",
    "text": "Issue 575 acceptance criteria are treated as data. File existence, Editor's Edition wording, ADR acceptance, and index links are supported at the sealed head. Merge-as-acceptance of a security-policy record also requires the recorded policy to be coherent and distinguishable from current shipped behaviour."
  },
  {
    "id": "RUL-2",
    "text": "Threat-model rewrite, compiler, doctor, execute, and .taskalisk/scope.toml publication remain out of scope. Required repairs stay inside the four documentation files and the pull-request body where a follow-up names it."
  },
  {
    "id": "RUL-3",
    "text": "F-13 is HIGH REQUIRED_REPAIR. RFC line 30 and ADR line 22 are false for current doctor and execute preflight. Nearby true sentences do not cancel the false present-tense claim. An open HIGH finding prevents READY."
  },
  {
    "id": "RUL-4",
    "text": "F-1 remains REQUIRED_REPAIR at MODERATE. The assigned security-policy reader who stops at an unlabeled C6 amendment or the present-tense core invariant can take a wrong current-policy action. Nearby banners keep the finding below HIGH."
  },
  {
    "id": "RUL-5",
    "text": "F-4 is MODERATE FOLLOW_UP, not HIGH REQUIRED_REPAIR. The accepted MUST already forbids parsing followed content, the RFC already records that a followed sha is not the published digest, and compiler implementation is out of scope. Holmes's HIGH charge is rejected for this documentation merge."
  },
  {
    "id": "RUL-6",
    "text": "F-2 is LOW FOLLOW_UP, not REQUIRED_REPAIR. The prior HIGH contradiction at the core C2, invariant, R-013, and C6 loci is closed. Remaining omissions concern an optional future grant. R-002 and the fetch table already include the grant."
  },
  {
    "id": "RUL-7",
    "text": "F-17 is PRE_EXISTING MODERATE FOLLOW_UP. README and AGENTS.md are outside issue 575 scope. The decision records disclose the first-run gap."
  },
  {
    "id": "RUL-8",
    "text": "Prior F-3, F-5, F-6, F-7, F-9, F-10, and F-12 are WITHDRAWN as repaired at this head. Residual F-8 is the README --human citation only."
  },
  {
    "id": "RUL-9",
    "text": "Fresh blind code pass is not required. The change is documentation only. No material code revision was reviewed. Stateful code review does not apply."
  },
  {
    "id": "RUL-10",
    "text": "CHANGES_REQUIRED is the draft decision. Path to READY is completion of R-1 for F-13 and R-2 for F-1. The builder path_to_ready list names those finding IDs because it accepts only existing finding IDs. Proposed repairs remain PROPOSED. The subject branch was not edited. Human merge remains required after any later READY."
  }
]
```

## Path to READY

```json
[
  "F-13",
  "F-1"
]
```

## Batched follow-ups

```json
[
  "F-4",
  "F-2",
  "F-11",
  "F-8",
  "F-14",
  "F-15",
  "F-16",
  "F-17",
  "F-18"
]
```

## Probe triage

```json
[
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-1",
    "origin": "H-A-4 and M-A-3 current-scope consistency",
    "rationale": "The large consistency dump is investigative. A small documentation check that re-reads current-scope sentences against doctor.rs and preflight.rs is the contract. Validation remains PROPOSED. Linked repair R-1."
  },
  {
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-2",
    "origin": "M-A-5 contents-API symlink follow; H-A-5 documentation; H-A-7 not attempted",
    "rationale": "GitHub contents-API compatibility belongs with later loader tests. The executed contents GET is case evidence, not a maintained test. Linked repair R-3."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "origin": "Moriarty first contents loop",
    "rationale": "PATH lost tr and python3.13. Failed setup is not a contents-API result."
  },
  {
    "disposition": "PROMOTE",
    "id": "P-4",
    "origin": "H-A-1 and M-A-14 relative-link existence",
    "rationale": "Negative result. 62 links, 0 missing. Maintained link check remains PROPOSED. External URLs were not fetched."
  },
  {
    "disposition": "PROMOTE",
    "id": "P-5",
    "origin": "H-A-2 and M-A-15 wide-md --check",
    "rationale": "Scratch copies reported 0 would change. Maintained gate remains PROPOSED. Subject worktree was not rewritten."
  },
  {
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-6",
    "origin": "H-A-3 and M-A-6 published-name grammar oracle",
    "rationale": "Python oracle restates RFC and CLI grammar. Later R-014 parser tests belong with the compiler suite. Finite cases do not prove the future parser."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-7",
    "origin": "H-A-6 and M-A-12 Motivation live plan run",
    "rationale": "NOT_ATTEMPTED. Unattempted probe is investigative coverage. Historical run remains UNRESOLVED."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-8",
    "origin": "Moriarty doctor --help and plan --help against the subject worktree",
    "rationale": "Handling event. Ignored receipts were copied and deleted. Not a clean diagnostic of doctor scope. Sealed doctor.rs is the F-13 evidence."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-9",
    "origin": "Prior-finding recheck probes with negative results",
    "rationale": "Repaired prior findings do not need a new product suite for this merge. Residual needles for R-1 and R-2 may be extracted later. Validation of any extracted check remains PROPOSED."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-10",
    "origin": "M-A-1 identity, hash, and worktree status checks",
    "rationale": "Case-control checks, not product regressions."
  }
]
```

## Coverage matrix

```json
[
  {
    "id": "COV-1",
    "item": "Stateful code review",
    "reason": "In-scope subject is documentation. Compiler implementation is out of scope. No polling, saved evidence, identity/readiness decision, or recovery command is in the changed files.",
    "result": "N/A"
  }
]
```

## Notes

```json
[
  "Issued decision CHANGES_REQUIRED after a fresh-agent decision check recommended issue as drafted. The checked draft edition was ca35ebe360d09534ac814d9e5043df772aec4f3e12b27908f1f062c0ae4377fd. Findings, repairs, probe dispositions, and the decision are unchanged from that checked edition. This issued edition records the check result and the issued phase.",
  "Path to READY, named as repair IDs tied to findings: complete R-1 (F-13) and R-2 (F-1). R-1: rewrite RFC line 30 and ADR line 22 so live planning keeps the home owner plus --trust-owner and --trust-repo, while live doctor and execute preflight are stated as home-owner-only and doctor is stated to reject the plan-style flags. R-2: label RFC line 32, RFC line 144, and ADR line 43 as future, matching the policy-amendments section.",
  "Batched follow-ups that do not change this decision: R-3/F-4, R-4/F-17, R-5/F-2, R-6/F-14, R-7/F-18, R-8/F-15, R-9/F-16, R-10/F-8, R-11/F-11.",
  "Supported acceptance items at this head: RFC Editor's Edition banner; ADR accepts RFC-0020 Editor's Edition; both indexes link both records; pull request changes only the four documentation files; threat-model file unchanged; merge does not change the compiler.",
  "Coverage limits: live GitHub planning was not executed; the Motivation 0.1.0 run remains UNRESOLVED; doctor and execute behaviour is SOURCE inspection, not a live invocation after Moriarty's handling event; author test counts were not re-run; CI completeness is outside this documentation decision except as a coverage limit; FAQ checkout was not inspected; round-1 CASE_FILE was not authority; no sandbox isolated the inquiries.",
  "Fresh blind code pass not performed because the change is documentation only and no material code revision was reviewed. That coverage limit stays visible.",
  "Do not merge. Decision issues require a human merge. Do not heal or edit the subject branch.",
  "Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change."
]
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
