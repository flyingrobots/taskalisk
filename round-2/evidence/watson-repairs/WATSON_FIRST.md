# Watson first deposition

Case: pr-451-d642302c-round-2
Head: d642302c0667545442147eb8bbd78f90be6de6a8
Role: Watson
Manner: plain
Exposure: This pass is not blind. The reviewer already knew the prior CHANGES_REQUIRED case on 59365153 and the claimed F-1 and F-2 repairs. Fresh contexts were unavailable. The first-read assessment is labeled sequential and records that exposure.

## What a reader would do

An operator reading the skill row `audit --repo PATH` would expect the named checkout to be audited, including when the process starts in another directory. A maintainer reading issue 33 acceptance as data would expect each lifecycle invariant to have a passing and a failing fixture. A maintainer watching required checks would expect `cargo clippy --workspace --all-targets --locked -- -D warnings` to pass.

## Reader observations

W-C-1. The documented command names a path. If that path is ignored, findings can describe another repository. That is the prior F-1 concern, rechecked at this head.

W-C-2. Passing and failing fixtures are the recorded way to show each invariant's finding emission. L1h and L3 were the prior gap.

W-C-3. Human output prints rule, subject, and classification. A reader using `--human` does not see evidence on that line. JSON remains the action record.

W-C-4. Exit 2 for invalid frontmatter on issues 382 and 384 is a validation failure, not a missing command.

W-C-5. The merge of main after #431 added mission prose. A reader of help and the skill table needs both the lifecycle finding line and the mission lines.

## Limits

This deposition does not issue the case decision. Sibling testimony was not used as a substitute for reading the candidate.
