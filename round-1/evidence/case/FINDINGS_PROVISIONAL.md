<!-- case-input-sha256: fc42fc2a9b636f1d705cde18fe34ca86336de9b5c3807377248f262213a71824 -->

# Provisional findings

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
