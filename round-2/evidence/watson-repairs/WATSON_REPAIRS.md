# Watson recall

Case: pr-451-d642302c-round-2
Head: d642302c0667545442147eb8bbd78f90be6de6a8
Role: Watson recall
Manner: plain
Exposure: Same context as the first deposition. The first deposition, Holmes verification, Moriarty attempts, and provisional findings were available.

## Repair menu

W-R-1. Finding F-7. Change `closed_at: &Option<String>` to `closed_at: Option<&String>` on `completed_finding`, and pass the closed-at value in the form that signature accepts. Then run `cargo clippy --workspace --all-targets --locked -- -D warnings` and confirm the required Rust checks pass. Scope THIS_CHANGE. Disposition REQUIRED_REPAIR. Validation PROPOSED.

W-R-2. Finding F-3. Report L1h only when the closing references do not name an issue, or distinguish a closing reference to an issue that failed frontmatter admission. Scope FOLLOW_UP. Validation PROPOSED.

W-R-3. Finding F-4. Remove the review-finding allOf clauses from the lifecycle finding schema, or replace them with clauses that name lifecycle fields. Scope FOLLOW_UP. Validation PROPOSED.

W-R-4. Finding F-5. Include evidence in the human lifecycle line, or document that `--human` omits evidence and that JSON is the action record. Scope FOLLOW_UP. Validation PROPOSED.

W-R-5. Finding F-6. Associate an open pull request's branch with a closed issue only when that association is the intended leftover-work report, or label the association so an operator can see that the closed issue came from a closing reference. Scope FOLLOW_UP. Validation PROPOSED.

## Probe triage

W-P-1. M-A-1. PROMOTE. The maintained regression already runs `audit --repo PATH` from another working directory. Live probes remain case evidence.

W-P-2. M-A-2. ARCHIVE. The missing-path diagnosis is case evidence.

W-P-3. M-A-5. ARCHIVE. The live capture depends on current GitHub state. The maintained fixtures cover finding emission.

W-P-4. M-A-6. ARCHIVE. Schema validation of case output is evidence.

W-P-5. M-A-8. MINIMIZE_THEN_PROMOTE. The clippy failure is already a required repository check. A separate maintained test is unnecessary if that check stays required.

## Reader consequence

A maintainer who treats required CI as the merge gate cannot treat this head as ready while clippy fails. An operator using `audit --repo PATH` from another directory now receives findings for the named checkout when that checkout can complete the audit. A reader of `--human` still sees the shorter line.
