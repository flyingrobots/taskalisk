# Watson recall

Case: pr-451-30c27d96-round-4-full
Head: 30c27d962b954e40db5e0e2582b7e8e84107ab73
Role: Watson
Manner: plain
Phase: recall
Exposure: Same context as the first deposition. The first deposition is preserved unchanged. Holmes and Moriarty testimony and the provisional findings were available for this recall.

## Repair menu

W-R-1. F-1. No further repair. Named-path audits from another directory still report flyingrobots/taskalisk. Disposition: ACCEPTED as repaired. Validation: VALIDATED by source and execution.

W-R-2. F-2. No further repair. L1h and L3 passing and failing fixtures still pass. Disposition: ACCEPTED as repaired. Validation: VALIDATED.

W-R-3. F-7. No further repair. The parameter is `Option<&String>`, and the required clippy command succeeded. Disposition: ACCEPTED as repaired. Validation: VALIDATED.

W-R-4. F-3. Optional follow-up: emit L1h only when the closing references are absent, and keep invalid frontmatter as its own report. Audience: maintainers reading L1h. Scope: FOLLOW_UP. Acceptance: a merged pull request whose closing reference names an issue with invalid frontmatter does not also appear as a missing association, unless the contract requires that report. Validation: PROPOSED. This remains a non-blocking FOLLOW_UP with no required repair.

W-R-5. F-4. Optional follow-up: remove the review-finding allOf clauses from the lifecycle finding schema. Audience: schema consumers. Scope: FOLLOW_UP. Acceptance: current lifecycle findings still validate, and the schema no longer names adjudication or review outcome. Validation: PROPOSED. This remains a non-blocking FOLLOW_UP with no required repair.

W-R-6. F-5. Optional follow-up: include evidence in human lifecycle lines, or document that `--human` omits evidence. Audience: operators using `--human`. Scope: FOLLOW_UP. Acceptance: an operator can see the evidence, or the documentation states the omission. Validation: PROPOSED. This remains a non-blocking FOLLOW_UP with no required repair.

W-R-7. F-6. Optional follow-up: associate leftover work with the open pull request's current task when one exists, rather than a closed issue named in the same closing references. Audience: operators reviewing leftover work. Scope: FOLLOW_UP. Acceptance: the current branch is not reported as leftover work of a closed issue solely because an open pull request also names that closed issue. Validation: PROPOSED. This remains a non-blocking FOLLOW_UP with no required repair.

## Probe triage

W-P-1. M-A-1. Disposition: ARCHIVE. The required clippy check already expresses the lint contract.

W-P-2. M-A-2. Disposition: ARCHIVE. Live L3 evidence is case evidence.

W-P-3. M-A-3. Disposition: PROMOTE. The maintained `--repo PATH` regression already expresses the contract.

W-P-4. M-A-4. Disposition: ARCHIVE. The live capture depends on current GitHub state.

W-P-5. M-A-6. Disposition: ARCHIVE. Schema validation of case output is evidence.

W-P-6. M-A-8. Disposition: ARCHIVE. The continued follow-ups are already recorded.

W-P-7. M-A-9. Disposition: PROMOTE. The maintained lifecycle replay test already expresses L2 hold and release. Live capture and replay are case evidence.

W-P-8. M-A-10. Disposition: ARCHIVE. The missing default-tip run is failed setup for a checkout that lacked the documented default-branch commit.

## Audiences

A maintainer can treat the named-path, fixture, and clippy repairs as complete at this head. An operator still sees the documented audit command. A consumer still validates current findings. The follow-ups F-3 through F-6 remain non-blocking FOLLOW_UP findings with no required repair. They do not require a change before this scoped decision.
