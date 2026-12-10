# Rehearse a repository move

This page records the nonproduction rehearsal that stage 4 of [ADR 0016](../../adr/0016-transparent-repository-moves.md) requires before any production cutover (flyingrobots/taskalisk#213). A scratch GitHub repository was transferred from the `flyingrobots` account to the `taskalisk` organization and back on 2026-12-10 (UTC). The issue bodies were never edited. Use the page as the procedure for a production move, and read *What the rehearsal did not cover* before relying on it.

The commands ran with the `taskalisk` binary built from `main` at commit `403898d`. Every file named below is retained in [`tests/fixtures/live/move-rehearsal/`](../../../tests/fixtures/live/move-rehearsal/), and [`repository_move_rehearsal.rs`](../../../crates/taskalisk/tests/repository_move_rehearsal.rs) checks offline that the evidence still replays and compares as recorded.

## The rehearsal graph

Two public scratch repositories held the graph. The first one moved. The second one, the peer, stayed in place, so the graph crossed the move in both directions.

| Issue | Kind | State | References |
| --- | --- | --- | --- |
| `flyingrobots/taskalisk-move-rehearsal#1` | container | open | `.children`: #2, #3, #4 and peer #2 |
| `flyingrobots/taskalisk-move-rehearsal#2` | task | closed | none |
| `flyingrobots/taskalisk-move-rehearsal#3` | task | open | `.blocked_by`: #2 and peer #1 |
| `flyingrobots/taskalisk-move-rehearsal#4` | task | open | `.blocked_by`: #3 |
| `flyingrobots/taskalisk-move-rehearsal#5` | task | open | none |
| `flyingrobots/taskalisk-move-rehearsal-peer#1` | task | closed | none |
| `flyingrobots/taskalisk-move-rehearsal-peer#2` | task | open | `.blocked_by`: #5 of the moved repository |

*Table 1. The rehearsal issues. A bare number names an issue of the moved repository.*

The moved repository has GitHub ID 1490877466 and the peer has ID 1490877545. The moved repository carried a ruleset on `main` that requires signed commits and pull requests and has no bypass actor, because the destination check reads those rules. Before the move, the plan put #3 and #5 on the frontier and proposed both as the batch.

## Procedure

Run each command from a checkout of the home repository. `plan --repo` takes a checkout directory, and `doctor --repo` takes `OWNER/NAME`. A run writes its capture to `.parley/receipts/<run>/bundle.json` and `evaluation.json`; copy both out before the next run, because the binary deletes older receipts.

1. **Capture the graph and the repository identities.** The baseline file is the trusted pre-move record of each numeric repository ID. It cannot be produced after the move.

   ```sh
   taskalisk plan --repo . --capture-bundle
   taskalisk doctor --repo "$historical" --repository-moves --bundle bundle.json > repository-baseline.jsonl
   ```

2. **Capture a baseline under the alias-capable profile.** Write operator settings with no approval that enroll every repository the roots reach ([`settings-baseline.json`](../../../tests/fixtures/live/move-rehearsal/settings-baseline.json)). Each enrolled repository needs three entries that agree: its name and ID in `enrolled_repositories`, its ID and name in `ordering`, and its name and ID in `historical_ids`.

   ```sh
   taskalisk plan --alias-settings settings-baseline.json --capture-bundle
   ```

3. **Pause dispatch and settle claims** for the affected scope, as *Settle claims before a repository move* in the [output reference](README.md) describes. The scratch repositories had no dispatch and no claim, so this step was a check with nothing to settle.

4. **Move the repository.** This is the only write of the procedure, and it needs the maintainer's authorization for that repository.

5. **Verify the identity.** Give the historical name and the baseline from step 1. Require `verified_move` for the moved repository and `unchanged` for every other one.

   ```sh
   taskalisk doctor --repo "$historical" --repository-moves --bundle bundle.json --repository-baseline repository-baseline.jsonl
   ```

6. **Approve the alias and the destination.** Write candidate settings ([`settings-candidate.json`](../../../tests/fixtures/live/move-rehearsal/settings-candidate.json)): keep the historical home, add the approval with the ID from step 1, put the canonical name in `read_scope`, `metadata_scope`, `approved_destinations` and `effect_scope`, and remove the moved repository from `enrolled_repositories`, because its approval enrolls it. Keep its `ordering` and `historical_ids` entries under the historical name.

7. **Plan, check the destination and capture, in one run.** Name a canonical issue of the proposed batch. Require exit 0 and a `taskalisk.repository_alias_destination` result with `verdict: verified` for the expected repository ID.

   ```sh
   taskalisk plan --alias-settings settings-candidate.json --check-alias-destination "$canonical#3" --capture-bundle
   ```

8. **Compare the graphs.** Use the capture of step 2 and the capture of that same step 7 run. Require both projections `complete` and `graph.verdict` `equivalent`.

   ```sh
   taskalisk compare-repo-moves --baseline baseline.json --candidate candidate.json --execution-scope execution-scope.json
   ```

9. **Replay each capture offline.** Each command must exit 0 and name the batch its live run proposed.

   ```sh
   taskalisk plan --offline --from-bundle candidate.json
   taskalisk plan --offline --from-record candidate-evaluation.json
   ```

10. **Keep dispatch paused** until every gate above has passed. A passing comparison or replay is evidence, never permission to dispatch.

## Observed outcomes

| Step | Observed | Evidence |
| --- | --- | --- |
| 1 | Both repositories `unchanged`; `discovery_complete` is true | `repositories-before.json` |
| 2 | Plan compiled; batch is historical #3 and #5 | `baseline.json`, `baseline-evaluation.json` |
| 4 | The transfer completed within ten seconds; the ID, the ruleset and the issue bodies were unchanged | none |
| 5 | Moved repository `verified_move` with expected and observed ID 1490877466; peer `unchanged` | `repositories-after-move.json` |
| 7 | Plan compiled at the canonical home; batch is canonical #3 and #5; destination `verified`, `launch_authorized` false | `candidate.json`, `candidate-evaluation.json`, `destination.json` |
| 8 | Graph `equivalent`, no changed field, equal graph digests; `destination_preflight.verdict` `unverified` | `comparison.json` |
| 9 | Four replays exit 0 with the recorded batches | the test named above |

*Table 2. The successful path.*

The comparison's own `destination_preflight` stays `unverified` with the reason `remaining_live_preflight_not_observed`, even when step 7 verified the destination in the same run. Read the destination verdict from the `taskalisk.repository_alias_destination` result of step 7.

A replay prints a different `artifact_hash` from its live run. A capture records no issue title or URL, so the replayed result document differs in those fields. `--from-record` is the check that a capture reproduces its recorded result.

## Refusals and recoveries

Each refusal below was provoked on purpose after the move, and exits 2. [`refusals.jsonl`](../../../tests/fixtures/live/move-rehearsal/refusals.jsonl) retains the error results.

| Attempt | Refusal | Recovery |
| --- | --- | --- |
| A plain `plan --repo .` | `frontmatter.invalid` for the container and the three open issues of the moved repository (".id is not the address of the issue that holds the document") and `graph.unresolved_prerequisites` | Plan with approved alias settings (steps 6 and 7) |
| The step 2 settings, unchanged | `repository_alias.refused`, `ordering_unverified` for the historical name | Approve the alias (step 6) |
| An approved alias whose destination is missing from `read_scope` | `repository_alias.refused`, `destination_outside_scope`; the remedy names the member to add | Add the canonical repository to `parameters.read_scope.repositories` |
| A destination check with an empty `effect_scope` | The plan compiles, then `repository_alias.destination_refused`, `outside_effect_scope` | Add the canonical repository to `effect_scope.repositories` |

*Table 3. Refusals after the move. The same commands passed once the recovery was applied.*

One refusal was not planned. The first step 2 run refused with `ordering_unverified` although nothing had moved, because the settings enrolled both repositories without `historical_ids` entries. Adding the two entries fixed it. The sample in the output reference shows `historical_ids` only for a moved repository, so an operator who enrolls an unmoved one meets this refusal first.

## Rollback

To undo a move, transfer the repository back to its previous owner and return to the step 2 settings. The rehearsal did this and observed the following.

| Check | Observed | Evidence |
| --- | --- | --- |
| Step 5 command, same baseline | Both repositories `unchanged` | `repositories-after-rollback.json` |
| The candidate settings, with the alias still approved | `repository_alias.refused`, `destination_unverified` for the canonical name | `refusals.jsonl` |
| The step 2 settings | Plan compiled; batch is historical #3 and #5 | `rollback.json` |
| Comparison of the baseline with the rollback capture | Graph `equivalent`; the two captures have the same `capture_sha256` | `rollback-comparison.json` |
| A plain `plan --repo .` | Plan compiled with the pre-move batch | none |

*Table 4. The rollback restored the exact baseline observations.*

Remove the approval when rolling back. An alias left in the settings refuses every plan, which is the designed outcome: an approved destination that GitHub no longer binds to the expected ID is never skipped. GitHub recorded no body edit on any issue of the moved repository across the move and the rollback.

A rollback is available only while nothing else has taken the historical name. If the name is reused, follow [Validate retirement of a repository alias](retiring-repository-aliases.md).

## What the rehearsal did not cover

- **Claims.** No claim existed, so draining and settling a real claim across a move was not exercised.
- **Pull requests.** The scratch repository had no open pull request, no linked pull request and no check run. Whether a pull request body that says `Closes` with the historical address still closes its issue after a move is not verified.
- **Organization settings.** No workflow ran in the destination. The effect of the organization's Actions policy and its web commit signoff requirement on a release workflow is not verified.
- **Review tooling.** No review bot or merge gate ran against the moved repository.
- **Name reuse.** Nothing took the historical name. The alias retirement fixtures cover reuse offline.
- **Scale.** The graph had seven issues in two repositories. A production backlog has hundreds of issues and references to more repositories, each of which must be enrolled or left intentionally unenrolled.
- **Frontmatter rewrite.** No issue body was rewritten to the canonical name. The order that step requires is owned by flyingrobots/taskalisk#214.
