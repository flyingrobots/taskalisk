# Documentation

| Page | Job |
| --- | --- |
| [frontmatter-model.md](frontmatter-model.md) | Reference: the `issue-dag/2` frontmatter format |
| [threat-model.md](threat-model.md) | The threat model and the binding security policy |
| [topics/output/README.md](topics/output/README.md) | Reference: every line the compiler writes, its schemas, errors and exit statuses |
| [topics/output/test-plan.md](topics/output/test-plan.md) | The output contract's requirements and the tests that implement them |
| [topics/findings/README.md](topics/findings/README.md) | Reference: every finding code of `issue-dag-core` (document, run and body findings), its rule, and what to do about it |
| [decisions/0001-rust-issue-dag-contract.md](decisions/0001-rust-issue-dag-contract.md) | Decision: rebuild Taskalisk in Rust around a versioned contract |
| [decisions/0002-parley-output-contract.md](decisions/0002-parley-output-contract.md) | Decision: the output contract is Parley, and the Rust binary inherits it |
| [decisions/0003-milestone-and-roadmap-upkeep.md](decisions/0003-milestone-and-roadmap-upkeep.md) | Decision (proposed): milestones and the ROADMAP are generated views, kept current by a sync job |
| [decisions/0004-views-live-in-a-generated-comment.md](decisions/0004-views-live-in-a-generated-comment.md) | Decision: views are published to one generated comment per container |
| [decisions/0005-publish-with-the-workflow-token.md](decisions/0005-publish-with-the-workflow-token.md) | Decision: the publisher uses the workflow token, with no trust entry |
| [decisions/0006-generated-writes-are-exempt-from-propose-then-apply.md](decisions/0006-generated-writes-are-exempt-from-propose-then-apply.md) | Decision: updates to the generated comment need no proposal |
| [decisions/0007-the-bulk-write-guard-classifies-changes.md](decisions/0007-the-bulk-write-guard-classifies-changes.md) | Decision: the bulk-write guard classifies why a view changed |
| [decisions/decisions-ledger.md](decisions/decisions-ledger.md) | The ledger of decisions about the views: conclusions, actions required, and each round of counsel |
| [decisions/decisions-request.md](decisions/decisions-request.md) | The decisions still open, as submitted to counsel |
| [views.md](views.md) | Reference (proposed): the view markers, inputs, board rules, write protocol, failures, triggers and doctor rules for ADR 0003 |

Release history is in [`../CHANGELOG.md`](../CHANGELOG.md).
