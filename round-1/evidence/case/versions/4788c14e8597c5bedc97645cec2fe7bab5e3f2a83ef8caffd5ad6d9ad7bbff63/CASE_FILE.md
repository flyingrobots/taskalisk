<!-- case-input-sha256: 4788c14e8597c5bedc97645cec2fe7bab5e3f2a83ef8caffd5ad6d9ad7bbff63 -->

# Case pr-431-e232e2f0-full

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Pinning records the manifest digest and the pinning identity in a receipt.",
    "An amendment attempted by the executing identity is refused.",
    "Amending requires a new pin by a trusted owner and keeps the old manifest retrievable by digest.",
    "Authority flags default to false and an absent flag is false.",
    "Manifest text is treated as data and never as instructions.",
    "The store keeps pinned manifests immutable and retrievable; corruption fails closed.",
    "Skill claims for mission result lines are marked and tested.",
    "Help and docs describe the shipped commands.",
    "claim_journal git helpers used by the mission store compile under the crate visibility rules.",
    "The claim_watch flake fix waits for poll reads without weakening the asserted property."
  ],
  "audience": [
    "maintainers deciding whether to merge pull request 431",
    "operators who pin and show mission manifests",
    "agents that later consume pinned manifests"
  ],
  "authorized_actions": "Inspect, run bounded probes in scratch space, write case files outside the subject checkout, file Baker Street evidence and the review receipt on the pull request. Do not modify the pull request branch.",
  "authorized_tools": "git, cargo, python3, gh, file reads, local process execution of the built binary and tests",
  "budget": "Focused tier: source inspection, bounded local probes, mission tests, decision check. Stop when the scoped decision is supported.",
  "capabilities": {
    "bounded_execution": "available",
    "continuation": "same agent sequential",
    "fresh_contexts": "unavailable: this reviewer is a subagent instructed not to spawn additional subagents; labeled sequential passes are used",
    "remote_operations": "gh authenticated as flyingrobots",
    "separate_worktrees": "available"
  },
  "case_id": "pr-431-e232e2f0-full",
  "evidence_locations": [
    "pr-431 worktree at e232e2f0b0747a2f9e1390ff455240a8b44b1e5f",
    "case evidence directory"
  ],
  "execution": "Local probes in a case-owned scratch directory. Network limited to GitHub for filing. No production mutation. Subject checkout remains unmodified.",
  "phase": "issue",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Whether the candidate at the sealed head meets the mission-manifest pin/show contract, store immutability, skill claims, help/docs, claim_journal git visibility, and the claim_watch flake fix, for a merge-review READY or named repairs.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/taskalisk/pull/431",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "Full review of the pull request diff versus origin/main: taskalisk mission pin and mission show, the immutable mission store, skill claims for mission result lines, help and docs, the claim_journal/git.rs visibility change, and the claim_watch.rs poll-wait flake fix at this head.",
  "sealed_basis": {
    "base": "f33f142309ed16e8a7ea0089521b0a72e42fdb38",
    "dirty": "none",
    "head": "e232e2f0b0747a2f9e1390ff455240a8b44b1e5f",
    "merge_base": "f33f142309ed16e8a7ea0089521b0a72e42fdb38",
    "repository": "flyingrobots/taskalisk",
    "review_basis": "FULL",
    "worktree": "pr-431 worktree of task/391-mission-manifest"
  },
  "separation": "Sequential labeled passes by one reviewer. Watson first deposition is written from docs, help, and skill text before implementation adjudication. Sibling isolation is not available. Prior exposure is disclosed; blindness is not claimed.",
  "target": "flyingrobots/taskalisk pull request 431, head e232e2f0b0747a2f9e1390ff455240a8b44b1e5f, worktree of task/391-mission-manifest",
  "tier": "focused",
  "write_directory": "case directory outside the subject checkout"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 0
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[]
```

## Findings

```json
[]
```

## Rulings

```json
[
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "claim": "The mission pin and show contract holds at the sealed head.",
    "id": "RUL-1"
  },
  {
    "assessment": "SUPPORTED",
    "claim": "Human refusal prose for digest_mismatch says mission null because parse has not run.",
    "disposition": "note, not a finding: JSON refusal remains explicit and no wrong pin follows",
    "id": "RUL-2"
  },
  {
    "assessment": "SUPPORTED",
    "claim": "Store placement outside the executor write scope and a distinct executor identity are documented operational conditions.",
    "disposition": "documented trust story, not a missing command check required by the recorded contract",
    "id": "RUL-3"
  }
]
```

## Path to READY

```json
[]
```

## Batched follow-ups

```json
[]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "rationale": "Duplicate-key probes are investigative evidence; the maintained test covers one duplicated key."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "rationale": "Executor refusal probes corroborate the maintained two-identity test."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "rationale": "Concurrent pin and amend probes record compare-and-swap behavior."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "rationale": "Corruption probes record fail-closed store reads."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "rationale": "Oversized-manifest probes record size refusal."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-6",
    "rationale": "Clock-order probe did not make a valid chain unreadable."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-7",
    "rationale": "GIT_DIR redirection probe did not move the pin."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-8",
    "rationale": "Exact-byte probe showed stored bytes match the approved file."
  }
]
```

## Coverage matrix

```json
[
  {
    "detail": "The claim_watch change waits for poll reads. The test a_run_that_keeps_its_claim_is_polled_and_finishes_normally passed in the workspace suite. Mission pin has no poll loop.",
    "row": "Polling or retry loops",
    "status": "EXERCISED"
  },
  {
    "detail": "A later missing blob, forged manifest, or replace-ref mismatch dominated the saved pin and returned mission.store_corrupt.",
    "row": "Saved positive evidence",
    "status": "EXERCISED"
  },
  {
    "detail": "Pin identity is gh api user. Tests and probes used the fake gh producer. Untrusted, executor, case-folded, and unavailable identities were exercised.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "detail": "mission pin and mission show were run through the binary, including help, --human, missing flags, and store errors.",
    "row": "CLI and recovery commands",
    "status": "EXERCISED"
  },
  {
    "detail": "cargo fmt --all --check and cargo clippy --workspace --all-targets --locked --offline -- -D warnings succeeded. cargo test --workspace --locked passed.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"Decision READY for head e232e2f0b0747a2f9e1390ff455240a8b44b1e5f. Review basis FULL because no prior issued case exists for an ancestor. Fresh contexts unavailable; sequential labeled passes. Fresh blind code pass not required for this first examination. CI on this head succeeded, including Rust workspace and macOS. Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
