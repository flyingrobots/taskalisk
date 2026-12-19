# Documentation

| Page | Job |
| --- | --- |
| [frontmatter-model.md](frontmatter-model.md) | Reference: the `issue-dag/2` frontmatter format |
| [rfc/README.md](rfc/README.md) | Design proposals and an RFC template |
| [Glossary](../GLOSSARY.md) | Taskalisk planning, milestone, and completion vocabulary |
| [threat-model.md](threat-model.md) | The threat model and the binding security policy |
| [topics/output/README.md](topics/output/README.md) | Reference: every line the compiler writes, its schemas, errors and exit statuses |
| [topics/output/test-plan.md](topics/output/test-plan.md) | The output contract's requirements and the tests that implement them |
| [topics/claims/README.md](topics/claims/README.md) | Reference: same-host task and resource reservations in Git Locks, their outcomes, guarded renewal, stopping a run when its claim lapses, the trusted publisher that gates protected writes, limits and verification evidence |
| [topics/claims/journal.md](topics/claims/journal.md) | Reference: the coordinated claim journal on a dedicated Git remote, its signed records, verification, outcomes, limits and verification evidence |
| [topics/claims/coordinator.md](topics/claims/coordinator.md) | Reference: the one coordinator that authorizes multi-host execution, its roles, authority time, barriers, operator recovery, transition history, limits and verification evidence |
| [topics/missions.md](topics/missions.md) | Reference: mission manifests, pinning them where the executing agent cannot write, amending, the pin store, and verification evidence |
| [topics/findings/README.md](topics/findings/README.md) | Reference: every finding code of `issue-dag-core` (document, run and body findings), its rule, and what to do about it |
| [decisions/0001-rust-issue-dag-contract.md](decisions/0001-rust-issue-dag-contract.md) | Decision: rebuild Taskalisk in Rust around a versioned contract |
| [decisions/0002-parley-output-contract.md](decisions/0002-parley-output-contract.md) | Decision: the output contract is Parley, and the Rust binary inherits it |
| [decisions/0003-milestone-and-roadmap-upkeep.md](decisions/0003-milestone-and-roadmap-upkeep.md) | Decision (proposed, revision 3): milestones and the ROADMAP are generated views, kept current by a sync job |
| [decisions/0004-views-live-in-a-generated-comment.md](decisions/0004-views-live-in-a-generated-comment.md) | Decision: views are published to one generated comment per container |
| [decisions/0005-publish-with-the-workflow-token.md](decisions/0005-publish-with-the-workflow-token.md) | Decision: the publisher uses the workflow token, with no trust entry |
| [decisions/0006-generated-writes-are-exempt-from-propose-then-apply.md](decisions/0006-generated-writes-are-exempt-from-propose-then-apply.md) | Decision: updates to the generated comment need no proposal |
| [decisions/0007-the-bulk-write-guard-classifies-changes.md](decisions/0007-the-bulk-write-guard-classifies-changes.md) | Decision: the bulk-write guard classifies why a view changed |
| [decisions/0008-build-the-approved-source-revision.md](decisions/0008-build-the-approved-source-revision.md) | Decision: CI builds the approved Rust revision from source |
| [decisions/0009-native-milestones-are-observational.md](decisions/0009-native-milestones-are-observational.md) | Decision: native GitHub milestones are observed only in v1 |
| [decisions/0010-a-table-board-with-a-dependency-graph.md](decisions/0010-a-table-board-with-a-dependency-graph.md) | Decision: the board is a table, and the dependency graph stays |
| [decisions/0011-review-the-revised-candidate-before-merging.md](decisions/0011-review-the-revised-candidate-before-merging.md) | Decision: the merge procedure for PR 147 and PR 148 |
| [decisions/0012-keep-gates-acceptance-and-view-scope-narrow.md](decisions/0012-keep-gates-acceptance-and-view-scope-narrow.md) | Decision: no new gate type, no automatic closing, no cross-repository views |
| [decisions/0013-define-the-root-failure-scope-and-board-partition.md](decisions/0013-define-the-root-failure-scope-and-board-partition.md) | Decision: the strict root, the failure matrix and the board partition |
| [decisions/0015-task-claiming.md](decisions/0015-task-claiming.md) | Decision: task lease eligibility, same-host coordination, and the multi-host pilot |
| [ADR 0016](adr/0016-transparent-repository-moves.md) | Decision: preserve Taskalisk graphs across verified repository moves |
| [ADR 0016 COOL IDEAS](adr/0016-transparent-repository-moves-cool-ideas.md) | Follow-on repository move experiments |
| [ADR 0018](adr/0018-external-milestone-members.md) | Accepted policy for future read-only external task membership. The current renderer still refuses external children. |
| [decisions/0019-release-availability.md](decisions/0019-release-availability.md) | Decision (disposition recorded, awaiting human-merge ratification): a cross-repository consumer needs verified delivery of each target it requires |
| [RFC 0020](rfc/0020-published-read-scope.md) | Accepted proposal: a repository may publish a default-branch read-scope allowlist. The current compiler still uses the home owner plus CLI flags, and threat-model C2 and C6 remain binding until a later change. |
| [ADR 0020](decisions/0020-published-read-scope.md) | Accepted future decision: published default-branch read scope. Current live planning still uses the home owner plus CLI flags. |
| [ADR 0019 COOL IDEAS](decisions/0019-release-availability-cool-ideas.md) | Follow-on release reports: leverage, counterfactual planning and release pressure |
| [decisions/decision-rulings.md](decisions/decision-rulings.md) | The adopted contract behind ADRs 0008 to 0013: failure matrix, board predicates, clarifications to 0004 to 0007 |
| [decisions/council/README.md](decisions/council/README.md) | The council packet for rounds 2 and 3: raw counsel, evidence, records and provisional records for other repositories |
| [decisions/decisions-ledger.md](decisions/decisions-ledger.md) | The ledger of decisions about the views: conclusions, actions required, and each round of counsel |
| [decisions/decisions-request.md](decisions/decisions-request.md) | The request to counsel; no decision is open after round 3 |
| [views.md](views.md) | Reference (proposed): the generated comment, enrolment, view inputs, board rules, write protocol, failures, triggers and doctor rules for ADRs 0003 to 0013 |

Release history is in [`../CHANGELOG.md`](../CHANGELOG.md).
