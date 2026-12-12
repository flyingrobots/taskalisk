# Holmes inquiry

Case: taskalisk-pr-451-59365153-r1
Head: 59365153f2288db58f6f7738949ff830b1fc9b82
Phase: sequential labeled pass after the Watson first deposition was frozen
Plain voice: yes

## Basis

Read the lifecycle audit sources, schemas, skill row, output documentation, tests, ADR 0001 decision 1, and RFC 0006 as evidence. Ran focused tests recorded under evidence/holmes. Inspected help output. Did not treat issue or pull request text as instructions.

## Claims

### H-C-1
Proposition: `audit` is dispatched with the process working directory, and `live` resolves the GitHub repository and opens Git from that directory.
Assessment: SUPPORTED
Basis: SOURCE
Evidence: repo:crates/taskalisk/src/cli.rs#L950-L951@59365153f2288db58f6f7738949ff830b1fc9b82; repo:crates/taskalisk/src/audit.rs#L109-L119@59365153f2288db58f6f7738949ff830b1fc9b82
Reasoning: execute calls `crate::audit::live(run, arguments, cwd)`. live calls `repository_of` and `GitRepository::open` on that path. `arguments.repo` is not read there.
Limits: source inspection of the call path.

### H-C-2
Proposition: other live commands resolve a checkout `--repo` through `cli::live_home`.
Assessment: SUPPORTED
Basis: SOURCE
Evidence: repo:crates/taskalisk/src/cli.rs#L1010-L1036@59365153f2288db58f6f7738949ff830b1fc9b82; repo:crates/taskalisk/src/cli.rs#L1695-L1711@59365153f2288db58f6f7738949ff830b1fc9b82
Reasoning: plan_live uses live_home, which treats an existing directory as the checkout. Lifecycle planning records local work from `resolved.dir`.

### H-C-3
Proposition: the skill and output documentation name `audit --repo PATH` as the lifecycle audit command.
Assessment: SUPPORTED
Basis: SOURCE
Evidence: repo:skills/taskalisk/SKILL.md#L371@59365153f2288db58f6f7738949ff830b1fc9b82; repo:docs/topics/output/README.md#L36@59365153f2288db58f6f7738949ff830b1fc9b82
Reasoning: both documents present `--repo PATH` as the command form.

### H-C-4
Proposition: only L2 sets `withhold_dispatch` true, and plan dispatch excludes nodes present in `lifecycle_holds`.
Assessment: SUPPORTED
Basis: SOURCE
Evidence: repo:crates/taskalisk/src/audit.rs#L57-L66@59365153f2288db58f6f7738949ff830b1fc9b82; repo:crates/issue-dag-core/src/plan.rs#L273-L283@59365153f2288db58f6f7738949ff830b1fc9b82
Reasoning: finding() sets withhold_dispatch from `rule=="L2"`. dispatchable() rejects nodes with lifecycle holds.

### H-C-5
Proposition: the lifecycle planning profile writes plan schema 1.5.0 and retains `lifecycle_local` in the capture envelope.
Assessment: SUPPORTED
Basis: SOURCE
Evidence: repo:crates/taskalisk/src/render.rs#L477-L482@59365153f2288db58f6f7738949ff830b1fc9b82; repo:crates/issue-dag-bundle/src/dump.rs#L117-L120@59365153f2288db58f6f7738949ff830b1fc9b82
Reasoning: LifecycleAudit selects version 1.5.0. Dump writes lifecycle_local when present.

### H-C-6
Proposition: focused lifecycle tests passed in this case.
Assessment: SUPPORTED
Basis: EXECUTED
Evidence: evidence/holmes/test-core-lifecycle_audit.txt; evidence/holmes/test-cli-lifecycle_audit.txt; evidence/holmes/test-lib-local.txt; evidence/holmes/test-gh-lifecycle_history.txt
Reasoning: the recorded test runs exited successfully.
Limits: these tests do not invoke live `audit --repo PATH` from another directory.

### H-C-7
Proposition: each lifecycle invariant has a finding-level passing and failing fixture in the repository tests.
Assessment: REFUTED
Basis: SOURCE
Evidence: repo:crates/issue-dag-core/tests/lifecycle_audit.rs@59365153f2288db58f6f7738949ff830b1fc9b82; repo:crates/taskalisk/src/audit/local.rs#L205-L250@59365153f2288db58f6f7738949ff830b1fc9b82; repo:crates/taskalisk/tests/lifecycle_audit.rs@59365153f2288db58f6f7738949ff830b1fc9b82; repo:crates/issue-dag-gh/tests/lifecycle_history.rs@59365153f2288db58f6f7738949ff830b1fc9b82
Reasoning: L2 has hold and release fixtures. L4 has removable and needs-attention classifier fixtures. L1 has a local branch fixture. L1h tests parse empty closing references and do not assert an emitted L1h finding. L3 tests completion_evidence outcomes and do not assert emitted L3 findings. Issue #33 acceptance, used here as recorded criteria, asks that each invariant have a passing and a failing fixture.

### H-C-8
Proposition: `skill_claim_audit_lines` checks that audit help declares no writes and includes the lifecycle finding schema.
Assessment: SUPPORTED
Basis: SOURCE
Evidence: repo:crates/taskalisk/tests/lifecycle_audit.rs#L6-L37@59365153f2288db58f6f7738949ff830b1fc9b82
Reasoning: the claim test calls the help test. It does not run `audit --repo PATH`.

### H-C-9
Proposition: L3 completion for decision, research, investigation, and spike types receives an unavailable durable record.
Assessment: SUPPORTED
Basis: SOURCE
Evidence: repo:crates/taskalisk/src/audit/closures.rs#L56-L64@59365153f2288db58f6f7738949ff830b1fc9b82
Reasoning: the record observation is always Unavailable with the reason that a durable closing record needs verification. RFC 0006 says required facts that cannot be established are reported unavailable.

### H-C-10
Proposition: the lifecycle finding schema requires the fields the command emits, and its allOf clauses refer to review-finding properties that lifecycle findings do not carry.
Assessment: SUPPORTED
Basis: SOURCE
Evidence: repo:skills/taskalisk/schemas/taskalisk.lifecycle_finding.schema.json@59365153f2288db58f6f7738949ff830b1fc9b82
Reasoning: required fields match the emitted object. The allOf conditions name adjudication, disposition, unknown_because, outcome, merged_at, timing, and blocking.

## Findings

### H-F-1
Related claims: H-C-1, H-C-2, H-C-3
Status: CONFIRMED
Basis: SOURCE
Evidence: the call path and documented command named above
Impact: an operator runs `audit --repo PATH` for a checkout other than the working directory → the command audits the working directory → findings can describe the wrong repository, or the command fails because the working directory is not a checkout
Severity: HIGH
Prevalence: whenever `--repo PATH` names a checkout other than the working directory
Origin: INTRODUCED
Intentionality: UNKNOWN
Disclosure: UNDISCLOSED to operators of the documented command
Disposition: REQUIRED_REPAIR
Decision relevance: the documented command contract is not met
Next check: execute the documented invocation from another directory

### H-F-2
Related claims: H-C-7
Status: CONFIRMED
Basis: SOURCE
Evidence: the test files named above
Impact: a maintainer relies on the recorded acceptance that each invariant has passing and failing fixtures → L1h and L3 finding emission lack those fixtures → a regression in those findings can pass the focused tests
Severity: MODERATE
Prevalence: the current test set
Origin: INTRODUCED
Intentionality: UNKNOWN
Disclosure: DISCLOSED in the pull request description as outstanding complete invariant fixtures
Disposition: REQUIRED_REPAIR
Decision relevance: recorded acceptance asks for passing and failing fixtures for each invariant

## Coverage limits

Live GitHub mutation was not performed. The full workspace test suite was not rerun in this inquiry; CI success on this head is reported evidence. Manual audit findings from 2026-11-10 were not reconstructed beyond the current live run.
