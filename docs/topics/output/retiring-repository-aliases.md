# Validate retirement of a repository alias

Before removing an alias, pause dispatch and settle claims in the affected scope. Compare the issues named by the same roots and frontmatter references before and after the change. This procedure covers GitHub.com repositories. Use the provider instance, numeric repository ID and issue number as the comparison key. Keep the scope paused until the graph and destination policy pass their separate checks. [ADR 0016](../../adr/0016-transparent-repository-moves.md)

## Worked example

The alias replay fixture maps `legacy/alpha#1` to `moved/zeta#1`. Both addresses resolve to GitHub repository ID 23 before reuse. The ready task competes with `middle/work#1` for a hold and wins under its retained ordering name. In the example, a new repository with ID 99 takes the old name and has its own issue #1. The fixture gives it an independently observed ordering name, `aaa/replacement`. The second task, `middle/work#1`, is independently enrolled as repository ID 123. The two alias-free cases set the configured home to `moved/zeta` and verify that it is repository ID 23. The table shows the observed results of replay and identity-mapped comparison. [Alias replay fixture](../../../tests/fixtures/live/alias-replay.json)

| Case | Planner result | Identity comparison | Dispatch decision |
| --- | --- | --- | --- |
| Verified alias before reuse | Batch proposes `moved/zeta#1`, repository ID 23 | Baseline | Apply the current destination and claim checks |
| Alias still configured after reuse | Planner refuses with `historical_name_reused` | Required identity is unresolved | Keep paused |
| Alias removed with the old root intact | Batch proposes `legacy/alpha#1`, repository ID 99 | Nodes, readiness, rank and batch differ | Keep paused |
| Alias removed after correcting the root and original issue’s `.id` | Batch again proposes `moved/zeta#1`, repository ID 23 | The identity-mapped graph and batch match the baseline | Require fresh destination checks |

*Table 1. Reusing an issue number can change the selected task while producing a valid plan.*

## Reproduce the retirement check

The [baseline](../../../tests/fixtures/live/alias-retirement/alias-intact.json), [refused alias](../../../tests/fixtures/live/alias-retirement/alias-refuses-reuse.json), [premature removal](../../../tests/fixtures/live/alias-retirement/retired-too-soon.json) and [corrected removal](../../../tests/fixtures/live/alias-retirement/retired-and-corrected.json) captures retain the exact evaluated inputs. Run the commands from the repository root with a build that includes the repository-move comparison command. The retained [premature](../../../tests/fixtures/live/alias-retirement/premature-comparison.json) and [corrected](../../../tests/fixtures/live/alias-retirement/corrected-comparison.json) receipts came from the exact [comparison revision](https://github.com/flyingrobots/taskalisk/commit/35f62d8467150058770919dae1335d28e2a33f52).

```sh
comparison_checkout=$(mktemp -d)
git fetch origin 35f62d8467150058770919dae1335d28e2a33f52
git worktree add --detach "$comparison_checkout" 35f62d8467150058770919dae1335d28e2a33f52
comparison_target="$comparison_checkout/out"
comparison_host=$(rustc -vV | sed -n 's/^host: //p')
cargo build --locked --manifest-path "$comparison_checkout/Cargo.toml" --target-dir "$comparison_target" --target "$comparison_host" -p taskalisk
comparison="$comparison_target/$comparison_host/debug/taskalisk"
fixtures=tests/fixtures/live/alias-retirement
"$comparison" plan --offline --from-bundle "$fixtures/alias-refuses-reuse.json"
"$comparison" compare-repo-moves --baseline "$fixtures/alias-intact.json" --candidate "$fixtures/retired-too-soon.json"
"$comparison" compare-repo-moves --baseline "$fixtures/alias-intact.json" --candidate "$fixtures/retired-and-corrected.json"
```

*Listing 1. The alias replay refuses reuse. The comparison reports `different` for premature removal and `equivalent` for the corrected graph.*

Both comparison commands exit 0 because they produced receipts. Require a supported receipt with `baseline_projection` and `candidate_projection` both set to `complete` and `graph.verdict` set to `equivalent`.

For the live candidate, use a separate [policy-capable revision](https://github.com/flyingrobots/taskalisk/commit/bd8b2a66fe496986497f6e300b87e21948ece4f8). Supply the staged alias-free settings and a canonical issue in the proposed batch.

```sh
policy_checkout=$(mktemp -d)
git fetch origin bd8b2a66fe496986497f6e300b87e21948ece4f8
git worktree add --detach "$policy_checkout" bd8b2a66fe496986497f6e300b87e21948ece4f8
policy_target="$policy_checkout/out"
policy_host=$(rustc -vV | sed -n 's/^host: //p')
cargo build --locked --manifest-path "$policy_checkout/Cargo.toml" --target-dir "$policy_target" --target "$policy_host" -p taskalisk
policy="$policy_target/$policy_host/debug/taskalisk"
"$policy" plan --alias-settings "$candidate_settings" --check-alias-destination "$canonical_issue" --capture-bundle
```

*Listing 2. Run fresh destination policy checks and retain the candidate capture.*

Require a fresh `repository_alias_destination.verdict` of `verified` for the expected issue and repository ID, with dispatch still paused. Set `policy_capture` to `.parley/receipts/<run>/bundle.json` from **that same run**. Use the `comparison` executable built in Listing 1 and require complete projections and an equivalent graph.

```sh
"$comparison" compare-repo-moves --baseline "$retained_baseline" --candidate "$policy_capture"
```

*Listing 3. Compare the policy run’s graph with the retained baseline.*

Keep dispatch paused if settings or relevant observations change after the checks. Repeat the destination check and compare its new capture before adoption. The destination result records policy evidence with `launch_authorized: false`. The executor must separately confirm the current claim. Keep dispatch paused when any graph, policy or claim evidence is missing, stale, refused or unsupported. [Live destination check](https://github.com/flyingrobots/taskalisk/pull/219)

## Evidence to review

1. Retain the alias-enabled baseline captured before reuse. Preserve the original repository ID, the canonical destination, the authored references and their source locations. Use the retained baseline even if the latest live alias check now refuses.
2. Verify the configured home by numeric repository ID. Inspect every authorized root, `.id`, `.blocked_by` and `.children` that uses the historical name. Include closed prerequisites and containers reached by discovery. An unreadable required issue or an out-of-scope reference leaves the check unresolved.
3. After approved root or frontmatter corrections, replace a historical configured home with its verified canonical address. In the candidate settings, explicitly enroll the canonical repository by its verified numeric ID and retain its baseline ordering anchor. Omit the alias and capture the candidate during the live destination check while dispatch is paused. Preserve the other inputs and adopt the candidate settings for normal planning after completing the checks. Replay both snapshots from their retained evidence. Compare enrolled task and container identities, typed edges, frontier, rank and ordered batch. A valid plan alone can still select repository ID 99, as Table 1 shows.
4. Retain both capture digests, the identity comparison and a separate live destination policy result. Keep affected work paused on a mismatch, an unverifiable observation or a policy refusal. A matching comparison leaves the executor responsible for fresh eligibility and claim checks.

## Recovery options

- Correct the affected references to the current canonical repository when its continuity is verified and the edits are approved. Recompile and replay the corrected graph with the alias absent from the candidate settings while dispatch is paused.
- Restore the approved alias if GitHub again provides acceptable evidence for the historical name and the destination still has the expected numeric ID. While the old name points to a different repository, restoring the alias preserves the refusal.
- Hold dispatch when neither recovery is available. Preserve the unresolved references and their observations for maintainer review. Any change to the accepted retirement policy requires a separate maintainer decision.
