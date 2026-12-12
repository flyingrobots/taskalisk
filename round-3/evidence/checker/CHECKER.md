# Decision check

Case: pr-451-30c27d96-round-3
Head: 30c27d962b954e40db5e0e2582b7e8e84107ab73
Reviewer basis: SEQUENTIAL_SELF_CHECK
Prior exposure: the same agent wrote the sequential Watson, Holmes, and Moriarty passes, the Watson recall, and the draft case.
Author overlap: the reviewer did not author the pull request.
Plain voice: yes
Fresh checker: unavailable

## Materials examined

Draft case prepared from case.json, edition 4f4e26baf1621cf3b8bc2b7a5b40d6f363f9c04868432d4463980366378165a1. Original testimony: WATSON_FIRST.md, HOLMES.md, MORIARTY.md, WATSON_REPAIRS.md. Underlying evidence reopened for this check: closures.rs completed_finding and L3 fixtures, lifecycle_audit.rs regression, audit.rs live path and L1h fixtures, local.rs L4 fixture, human.rs lifecycle arm, lifecycle finding schema, clippy rebuild output, workspace and Python test output, clone audit outputs, and schema validation output.

## Decision obligations

### O-1 documented audit path
Result: HOLDS
Evidence: audit::live resolves --repo through live_home and audits resolved.dir. From a non-git directory, audit --repo naming the scratch clone emitted 43 flyingrobots/taskalisk findings and recorded that home. The same result appeared for --repo ., the named path from another Git checkout, and a relative path. A missing path is diagnosed as neither an existing checkout directory nor OWNER/NAME.

### O-2 lifecycle findings and dispatch consequence
Result: HOLDS for the examined clone audit, with the coverage limits below.
Evidence: the clone audit reported L1, L1h, L3, and L4. L3 findings from completed_finding still carry closed_at timestamps. Plan schema 1.5.0 remains the lifecycle profile mapping. The maintained replay test withholds committed work until a trusted pull is visible.
Limits: this clone run produced no L2 finding. Live plan capture and offline replay were not rerun in this round.

### O-3 only L2 withholds dispatch
Result: HOLDS for source and the live findings observed.
Evidence: finding() sets withhold_dispatch from rule == "L2". Observed clone findings other than L2 had withhold_dispatch false. No L2 finding was present in that run.

### O-4 command never deletes, closes, or opens anything
Result: HOLDS for declared effects and the help claim test.
Evidence: audit effects declare writes as an empty list. The help test asserts that declaration.

### O-5 each invariant has a passing and a failing fixture
Result: HOLDS
Evidence: L1h failing fixture emits L1h for a merged pull request with empty closing references. L1h passing fixture suppresses the finding when a closing reference names the inventoried task. L3 failing fixture emits an L3 violation for a completed feature without a merge. L3 passing fixture emits no L3 for a completed decision with a durable record. L2 has hold and release fixtures. L4 has removable and needs_attention fixtures. L1 has a local finding fixture.

### O-6 declared schemas
Result: HOLDS for the observed lines.
Evidence: clone audit stdout and stderr validated against the declared schemas. Help declared the lifecycle finding schema.

### O-7 required clippy and CI
Result: HOLDS for the required local clippy command and the completed GitHub workspace check.
Evidence: after cargo clean -p taskalisk, cargo clippy --workspace --all-targets --locked -- -D warnings rebuilt taskalisk and exited 0. GitHub check Rust workspace passed on this head. The macOS native runner was still pending when last read. Local workspace tests passed.

### O-8 merge resolution after #431
Result: HOLDS
Evidence: the delta does not touch human.rs or the skill table. The skill result-lines row-count test passed. Doctor help tests passed.

### O-9 round budget
Result: HOLDS
Evidence: round 3 exceeds the default budget of 2. The prior case left no open CRITICAL or HIGH finding. F-1 HIGH is WITHDRAWN. The user requested this round.

## Material reassurances

### R-1 F-1 repair
Result: HOLDS
Evidence: source, regression test, and live named-path audits from another directory.

### R-2 F-2 repair
Result: HOLDS
Evidence: the L1h and L3 fixtures assert emitted findings and passed.

### R-3 F-7 repair
Result: HOLDS
Evidence: completed_finding takes Option<&String>. Call sites pass as_ref() or Some(&closed_at). Required clippy succeeded after rebuild. L3 fixtures passed. Live L3 evidence still records closed_at.

### R-4 receipt-read rewrite
Result: HOLDS
Evidence: filter_map(Result::ok) and map_or_default preserve the previous receipt read. The regression test passed.

## Required repairs

No REQUIRED_REPAIR finding remains open.

### F-1, F-2, and F-7
Result: HOLDS as repaired and withdrawn from the open set.
Evidence: the prior defects are absent at this head.

## Probe dispositions

### P-1, P-3, P-4, P-5
Result: HOLDS as ARCHIVE.

### P-2
Result: HOLDS as PROMOTE. The maintained regression exists. Mutation calibration was not performed.

## Decision

Draft decision: READY
Recommendation: issue as drafted.
Path to READY: none remaining.
Open findings that remain unadjudicated: F-3, F-4, F-5, F-6.
Fresh blind code pass: not performed. No fresh context was available. That coverage limit stays visible.
READY is a scoped review decision. It does not authorize merge. A delta receipt does not admit a candidate.
