# Watson first deposition

Case: pr-451-30c27d96-round-4-full
Head: 30c27d962b954e40db5e0e2582b7e8e84107ab73
Role: Watson
Manner: plain
Phase: first deposition
Exposure: Sequential labeled pass in the same context. Prior cases for this pull request were known, including the delta READY at this same head. This first reading is not blind.
Audience: PR author, coordinator, maintainers, operators of the audit command, skill readers.
Available material: the complete candidate diff versus origin/main for the lifecycle audit command, the audit sources and tests, the skill claim for `audit --repo PATH`, the output reference for the lifecycle audit, plan schema 1.5.0, and doctor/help expectations.
Probes: none in this phase.

## Maintainer

The pull request adds a read-only `audit` command and a planning profile `taskalisk/lifecycle-audit/1`. The candidate contains 33 files and the commits from the lifecycle implementation through the clippy repair of `completed_finding`.

A maintainer can follow the command path. `audit::live` resolves `--repo` through `cli::live_home`, reports the home repository, and audits `resolved.dir`. Missing-link emission uses L1h for a merged pull request and L1 for an open one when no closing reference names an inventoried task. L3 findings come from closed inventoried tasks. Local findings associate branches with inventoried tasks and classify leftover work as L4.

The question "do I need to change anything?" cannot be answered from the sources alone. Required clippy, the finding fixtures, and a live audit decide whether the recorded acceptance holds at this head.

The L1h fixtures cover a merged pull request with empty closing references and suppression when a closing reference names the inventoried task. The L3 fixtures cover a completed feature without a merge and a completed decision with a durable record. L2 has hold and release fixtures. L4 has removable and needs_attention fixtures. L1 appears when the local fixture clears the inventoried task.

## Operator

The documented command is `taskalisk audit --repo PATH`. The output reference says to run `taskalisk audit --repo .` from a checkout that has the default branch's current commit. It states that only L2 carries a dispatch hold, that exit 1 means findings need attention, and that exit 2 means an inventory or document failed validation.

An operator using `--human` sees `rule subject: classification`. The JSON finding still carries evidence. That difference is visible if the operator compares the two forms.

The skill tells the operator to select `plan --profile taskalisk/lifecycle-audit/1 --capture-bundle` to apply L2 holds and retain inputs for replay.

A missing path that is neither a directory nor OWNER/NAME is described by `live_home` as neither an existing checkout directory nor an OWNER/NAME.

## Consumer

The skill describes one `taskalisk.lifecycle_finding` per finding, with the rule, subject, classification, evidence and dispatch consequence. Help is expected to declare that schema and empty writes.

The lifecycle finding schema requires the finding fields and also carries allOf clauses that mention `adjudication`, `disposition`, `unknown_because`, `outcome`, `merged_at`, `timing`, and `blocking`. Those names belong to review findings. A schema consumer can still validate current lifecycle findings if those fields are absent, because the clauses apply only when the named properties are present.

Plan schema 1.5.0 is the lifecycle profile mapping. Doctor help is expected to list `audit` and plan versions through 1.5.0. The skill result-lines table is expected to contain 18 rows after the audit row was added beside the mission rows.

## Limits

This deposition does not execute the command, the lints, or the tests. It records what a reader can tell from the complete candidate sources and the surrounding contracts. Prior exposure means this is not a blind first reading.
