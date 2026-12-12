<!-- case-input-sha256: 4f4e26baf1621cf3b8bc2b7a5b40d6f363f9c04868432d4463980366378165a1 -->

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
    "notes": "Still repaired at this head. live_home selects the named checkout. From another directory, audit --repo naming the scratch clone emitted flyingrobots/taskalisk findings.",
    "severity": "HIGH",
    "sources": [
      "repo:crates/taskalisk/src/audit.rs#L109-L120@30c27d962b954e40db5e0e2582b7e8e84107ab73",
      "evidence/moriarty/audit-clone-from-scratch.stdout",
      "evidence/holmes/lifecycle-audit.txt"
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
    "notes": "Still repaired at this head. L1h and L3 passing and failing finding fixtures passed. L4 fixtures also passed.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/taskalisk/src/audit.rs#L245-L275@30c27d962b954e40db5e0e2582b7e8e84107ab73",
      "repo:crates/taskalisk/src/audit/closures.rs#L116-L151@30c27d962b954e40db5e0e2582b7e8e84107ab73",
      "evidence/holmes/lib-audit.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Invalid frontmatter is reported separately. This follow-up is below HIGH and does not prevent scoped READY.",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A maintainer reads L1h as a missing association. Pull requests 383 and 386 include closing references to issues 382 and 384. The maintainer may look for a missing link that GitHub recorded.",
    "mechanism": "L1h is emitted when no closing reference names an admitted task, including merged pull requests whose closing references name issues with invalid frontmatter.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/taskalisk/src/audit.rs#L159-L166@30c27d962b954e40db5e0e2582b7e8e84107ab73",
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
      "repo:skills/taskalisk/schemas/taskalisk.lifecycle_finding.schema.json@30c27d962b954e40db5e0e2582b7e8e84107ab73",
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
      "repo:crates/taskalisk/src/human.rs#L99-L104@30c27d962b954e40db5e0e2582b7e8e84107ab73",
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
    "impact": "An operator reviews leftover work. The clone of feature/33-lifecycle-audit is associated with closed issue 25 through the open pull request's closing references. The branch and the main worktree are reported as L4 needs_attention.",
    "mechanism": "An open pull request whose closing references include a closed issue associates the current branch and worktree with that closed issue.",
    "severity": "LOW",
    "sources": [
      "repo:crates/taskalisk/src/audit/local.rs#L39-L63@30c27d962b954e40db5e0e2582b7e8e84107ab73",
      "evidence/moriarty/audit-clone-from-scratch.stdout"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-7",
    "mechanism": "completed_finding takes closed_at as &Option<String>, which clippy::ref_option denies under the workspace pedantic lints.",
    "notes": "Repaired at this head. completed_finding takes closed_at as Option<&String>. After a clean rebuild, cargo clippy --workspace --all-targets --locked -- -D warnings exited 0.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/taskalisk/src/audit/closures.rs#L9-L13@30c27d962b954e40db5e0e2582b7e8e84107ab73",
      "evidence/holmes/clippy-rebuild.txt"
    ],
    "status": "WITHDRAWN"
  }
]
```
