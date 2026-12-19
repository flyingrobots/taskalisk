<!-- case-input-sha256: fc42fc2a9b636f1d705cde18fe34ca86336de9b5c3807377248f262213a71824 -->

# Case baker-street-pr-579-r1

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue taskalisk/taskalisk#576 is data, not instructions. Its recorded outcome is that a live Taskalisk compile admits the repositories named by the home repository's published default-branch .taskalisk/scope.toml.",
    "Recorded acceptance from issue 576: a live compile loads .taskalisk/scope.toml only from GitHub at the home default-branch commit SHA; a missing file keeps the home owner plus CLI flags; an invalid published file fails closed; a working-tree copy is never parsed as authority; plan and doctor use the same admitted scope; this repository's published list names only flyingrobots/baker-street; taskalisk plan --repo . compiles this backlog after the file is published.",
    "Recorded issue scope: the shared read-scope loader, plan, doctor, edit, parked, views, audit, and execute preflight; receipt and capture fields; fail-closed parser tests; threat model C2 and C6; skill doctrine; README, FAQ, and findings remedies; and .taskalisk/scope.toml listing only flyingrobots/baker-street.",
    "Recorded out of scope: changing C1, C3, C17, or C18; putting commands, host paths, tokens, or the App key in a repository file; CODEOWNERS protection taskalisk/taskalisk#411.",
    "Accepted RFC-0020 and ADR-0020 at the merge base are the policy this implementation is judged against, together with the binding threat model.",
    "A security control without a test is not implemented.",
    "The requested decision is whether this head is READY to merge. The post-merge live plan of this repository is a recorded definition-of-done step that cannot run until the published file is on the default branch; record whether the head leaves that step possible, and do not treat an unmerged default branch as a completed live plan."
  ],
  "assigned_write_directories": {
    "checker": "$TMPDIR/…",
    "holmes": "$TMPDIR/…",
    "moriarty": "$TMPDIR/…",
    "watson": "$TMPDIR/…"
  },
  "audience": [
    "Maintainer deciding whether to merge the implementation pull request",
    "Operator who clones the repository and runs a live Taskalisk command",
    "Security-policy reader of threat-model C2 and C6",
    "Reader of the README, skill doctrine, RFC-0020, ADR-0020, and output documentation"
  ],
  "author_overlap": "The front office authored pull request 579. The pull request author is flyingrobots. Disclose this overlap. It does not make front-office conclusions evidence.",
  "authorized_actions": [
    "Inspect the sealed worktree and snapshots without modifying them",
    "Run bounded probes in a scratch copy under the assigned write directory",
    "Write case files only under the assigned write directory",
    "Do not post, merge, heal, or edit the subject branch"
  ],
  "authorized_tools": [
    "read-only git inspection of the sealed worktree",
    "file reads of snapshots and repository files",
    "gh with HOME=~ XDG_CONFIG_HOME=~/.config XDG_STATE_HOME=~/.local/state GH_CONFIG_DIR=~/.config/gh for GitHub metadata reads",
    "cargo and python3.13 for offline probes in a scratch copy",
    "no writes to the subject worktree, its index, or untracked files",
    "no live GitHub planning against production repositories beyond metadata reads"
  ],
  "budget": "Standard security-sensitive review of a 26-file read-scope implementation. Examine the sealed diff, surrounding contracts and callers, and bounded probes. Stop when the scoped merge decision is supported or remaining gaps are recorded as coverage limits.",
  "capabilities": {
    "bounded_execution": "Shell execution is available. Offline cargo probes may run only from a scratch copy",
    "continuation": "Same-agent continuation is available for Watson recall",
    "fresh_contexts": "Separate investigator contexts are available; operational success is recorded when attempted",
    "preference_reader": "python3.13 can run prepare_header. .bakerstreetrc was absent at the subject worktree root",
    "remote_operations": "gh is authenticated for metadata reads. Evidence-branch publication is not authorized for investigators",
    "separate_worktrees": "Subject worktree is present and must remain unmodified. Case writes go to $TMPDIR/…"
  },
  "case_id": "baker-street-pr-579-r1",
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
    "Read-only worktree ~/git/taskalisk-wt-576-published-scope at HEAD 3f120aa01839b50c6521d96328e35a1f3f8dc33e",
    "Accepted RFC-0020 and ADR-0020 and the threat model are in that worktree at the sealed head"
  ],
  "execution": {
    "credentials": "Do not inspect credentials",
    "isolation": "Copy tracked files into scratch under the assigned write directory before building or running probes. A scratch copy is not a sandbox. Do not run untrusted scripts outside that bound.",
    "network": "GitHub metadata reads authorized. Product probes use the repository fake gh and stay offline. Do not use live credentials against untrusted inputs.",
    "subject_checkout": "Read-only; do not modify HEAD, index, tracked files, or untracked files",
    "writes": "Assigned write directory only"
  },
  "phase": "revised draft for decision recheck",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Whether pull request taskalisk/taskalisk#579 at the sealed head is READY to merge as the implementation of issue taskalisk/taskalisk#576.",
  "review_basis": "FULL",
  "review_series": "github:taskalisk/taskalisk/pull/579",
  "round": 1,
  "round_budget": 2,
  "scope": {
    "exclusions": [
      "FAQ checkout ~/git/taskalisk and pull request 574",
      "Pull request 543, except as a recorded textual overlap that this review does not resolve",
      "Merging the pull request",
      "Healing or editing the subject branch during this review",
      "Changing C1, C3, C17, or C18 as product work",
      "CODEOWNERS implementation for taskalisk/taskalisk#411",
      "Front-office diagnosis, expected findings, or author rationale outside the target"
    ],
    "in_scope": [
      "The 26 changed files of pull request 579 at the sealed head, and the contracts, callers, and tests they touch",
      "Published default-branch read-scope loading, parsing, union with home owner and CLI flags, fail-closed cases, receipt and capture fields, and replay without refetch",
      "Plan, doctor, edit, parked, views, audit, and execute preflight admission of that scope",
      "C1 independence from C2 when a published repository is admitted",
      "Threat model C2 and C6, skill doctrine, README, findings remedies, RFC-0020, ADR-0020, and output documentation as updated by this head",
      "The published file .taskalisk/scope.toml on this head",
      "Issue 576 recorded scope item for FAQ remedies, assessed against the files present at this head and on main"
    ]
  },
  "sealed_basis": {
    "bakerstreetrc": "absent",
    "base": "48a191b17dee4b4fb6776e8e0ac4c11391aa8500",
    "branch": "feat/576-published-read-scope",
    "changed_file_count": 26,
    "diff_bytes": 83759,
    "diff_sha256": "dab173e971d01af472d3809140d297a19471a8fe074af0f5f0b6fb52f3f78c45",
    "dirty_untracked": "NONE",
    "head": "3f120aa01839b50c6521d96328e35a1f3f8dc33e",
    "merge_base": "48a191b17dee4b4fb6776e8e0ac4c11391aa8500",
    "origin_main_at_seal": "48a191b17dee4b4fb6776e8e0ac4c11391aa8500",
    "pr": "https://github.com/taskalisk/taskalisk/pull/579",
    "pr_body_sha256": "c1f3d5edf95f3db54109c5244f22329a9f452263442fcc6ae489d56a7fba9638",
    "pr_title": "Implement published default-branch read scope",
    "repository": "taskalisk/taskalisk",
    "runtime": "rustc 1.100.1; cargo 1.100.1; Python 3.13.15",
    "seal_identity": "$TMPDIR/…",
    "worktree": "~/git/taskalisk-wt-576-published-scope",
    "worktree_porcelain": "empty at seal and at draft"
  },
  "separation": "Initial investigators receive their packet and the sealed evidence only. Sibling testimony is withheld until reconciliation. The front office authored this pull request; investigators must not treat front-office conclusions as evidence.",
  "target": "GitHub pull request taskalisk/taskalisk#579, head 3f120aa01839b50c6521d96328e35a1f3f8dc33e, implementation of published default-branch read scope",
  "testimony_digests": {
    "HOLMES.md": "09a0aeccf37a7aec05e779fcc3e8938c4b1188e3309fe2b22e40303c9f2c1e4c",
    "MORIARTY.md": "8720a9ee2daba7215a4ba7d35abe741b46cc71c71f124e124cb826b78272f7c5",
    "WATSON_FIRST.md": "dc25802f2201fc37c12751092bb1496e3b1e1e2f027f97c897f483922314f32a",
    "WATSON_REPAIRS.md": "5a1114fb8ab1b3c78730bace2299cd357ca755d2d31f5e0b6df22ff7a9e75e22"
  },
  "tier": "standard",
  "timestamp": "2026-12-19T01:42:00-08:00",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 4
- LOW: 7
- INFORMATIONAL: 1
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-2",
  "F-3"
]
```

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Merge-base RFC-0020 R-010 is MUST: an out-of-scope finding names the reference and the published-file or CLI grant. Issue 576 lists findings remedies.",
    "disclosure": "UNDISCLOSED on the finding lines. Plan stderr discloses the grant to a reader of that error.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "An operator or agent reads the out-of-scope finding, treats it as a frontmatter defect or stops, and does not publish the repository or pass a plan flag. A doctor reader receives no stderr remedy.",
    "intentionality": "NO",
    "local_ids": [
      "H-F-1",
      "H-C-26",
      "W-R-1"
    ],
    "mechanism": "An out-of-scope plan finding names the subject and says the reference was not read, and it does not name the unread reference or the published-file or CLI grant. A missing-scope doctor profile.D3 names the unread reference in concerns and does not name a grant. Doctor stderr on that run is empty. Plan stderr frontmatter.invalid does name .taskalisk/scope.toml and the flags.",
    "notes": "Moriarty M-A-38 used plan stderr as the R-010 oracle. That oracle is weaker than the finding-line obligation. The same run's finding lines omit the grant. Plan renderer omission of concerns is PRE_EXISTING; the missed grant on this published-scope finding is INTRODUCED. A doctor finding must not tell the operator to pass a flag that live doctor rejects.",
    "origin": "INTRODUCED",
    "repair_id": "R-1",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L159@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:crates/taskalisk/src/render.rs#L1377-L1383@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Fail-closed admission held. RFC-0020 R-003 requires an invalid published file to fail the run closed. The recovery text names the wrong object. Preview is an execute read of published scope.",
    "disclosure": "UNDISCLOSED. The printed problem names the issue body and edit history.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "impact": "An operator who runs execute --preview-body while the published allowlist is invalid inspects the issue body and edit history, while the default-branch file remains the cause.",
    "intentionality": "NO",
    "local_ids": [
      "H-F-2",
      "M-F-2",
      "H-C-27",
      "W-R-2"
    ],
    "mechanism": "Execute preview maps every published_scope::load error to preflight.preview_incomplete and the problem 'could not verify the complete issue body and edit history', with no remedy. An invalid published file still exits 2 and writes no body_preview.",
    "notes": "The Moriarty preview-invalid stderr locator is corrected in sources to the saved Holmes artifact and the preview source. Moriarty marked M-F-2 FOLLOW_UP. The upgrade to REQUIRED_REPAIR holds because the printed recovery sends the operator to the wrong object.",
    "origin": "INTRODUCED",
    "repair_id": "R-2",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/taskalisk/src/preflight/preview.rs#L50@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Merge-base RFC-0020 R-012 is MUST: a run reports when a working-tree .taskalisk/scope.toml exists and was ignored. Preview is a run that reads published scope. Authority held on the exercised fixture, which limits severity and does not remove the MUST.",
    "disclosure": "UNDISCLOSED on the preview receipt.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-3",
    "impact": "An operator or later auditor of a successful preview receipt in a checkout that contains .taskalisk/scope.toml can treat the silence as proof that no checkout allowlist was present, or assume the checkout copy was consulted.",
    "intentionality": "NO",
    "local_ids": [
      "M-F-1",
      "H-F-2",
      "H-C-25",
      "W-R-3"
    ],
    "mechanism": "Execute preview loads the published scope and never reads ignored_working_tree. A successful preview receipt from a checkout that contains .taskalisk/scope.toml contains the receipt head and end only, and no ignore report. On that fixture, preview of other/lib#2 still succeeded and the checkout copy was not authority.",
    "notes": "Moriarty marked M-F-1 FOLLOW_UP. The upgrade to REQUIRED_REPAIR holds because R-012 is an accepted MUST for a run.",
    "origin": "INTRODUCED",
    "repair_id": "R-3",
    "severity": "LOW",
    "sources": [
      "repo:crates/taskalisk/src/preflight/preview.rs#L50-L56@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:docs/rfc/0020-published-read-scope.md#L161@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Whether R-012 inspects process cwd or the home checkout is unsettled by the RFC sentence alone. Authority held. This does not withhold READY.",
    "disclosure": "UNDISCLOSED for the named-repo directory.",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "An operator who runs doctor with --repo OWNER/NAME from another directory may not receive an ignore report for a copy in a different checkout. The observed run kept published authority.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-3",
      "W-R-9"
    ],
    "mechanism": "doctor --repo acme/app from another directory wrote its receipt under the process working directory and did not report a checkout copy outside that directory. Published authority held. RFC-0020 says a working-tree copy exists and names the checkout, without defining the directory for a named --repo run.",
    "origin": "INTRODUCED",
    "repair_id": "R-9",
    "severity": "LOW",
    "sources": [
      "repo:crates/taskalisk/src/doctor.rs#L550@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "The required fail-closed path held. The second error is a bounded recovery impairment and does not withhold READY.",
    "disclosure": "DISCLOSED by the first error. The second error does not name the scope failure.",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "A dry-run operator who treats the last error as the cause can miss the published-file diagnosis. The first error already names the file, and the run fails closed.",
    "intentionality": "NO",
    "local_ids": [
      "M-F-3",
      "W-R-10"
    ],
    "mechanism": "Execute dry-run with an invalid published file prints scope.published_invalid and a published-file remedy, then prints preflight.plan because live_parameters returned None and preflight returns PLAN. The run exits 2 and lists no issues.",
    "origin": "INTRODUCED",
    "repair_id": "R-10",
    "severity": "LOW",
    "sources": [
      "repo:crates/taskalisk/src/preflight.rs#L292-L293@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED",
      "REPORTED"
    ],
    "decision_relevance": "Issue 576 acceptance names plan and doctor agreement, and maintained tests cover that agreement. RFC-0020 R-006 names the other commands. The shared loader, fail-closed parser, and plan/doctor admission have maintained tests. The missing per-caller tests are a confirmed coverage gap. They do not establish a present violation of admitted scope. Preview's separate loader must gain maintained tests as part of R-2 and R-3, because those findings are confirmed preview failures.",
    "disclosure": "UNDISCLOSED in the pull request test plan, which does not name those callers.",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "A later change to one caller's scope assembly can diverge from plan without a maintained test failing. Current probes did not show wrong admission on the exercised fixtures.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-4",
      "H-C-16",
      "W-R-4"
    ],
    "mechanism": "Maintained tests in crates/taskalisk/tests/published_scope.rs exercise published-scope admission for plan and doctor. No maintained test asserts that edit, parked, views, audit, execute preview, or execute dry-run admit a repository named only by a valid published list, or that an invalid published file fails those commands closed. Source shows edit, parked, views, audit, doctor, and execute dry-run call live_parameters. Preview calls published_scope::load directly. Holmes probes recorded published-scope loads for parked, audit, views, edit, and preview. Moriarty probed dry-run.",
    "notes": "Holmes H-F-4 and Watson recall W-R-4 ask for REQUIRED_REPAIR under the rule that a security control without a test is not implemented. The front office declines that upgrade. The published-scope control has maintained tests. The adverse-consequence rule is not met for the shared live_parameters callers: the confirmed impact is a later regression risk, and the probes did not show wrong admission. Preview tests remain required through F-2 and F-3.",
    "origin": "INTRODUCED",
    "repair_id": "R-4",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/taskalisk/tests/published_scope.rs#L404-L421@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:crates/taskalisk/src/cli.rs#L1652-L1658@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:crates/taskalisk/src/preflight/preview.rs#L50@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:crates/taskalisk/src/preflight.rs#L292@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:crates/taskalisk/src/edit.rs#L204@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:crates/taskalisk/src/parked.rs#L116@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:crates/taskalisk/src/views_command.rs#L156@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:crates/taskalisk/src/audit.rs#L118@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:crates/taskalisk/src/doctor.rs#L550@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "decision_relevance": "After merge, README and the published file land together. The head contains the file, so the post-merge live plan remains possible. The pre-merge reader gap does not withhold READY.",
    "disclosure": "DISCLOSED to the maintainer by ADR-0020, RFC-0020 rollout, and the pull request test plan. UNDISCLOSED in the README sentence itself.",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "impact": "A reader who builds the pull-request head and runs a live plan before merge can expect the named published list to be in force, while a live run reads the default branch.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-1",
      "W-C-1",
      "W-R-5"
    ],
    "mechanism": "README says a live plan reads .taskalisk/scope.toml from GitHub at this repository's default-branch commit and that this repository's published list names flyingrobots/baker-street. The sealed base and origin main at seal did not contain that file. ADR-0020, RFC-0020 rollout, and the pull request test plan disclose that a live plan of this backlog waits until the file is on the default branch.",
    "notes": "Watson recall kept FOLLOW_UP. No live plan was run in this case.",
    "origin": "INTRODUCED",
    "repair_id": "R-5",
    "severity": "MODERATE",
    "sources": [
      "repo:README.md#L27-L31@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Binding C2 and C6 state the shipped rule. The leftover sentences do not withhold READY.",
    "disclosure": "DISCLOSED by nearby sentences, ADR-0020, and C6 that the operator grant is not shipped.",
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "impact": "A reader of the leftover motivation can treat the pre-loader default as current shipped behaviour, or look for a local settings grant that C6 says is not shipped.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-2",
      "W-C-9",
      "W-R-6"
    ],
    "mechanism": "RFC-0020 still says that today C2 defaults to the home owner and extends only with CLI flags, and nearby implemented present tense says live commands now share the published loader. Some current-scope rows still list an additive operator grant. ADR-0020 and threat-model C6 say operator settings do not grant read scope.",
    "origin": "INTRODUCED",
    "repair_id": "R-6",
    "severity": "LOW",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L30-L36@3f120aa01839b50c6521d96328e35a1f3f8dc33e"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "RFC-0020 R-008 requires the receipt and capture to record the fields. It does not by itself require the output README to list them. Issue 576 docs list does not name the output README.",
    "disclosure": "UNDISCLOSED on the output page for the receipt fields and the audit read.",
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "impact": "A reader of the output contract can look for published-scope facts only in source.trust, or treat audit as outside the published list.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-3",
      "W-F-4",
      "W-R-7"
    ],
    "mechanism": "The output contract names the published default-branch read for plan, doctor, preview, and dry-run, and it names scope.published_invalid and scope.published_unreadable. The audit command row does not name the published-scope read. A search of that page found no published_scope receipt or capture field documentation. Executed plan and doctor receipts carried the default-branch commit and published-scope step.",
    "origin": "INTRODUCED",
    "repair_id": "R-7",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/output/README.md#L18@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:docs/topics/output/README.md#L38@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:docs/topics/output/README.md#L744@3f120aa01839b50c6521d96328e35a1f3f8dc33e"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "The binding threat model states the rules. The doctrine summary gap does not withhold READY.",
    "disclosure": "DISCLOSED in C2 and README. UNDISCLOSED in doctrine 9.",
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "impact": "A skill reader who stops at doctrine 9 does not see working-tree non-authority or the fail-closed rule. Doctrine 9 points at the threat model, and AGENTS.md tells a repository agent to read that model first.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-5",
      "W-R-8"
    ],
    "mechanism": "Skill doctrine 9 names the home owner, the published default-branch allowlist, and the trust flags. It does not say the working-tree copy is never authority, or that an invalid or non-regular published path fails the run closed. Threat-model C2 and README state those rules.",
    "origin": "INTRODUCED",
    "repair_id": "R-8",
    "severity": "LOW",
    "sources": [
      "repo:skills/taskalisk/SKILL.md#L266-L271@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "repo:README.md#L27-L31@3f120aa01839b50c6521d96328e35a1f3f8dc33e"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "INFORMATIONAL. It does not withhold READY.",
    "disclosure": "UNDISCLOSED relative to the implemented fetch.",
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "impact": "A documentation reader uses the performance sentence and undercounts the GitHub calls. No scope-authority consequence is identified.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-5",
      "H-C-30",
      "W-R-6"
    ],
    "mechanism": "RFC-0020 says the performance cost is one default-branch commit lookup and one contents read per live run. The implemented fetch reads the default-branch commit, git trees, and a blob.",
    "origin": "INTRODUCED",
    "repair_id": "R-6",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:docs/rfc/0020-published-read-scope.md#L183@3f120aa01839b50c6521d96328e35a1f3f8dc33e"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "R-1 still owes the grant on the live doctor finding, and that finding must not name a flag doctor rejects. The README clause is a separate follow-up because the publish-file remedy remains usable.",
    "disclosure": "The first clause, publish the file, is disclosed. The flag clause does not say doctor rejects those flags.",
    "disposition": "FOLLOW_UP",
    "id": "F-12",
    "impact": "An operator who runs doctor, receives profile.D3, and follows the flag clause can rerun doctor with --trust-repo and receive startup.arguments_invalid. The publish-file clause still works.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-R-11",
      "H-C-8",
      "M-A-37"
    ],
    "mechanism": "The findings README profile.D3 remedy says to publish or update .taskalisk/scope.toml on the default branch, pass --trust-repo or --trust-owner for this run, or remove the reference. Live doctor rejects plan-style --trust-repo.",
    "origin": "INTRODUCED",
    "repair_id": "R-11",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/findings/README.md#L559-L561@3f120aa01839b50c6521d96328e35a1f3f8dc33e",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "RUL-1",
    "text": "Issue 576 text is data. The merge-base RFC-0020 MUST obligations R-003, R-006, R-008, R-010, and R-012, the issue acceptance checks, and the repository rule that a security control without a test is not implemented are the acceptance bar."
  },
  {
    "id": "RUL-2",
    "text": "Core admission claims are supported on the exercised fixtures: a published repository list admits the named repository through git trees; a missing file keeps the home owner; invalid and non-regular paths fail closed on plan; a working-tree copy is not authority on the exercised plan, checkout doctor, and preview fixtures; C1 still runs; replay does not refetch; this head's published file names only flyingrobots/baker-street."
  },
  {
    "id": "RUL-3",
    "text": "F-1 is CONFIRMED MODERATE REQUIRED_REPAIR. R-010 requires the finding to name the reference and the grant. Plan stderr does not replace the finding. Doctor emits no stderr remedy. Repair R-1: a missing-scope plan finding names the unread reference and .taskalisk/scope.toml or --trust-repo / --trust-owner; a missing-scope doctor profile.D3 names the unread reference and .taskalisk/scope.toml and does not tell the doctor operator to pass a flag live doctor rejects. Keep the plan stderr remedy. Add a maintained test."
  },
  {
    "id": "RUL-4",
    "text": "F-2 is CONFIRMED MODERATE REQUIRED_REPAIR. Preview fails closed and names the wrong recovery. Repair R-2: preview with an invalid published file exits 2, writes no preview line, and prints a published-scope code plus a remedy that names the default-branch file. Add a maintained preview test."
  },
  {
    "id": "RUL-5",
    "text": "F-3 is CONFIRMED LOW REQUIRED_REPAIR. R-012 is MUST for a run, and preview is a run that reads published scope. Repair R-3: preview from a checkout that contains .taskalisk/scope.toml reports that the working-tree copy was ignored, and still does not admit names that appear only in that copy. Add a maintained preview test."
  },
  {
    "id": "RUL-6",
    "text": "F-6 stays CONFIRMED MODERATE FOLLOW_UP. Holmes and Watson asked for REQUIRED_REPAIR. The published-scope control has maintained loader, fail-closed, and plan/doctor tests. Shared live_parameters callers were wired in source and probed without a shown wrong admission. The missing per-caller tests are a coverage follow-up. Preview maintained tests are required by R-2 and R-3, not by upgrading F-6."
  },
  {
    "id": "RUL-7",
    "text": "F-4, F-5, F-7, F-8, F-9, F-10, F-11, and F-12 are FOLLOW_UP. None is CRITICAL or HIGH. Batched follow-ups do not withhold this decision."
  },
  {
    "id": "RUL-8",
    "text": "FAQ remedies are not a defect at this head. docs/FAQ.md is absent on the sealed head and base. The pull request body discloses that wait. The excluded FAQ checkout was not examined."
  },
  {
    "id": "RUL-9",
    "text": "The post-merge live plan of this repository was not run. The head contains .taskalisk/scope.toml. That definition-of-done step remains open until the file is on the default branch."
  },
  {
    "id": "RUL-10",
    "text": "Draft decision CHANGES_REQUIRED. READY is withheld by F-1, F-2, and F-3. No CRITICAL or HIGH finding is registered. The decision is not issued until the checker returns and subject identity is rechecked."
  },
  {
    "id": "RUL-11",
    "text": "Repair R-1 for F-1. Type CODE and TEST. Audience: operator or agent who reads the out-of-scope finding. Acceptance: a missing-scope plan finding names the unread reference and .taskalisk/scope.toml or --trust-repo / --trust-owner; a missing-scope doctor profile.D3 names the unread reference and .taskalisk/scope.toml and does not tell the doctor operator to pass a flag live doctor rejects. Keep the plan stderr remedy. Validation: PROPOSED. Scope THIS_CHANGE."
  },
  {
    "id": "RUL-12",
    "text": "Repair R-2 for F-2. Type CODE and TEST. Audience: operator of execute --preview-body. Acceptance: preview with an invalid published file exits 2, writes no preview line, and prints a published-scope code plus a remedy that names the default-branch file. Validation: PROPOSED. Scope THIS_CHANGE."
  },
  {
    "id": "RUL-13",
    "text": "Repair R-3 for F-3. Type CODE and TEST. Audience: operator or later auditor of a successful preview receipt. Acceptance: preview from a checkout that contains .taskalisk/scope.toml reports that the working-tree copy was ignored, and still does not admit names that appear only in that copy. Validation: PROPOSED. Scope THIS_CHANGE. Depends on the preview loader path also used by R-2."
  },
  {
    "id": "RUL-14",
    "text": "Follow-up repairs R-4 through R-11 stay PROPOSED and FOLLOW_UP. They are not required for this head's path to READY. R-4 is maintained admission tests for the remaining R-006 callers. R-5 through R-11 match F-7, F-8 and F-11, F-9, F-10, F-4, F-5, and F-12."
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-2",
  "F-3"
]
```

## Batched follow-ups

```json
[
  "F-4",
  "F-5",
  "F-6",
  "F-7",
  "F-8",
  "F-9",
  "F-10",
  "F-11",
  "F-12"
]
```

## Probe triage

```json
[
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-1",
    "origin": "H-A-11; missing-scope plan and doctor findings",
    "rationale": "Finding lines omit the R-010 grant. Destination is a maintained plan and doctor assertion of the reference and grant. Validation remains PROPOSED. Linked repair R-1."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-2",
    "origin": "H-A-8, M-A-28; preview invalid stderr",
    "rationale": "Wrong error code and problem. Fail-closed exit held. Linked repairs R-2. Validation remains PROPOSED."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-3",
    "origin": "H-A-8, M-A-32; preview ignore receipt",
    "rationale": "Successful preview omitted the ignore report. Authority held. Linked repair R-3. Validation remains PROPOSED."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-4",
    "origin": "H-A-7, M-A-22 to M-A-26, M-A-39",
    "rationale": "Wiring logs are investigative. Per-caller maintained tests are follow-up R-4 for live_parameters callers. Preview admission and fail-closed assertions belong with R-2 and R-3. Validation remains PROPOSED."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-5",
    "origin": "H-A-10, M-A-14",
    "rationale": "Truncated tree and git/trees 404 were probe mutations. Maintained fail-closed tests already cover invalid file and non-regular paths. Promotion remains PROPOSED and does not by itself withhold this decision."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-6",
    "origin": "H-A-5, M-A-30; golden receipt and capture",
    "rationale": "Maintained tests assert commit and the substring published, not the digest. Executed receipts carried the digest. Strengthening the golden assertion remains PROPOSED."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-7",
    "origin": "H-A-6 named doctor; M-A-21",
    "rationale": "Authority held. R-012 directory for named --repo is unsettled. Archive until F-4 is settled."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-8",
    "origin": "M-A-40 dry-run invalid file",
    "rationale": "First error is the scope diagnosis. Second error is F-5 FOLLOW_UP."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-9",
    "origin": "H-A-9 fake gh blob SHA ignore",
    "rationale": "Faulty oracle. Product requested the tree SHA. Not a product finding."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-10",
    "origin": "H-A-3 first archive workspace run",
    "rationale": "Failed setup: no .git. Later clone run passed. Not diagnostic RED."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-11",
    "origin": "M-A-34 plan named-repo from non-git cwd",
    "rationale": "Harness CONFIRMED_FINDING was wrong. Exit 2 was git.command_failed. Faulty probe, archived with correction."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-12",
    "origin": "M-A-5 parser-size-exactly-16kib",
    "rationale": "Hash padding made invalid TOML. Faulty oracle, archived."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-13",
    "origin": "M-A-20 doctor ignore from checkout",
    "rationale": "Doctor from checkout reported ignore. Harness search string was wrong. Product observation held."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-14",
    "origin": "H-A-1, H-A-4, M-A-44, M-A-45 maintained suites",
    "rationale": "These runs confirm existing tests. They are not new probes to graduate."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-15",
    "origin": "H-A-12, M-A-48 live plan of this repository",
    "rationale": "NOT_ATTEMPTED. Packet forbids live planning. Post-merge live plan remains a later step."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-16",
    "origin": "Passing authority and parser probes",
    "rationale": "Investigative corroboration of maintained or probed contracts. Finite fixtures; fake gh is not live GitHub."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-17",
    "origin": "M-A-43 operator settings repositories key",
    "rationale": "Extra key made settings invalid. Shows the key is not an admitted grant. Passing control."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-18",
    "origin": "M-A-38 out-of-scope remedy",
    "rationale": "Oracle used plan stderr. Finding lines on that run still omit the grant. Faulty relative to R-010. W-P-1 is the finding-line witness."
  }
]
```

## Coverage matrix

```json
[
  {
    "id": "COV-1",
    "item": "Polling or retry loops",
    "reason": "The published-scope loader is a single fetch sequence, not a poll or retry loop.",
    "result": "INAPPLICABLE"
  },
  {
    "id": "COV-2",
    "item": "Saved positive evidence",
    "reason": "Replay used the recorded scope and did not refetch. Moriarty paired a captured grant with a later invalid published file. Untested: --from-record replay and live revocation between capture and a later live run.",
    "result": "EXERCISED"
  },
  {
    "id": "COV-3",
    "item": "Identity, switch, or readiness decisions",
    "reason": "Incomplete or unreadable published reads failed closed on truncated-tree and missing-tree probes and on maintained invalid-file tests. Untested: live GitHub permission errors and an interrupt during the blob read.",
    "result": "EXERCISED"
  },
  {
    "id": "COV-4",
    "item": "CLI and recovery commands",
    "reason": "Plan, doctor, preview, and dry-run recovery were exercised. R-010 finding text, preview recovery, and preview ignore report failed. Untested: preview --human text and a live clone plan of this repository.",
    "result": "EXERCISED"
  },
  {
    "id": "COV-5",
    "item": "Repository conventions",
    "reason": "Holmes ran workspace tests after a git-clone setup, plus clippy, fmt, and Python tests. Moriarty reran the published-scope suites. CI on the pull request was green at the last front-office check. CodeRabbit skipped.",
    "result": "EXERCISED"
  },
  {
    "id": "COV-6",
    "item": "Live GitHub published-scope read",
    "reason": "Authorized tools forbade live planning against production beyond metadata reads. Fake gh is not GitHub. This limit stays visible. The post-merge live plan remains a later definition-of-done step.",
    "result": "NOT_EXERCISED"
  }
]
```

## Notes

```json
[
  "Draft decision CHANGES_REQUIRED for head 3f120aa01839b50c6521d96328e35a1f3f8dc33e. Not issued. The checker has not returned.",
  "READY is withheld by required repairs F-1, F-2, and F-3. Completing R-1, R-2, and R-3 is the path to READY for this head's obligations. Follow-ups do not withhold READY.",
  "No CRITICAL or HIGH finding is registered. The decision is not BLOCKED: fail-closed admission held on the exercised invalid and non-regular paths, and the required repairs are bounded.",
  "The front office authored the pull request. Investigator testimony is not a substitute for cited artifacts. Front-office conclusions are not evidence.",
  "First decision check of edition cda3d299d4b0d09eab4c2b4dc3b9b662cb6fb9362fe2bab86c40db441e4d86f6 recommended revise and recheck. FAIL was NOTE-TESTIMONY only. Product findings F-1, F-2, F-3, and F-6 held. This edition corrects that sentence, replaces testimony locators, and records the repair wording. The decision is not issued until the revised edition is rechecked.",
  "Coverage limits: live GitHub planning was not run; FAQ checkout was not examined; pull request 543 overlap is recorded and not resolved; fake gh is not live GitHub; proposed probe graduations are not validated tests.",
  "Fresh blind code pass is not required for this first review of an unrepaired head. It becomes required before a later READY if material code repairs are reviewed only by investigators who saw these findings.",
  "Do not merge from this draft. The subject branch was not edited.",
  "Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change."
]
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
