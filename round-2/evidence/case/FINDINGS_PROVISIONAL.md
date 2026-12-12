<!-- case-input-sha256: 69e73f49f0be59ccf0ee87ab826856839bd1511536698a910b338aabf622e0b3 -->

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
    "id": "F-1",
    "mechanism": "audit::live is called with the process working directory, so --repo PATH does not select the audited checkout.",
    "notes": "Repaired at this head. live_home selects the named checkout. From another directory, audit --repo naming the scratch clone emitted flyingrobots/taskalisk findings. The prior HIGH defect is absent at this head.",
    "severity": "HIGH",
    "sources": [
      "repo:crates/taskalisk/src/audit.rs#L109-L120@d642302c0667545442147eb8bbd78f90be6de6a8",
      "evidence/moriarty/audit-clone-from-scratch.stdout",
      "evidence/holmes/lib-audit.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-2",
    "mechanism": "L1h and L3 finding emission lack passing and failing finding fixtures.",
    "notes": "Repaired at this head. L1h and L3 now have passing and failing finding fixtures. L4 has removable and needs_attention fixtures. The fixtures passed.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/taskalisk/src/audit.rs#L245-L275@d642302c0667545442147eb8bbd78f90be6de6a8",
      "repo:crates/taskalisk/src/audit/closures.rs#L116-L151@d642302c0667545442147eb8bbd78f90be6de6a8",
      "evidence/holmes/lib-audit.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Invalid frontmatter is reported separately. This does not add a required repair beyond F-7.",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A maintainer reads L1h as a missing association. Pull requests 383 and 386 include closing references to issues 382 and 384. The maintainer may look for a missing link that GitHub recorded.",
    "mechanism": "L1h is emitted when no closing reference names an admitted task, including merged pull requests whose closing references name issues with invalid frontmatter.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/taskalisk/src/audit.rs#L159-L166@d642302c0667545442147eb8bbd78f90be6de6a8",
      "evidence/moriarty/audit-clone-from-scratch.stdout"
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
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:skills/taskalisk/schemas/taskalisk.lifecycle_finding.schema.json@d642302c0667545442147eb8bbd78f90be6de6a8",
      "evidence/front/validate-clone-from-scratch.stdout"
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
    "impact": "An operator using --human sees a shorter line. The JSON finding still carries evidence.",
    "mechanism": "Human output prints rule, subject, and classification, and omits evidence.",
    "severity": "LOW",
    "sources": [
      "repo:crates/taskalisk/src/human.rs#L99-L104@d642302c0667545442147eb8bbd78f90be6de6a8",
      "evidence/moriarty/audit-clone-human.stdout"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "The report follows the observed closing references. This is not a required repair.",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "An operator reviews leftover work. The clone of feature/33-lifecycle-audit is associated with closed issue 25 through the open pull request's closing references. The main worktree is reported as L4 needs_attention.",
    "mechanism": "An open pull request whose closing references include a closed issue associates the current branch and worktree with that closed issue.",
    "severity": "LOW",
    "sources": [
      "repo:crates/taskalisk/src/audit/local.rs#L39-L63@d642302c0667545442147eb8bbd78f90be6de6a8",
      "evidence/moriarty/audit-clone-from-scratch.stdout"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED",
      "REPORTED"
    ],
    "decision_relevance": "Required CI failure is a confirmed bounded defect of this head. The repair is to accept Option<&String> and restore the required clippy command.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-7",
    "impact": "A maintainer runs the required clippy check. The check fails on this head. The change cannot pass the required Rust workspace and macOS native runner checks.",
    "mechanism": "completed_finding takes closed_at as &Option<String>, which clippy::ref_option denies under the workspace pedantic lints.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/taskalisk/src/audit/closures.rs#L9-L13@d642302c0667545442147eb8bbd78f90be6de6a8",
      "evidence/holmes/clippy.txt",
      "evidence/holmes/ci-failed.log"
    ],
    "status": "CONFIRMED"
  }
]
```
