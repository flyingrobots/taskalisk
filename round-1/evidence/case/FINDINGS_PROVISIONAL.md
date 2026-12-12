<!-- case-input-sha256: 46050c4d07c861ae73b06dbbe64ea27b4fc0a711807513c6c0444ea41311800f -->

# Provisional findings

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
