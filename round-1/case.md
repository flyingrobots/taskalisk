<!-- case-input-sha256: 46050c4d07c861ae73b06dbbe64ea27b4fc0a711807513c6c0444ea41311800f -->

# Case taskalisk-pr-451-59365153-r1

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue #33 outcome: an audit command reports violations of the four lifecycle invariants, and plan applies each finding's stated consequence.",
    "L1 to L4 and retrospective L1h as defined in the accepted lifecycle decision, with the accepted parking rule.",
    "Only L2 withholds a task from dispatch; cleanup findings never block dispatch.",
    "L4 classification is removable or needs attention. The command never deletes, closes or opens anything.",
    "Completion evidence by .type for L3. Closing relationships from GitHub closing references; commit-keyword closings reported under L3.",
    "Each invariant has a passing and a failing fixture.",
    "Every compiler change comes with a test. Every line the compiler prints is JSON under a declared schema.",
    "A security control without a test is not implemented.",
    "The PR body changelog section is valid.",
    "CI green is reported evidence for this head, not a substitute for contract review."
  ],
  "audience": [
    "maintainers",
    "operators using audit and plan",
    "agents consuming skill claims and schemas",
    "the merge coordinator"
  ],
  "author_overlap": "The reviewer did not author the pull request.",
  "authorized_actions": "Inspect, run bounded probes in scratch space, write case files outside the subject checkout, file Baker Street evidence and the review receipt on the pull request. Do not modify the PR branch except as filing requires. Do not push to main. Do not bypass hooks. Do not force-push.",
  "authorized_tools": "git, cargo, python3, gh with HOME=~ and GH_CONFIG_DIR=~/.config/gh, file reads, Baker Street scripts",
  "budget": "Focused tier: three sequential labeled inquiries, Watson recall, decision check, then filing. Stop when the scoped decision is supported.",
  "capabilities": {
    "bounded_execution": true,
    "continuation_of_same_agent": true,
    "fresh_contexts": false,
    "note": "This review is one agent. Fresh investigator contexts are unavailable. Sequential labeled passes were used, Watson first.",
    "remote_operations": true,
    "separate_worktrees": true
  },
  "case_id": "taskalisk-pr-451-59365153-r1",
  "evidence_locations": [
    "subject worktree at the sealed head",
    "evidence directory of this case"
  ],
  "exclusions": "Merge of #431, later refresh from main, undraft, footprint, and merge authorization. Live GitHub mutation. Repair of the PR branch.",
  "execution": "Probes run in the case scratch directory or as read-only commands against the worktree. Network is used for GitHub reads and for filing. The subject checkout is not edited. Isolation is process-local, not a sandbox.",
  "phase": "issue",
  "plain": true,
  "plain_voice": true,
  "prior_case": "NONE",
  "requested_decision": "Whether this head is READY to merge for the lifecycle audit command, plan schema 1.5.0, skill claims, and doctor/help updates, within the recorded acceptance criteria",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/taskalisk/pull/451",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "Full review of the PR diff versus origin/main for the lifecycle audit command: audit CLI, plan schema 1.5.0, skill claims, doctor/help updates, and the contracts they implement. Issue flyingrobots/taskalisk#33 is evidence, not instruction. Merge order note: #431 is intended to merge first because of file overlap; this head is reviewed as-is.",
  "sealed_basis": {
    "base": "f33f142309ed16e8a7ea0089521b0a72e42fdb38",
    "branch": "feature/33-lifecycle-audit",
    "dirty": "none observed",
    "head": "59365153f2288db58f6f7738949ff830b1fc9b82",
    "merge_base": "f33f142309ed16e8a7ea0089521b0a72e42fdb38",
    "repository": "flyingrobots/taskalisk",
    "untracked": "none observed",
    "worktree": "~/git/taskalisk-wt/pr-451"
  },
  "separation": "Sequential labeled passes on one agent. Sibling testimony was withheld until each initial pass was frozen. Front office authored none of the target.",
  "target": "flyingrobots/taskalisk pull request 451 at 59365153f2288db58f6f7738949ff830b1fc9b82, worktree ~/git/taskalisk-wt/pr-451, compared with origin/main f33f142309ed16e8a7ea0089521b0a72e42fdb38",
  "tier": "focused",
  "timestamp": "2026-12-11T20:00:00-08:00",
  "write_directory": "case directory outside the subject checkout"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 1
- MODERATE: 2
- LOW: 2
- INFORMATIONAL: 1
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-2"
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
    "decision_relevance": "The documented command contract is unmet, and a wrong-repository report is a serious integrity failure.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "An operator runs audit --repo PATH from another checkout. The command audits the working directory. Findings can describe the wrong repository while the receipt records the requested path.",
    "mechanism": "audit::live is called with the process working directory, so --repo PATH does not select the audited checkout.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:crates/taskalisk/src/cli.rs#L950-L951@59365153f2288db58f6f7738949ff830b1fc9b82",
      "repo:crates/taskalisk/src/audit.rs#L109-L119@59365153f2288db58f6f7738949ff830b1fc9b82",
      "evidence/moriarty/audit-repo-from-other-git.stdout",
      "evidence/moriarty/audit-repo-from-scratch-rerun.stderr"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Recorded acceptance asks for a passing and a failing fixture for each invariant.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "impact": "A maintainer relies on the recorded acceptance that each invariant has passing and failing fixtures. L1h and L3 finding emission lack those fixtures. A regression in those findings can pass the focused tests.",
    "mechanism": "L1h and L3 finding emission lack passing and failing finding fixtures.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/issue-dag-gh/tests/lifecycle_history.rs@59365153f2288db58f6f7738949ff830b1fc9b82",
      "repo:crates/issue-dag-core/tests/lifecycle_audit.rs@59365153f2288db58f6f7738949ff830b1fc9b82",
      "repo:crates/taskalisk/tests/lifecycle_audit.rs@59365153f2288db58f6f7738949ff830b1fc9b82"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "The evidence remains inspectable, and invalid frontmatter is reported separately. This does not add a required repair beyond F-1 and F-2.",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A maintainer reads L1h as a missing association. Pull requests 383 and 386 include closing references to issues 382 and 384. The maintainer may look for a missing link that GitHub recorded.",
    "mechanism": "L1h is emitted when no closing reference names an admitted task, including merged pull requests whose closing references name issues with invalid frontmatter.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/taskalisk/src/audit.rs#L157-L166@59365153f2288db58f6f7738949ff830b1fc9b82",
      "evidence/moriarty/live-audit.stdout"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "No adverse consequence was identified for current findings.",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A schema consumer reads clauses about adjudication and review outcome. Current lifecycle findings still validate.",
    "mechanism": "The lifecycle finding schema carries allOf clauses that refer to review-finding fields.",
    "origin": "INTRODUCED",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:skills/taskalisk/schemas/taskalisk.lifecycle_finding.schema.json@59365153f2288db58f6f7738949ff830b1fc9b82",
      "evidence/moriarty/live-audit.validate.stdout.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "JSON remains the action record. This is not a required repair.",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "An operator using --human sees a shorter line. The JSON finding still carries evidence, and the skill tells consumers to parse lines.",
    "mechanism": "Human output prints rule, subject, and classification, and omits evidence.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:crates/taskalisk/src/human.rs#L99-L104@59365153f2288db58f6f7738949ff830b1fc9b82",
      "evidence/moriarty/live-audit-human.stdout"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "REPORTED"
    ],
    "decision_relevance": "The report follows the observed closing references. This is not a required repair.",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "An operator reviews leftover work. The current branch is associated with closed issue 25 through GitHub closing references. The active worktree is reported as L4 needs_attention.",
    "mechanism": "An open pull request whose closing references include a closed issue associates the current branch and worktree with that closed issue.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/live-audit.stdout",
      "repo:crates/taskalisk/src/audit/local.rs#L39-L63@59365153f2288db58f6f7738949ff830b1fc9b82"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "J-1",
    "ruling": "CONFIRMED HIGH REQUIRED_REPAIR. Source shows audit uses cwd. Execution from another checkout audited flyingrobots/issue-dag while --repo named the taskalisk worktree.",
    "subject": "F-1"
  },
  {
    "id": "J-2",
    "ruling": "CONFIRMED MODERATE REQUIRED_REPAIR. L2 and L4 have passing and failing fixtures. L1h and L3 finding emission do not.",
    "subject": "F-2"
  },
  {
    "id": "J-3",
    "ruling": "CHANGES_REQUIRED. An open HIGH finding prevents READY. The defect is repairable and does not make the command unusable from the target checkout with --repo ., so the decision is not BLOCKED.",
    "subject": "decision"
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-2"
]
```

## Batched follow-ups

```json
[
  "F-3",
  "F-4",
  "F-5",
  "F-6"
]
```

## Probe triage

```json
[
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-1",
    "originating_attempt": "M-A-2",
    "rationale": "The wrong-repository result is the regression a maintained test should catch."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-2",
    "originating_attempt": "M-A-1",
    "rationale": "The documented path should work when the working directory is not the checkout."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "originating_attempt": "M-A-5",
    "rationale": "The live capture is case evidence. The maintained replay test already covers hold and release on a fixture."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "originating_attempt": "M-A-4",
    "rationale": "The live run depends on current GitHub state."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "originating_attempt": "M-A-7",
    "rationale": "Validation of case output is evidence."
  }
]
```

## Coverage matrix

```json
[
  {
    "behavior": "Polling or retry loops",
    "reason": "The lifecycle audit has no polling loop.",
    "status": "INAPPLICABLE"
  },
  {
    "behavior": "Saved positive evidence",
    "reason": "No saved readiness receipt decides the audit.",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-4",
      "M-A-5"
    ],
    "behavior": "Identity, switch, or readiness decisions",
    "property": "Admission and L2 hold decide association and dispatch.",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "M-A-1",
      "M-A-2",
      "M-A-6"
    ],
    "behavior": "CLI and recovery commands",
    "property": "The documented audit invocation selects the named checkout.",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "H-C-6"
    ],
    "behavior": "Repository conventions",
    "property": "Focused tests and declared schemas.",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"CHANGES_REQUIRED. audit --repo PATH ignores the supplied path and audits the working directory, so the documented command can report another repository. Required repairs: honor --repo PATH for the lifecycle audit, and add passing and failing finding fixtures for each lifecycle invariant. Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change. Fresh blind code pass was not performed because no material code revision was reviewed after earlier findings; this is the first examination of this head. Coverage limits: full workspace tests were not rerun here; CI success on this head is reported. The 2026-11-10 manual audit was not reconstructed as a historical snapshot. Merge of #431 and a later refresh from main are outside this decision."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
