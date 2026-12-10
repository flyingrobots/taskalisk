# Rehearse a repository move

This page records the nonproduction rehearsal that stage 4 of [ADR 0016](../../adr/0016-transparent-repository-moves.md) requires before any production cutover (flyingrobots/taskalisk#213). A scratch GitHub repository was transferred from the `flyingrobots` account to the `taskalisk` organization and back on 2026-12-10 (UTC). The issue bodies were never edited. The maintainer authorized both transfers of the scratch repository when directing this task; a production move needs its own authorization. Use the page as the procedure for a production move up to a paused, verified destination. The procedure does not resume dispatch. Read *What the rehearsal did not cover* before relying on it.

The commands ran with the `taskalisk` binary built from `main` at commit `403898d`. The files named in the Evidence columns and the linked settings are retained in [`tests/fixtures/live/move-rehearsal/`](../../../tests/fixtures/live/move-rehearsal/). The step 1 bundle and the raw `repository-baseline.jsonl` are not retained: `repositories-before.json` holds the identity result of that baseline, pretty-printed. It is a record to read, not an input: `--repository-baseline` takes the JSON Lines file that step 1 writes and refuses the pretty-printed copy. [`repository_move_rehearsal.rs`](../../../crates/taskalisk/tests/repository_move_rehearsal.rs) checks offline that the captures still replay and compare as recorded, that the profile, parameters and alias evidence of each settings file are what its capture ran with, and that the refusal and identity results are the recorded ones. A capture does not retain `metadata_scope` or `effect_scope`, so the test cannot compare those two members with a run.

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

Run each command from a checkout of the home repository. `plan --repo` takes a checkout directory, and `doctor --repo` takes `OWNER/NAME`. A run writes its capture to `.parley/receipts/<run>/bundle.json` and `evaluation.json`; copy both out when the run ends, because the binary keeps only the newest 50 receipts of a directory. The run ID is the `run` member of the first line a run prints.

In the commands, `$historical` is the repository's `OWNER/NAME` before the move and `$canonical` is its `OWNER/NAME` after it. Make each copy as soon as its run ends; step 1's own `doctor` command already reads `bundle.json`. The steps read the copies under these names:

```sh
cp .parley/receipts/<step 1 run>/bundle.json bundle.json
cp .parley/receipts/<step 2 run>/bundle.json baseline.json
cp .parley/receipts/<step 2 run>/evaluation.json baseline-evaluation.json
cp .parley/receipts/<step 7 run>/bundle.json candidate.json
cp .parley/receipts/<step 7 run>/evaluation.json candidate-evaluation.json
```

1. **Capture the graph and the repository identities.** The baseline file is the trusted pre-move record of each numeric repository ID. It cannot be produced after the move.

   ```sh
   taskalisk plan --repo . --capture-bundle
   cp .parley/receipts/<run>/bundle.json bundle.json
   taskalisk doctor --repo "$historical" --repository-moves --bundle bundle.json > repository-baseline.jsonl
   ```

2. **Capture a baseline under the alias-capable profile.** Write operator settings with no approval that enroll every repository the roots reach ([`settings-baseline.json`](../../../tests/fixtures/live/move-rehearsal/settings-baseline.json)). Each enrolled repository needs three entries that agree: its name and ID in `enrolled_repositories`, its ID and name in `ordering`, and its name and ID in `historical_ids`.

   ```sh
   taskalisk plan --alias-settings settings-baseline.json --capture-bundle
   ```

3. **Pause dispatch and settle claims** for the affected scope, as *Settle claims before a repository move* in the [output reference](README.md) describes. The scratch repositories had no dispatch and no claim, so this step was a check with nothing to settle. Record the edit count of every issue now, as described under *Observed outcomes*, so the counts can be compared after step 4 and after any rollback.

4. **Move the repository.** This is the only write of the procedure, and it needs the maintainer's authorization for that repository.

5. **Verify the identity.** Give the historical name and the baseline from step 1. Require `verified_move` for the moved repository and `unchanged` for every other one. Then compare each issue's edit count with the count recorded in step 3, and do the same after any rollback.

   ```sh
   taskalisk doctor --repo "$historical" --repository-moves --bundle bundle.json --repository-baseline repository-baseline.jsonl
   ```

6. **Approve the alias and the destination.** Write candidate settings ([`settings-candidate.json`](../../../tests/fixtures/live/move-rehearsal/settings-candidate.json)): keep the historical home, add the approval with the ID from step 1, replace the historical name with the canonical name in `read_scope`, add the canonical name to `metadata_scope` beside the historical one, put it in `approved_destinations` and `effect_scope`, and remove the moved repository from `enrolled_repositories`, because its approval enrolls it. Keep its `ordering` and `historical_ids` entries under the historical name.

7. **Plan, check the destination and capture, in one run.** Name a canonical issue of the proposed batch. Require exit 0 and a `taskalisk.repository_alias_destination` result with `verdict: verified` for the expected repository ID.

   ```sh
   taskalisk plan --alias-settings settings-candidate.json --check-alias-destination "$canonical#3" --capture-bundle
   ```

8. **Compare the graphs.** Use the capture of step 2 and the capture of that same step 7 run. Require both projections `complete` and `graph.verdict` `equivalent`. Read those fields: the command exits 0 whenever it produces a receipt, including one whose graph is `different`. The execution scope file lists the owners and repositories the executor may act in; [Repository move comparison](repository-move-comparison.md) describes it.

   ```sh
   taskalisk compare-repo-moves --baseline baseline.json --candidate candidate.json --execution-scope execution-scope.json
   ```

9. **Replay each capture offline.** Each command must exit 0 and name the batch its live run proposed.

   ```sh
   taskalisk plan --offline --from-bundle baseline.json
   taskalisk plan --offline --from-record baseline-evaluation.json
   taskalisk plan --offline --from-bundle candidate.json
   taskalisk plan --offline --from-record candidate-evaluation.json
   ```

10. **Preflight any frontmatter rewrite.** Before the first issue write that changes the moved repository's name in frontmatter, write the alias settings the rewritten graph will be planned with and run the offline preflight with the step 7 capture as the alias-intact baseline. Require exit 0 and a `taskalisk.repository_rewrite_preflight` result with `verdict: ready`. A refusal names what to fix: `repository_move.baseline_not_alias_intact` means the baseline approves no alias or the frontmatter was already rewritten, and `repository_move.enrolment_missing` names each reached repository, moved or not, that the baseline or the planned settings do not enrol. The command reads only the two files, so it can be run again after each correction. The rehearsal rewrote no frontmatter and so did not run this step; the retained `candidate.json` with `settings-candidate.json` passes it offline ([`repository_rewrite_preflight.rs`](../../../crates/taskalisk/tests/repository_rewrite_preflight.rs)). The rewrite itself still needs its own authorization.

    ```sh
    taskalisk compare-repo-moves --rewrite-preflight --baseline candidate.json --alias-settings settings-after-rewrite.json
    ```

11. **Stop with dispatch paused.** The procedure ends here. The alias profile has no worker launch or resume path, and the destination result always carries `launch_authorized: false`, so a verified step 7 is the expected end state and not a permission. A passing comparison or replay is evidence, never permission to dispatch. Resuming dispatch at the destination is a separate step that flyingrobots/taskalisk#214 gates on a fresh destination preflight.

## Observed outcomes

| Step | Observed | Evidence |
| --- | --- | --- |
| 1 | Both repositories `unchanged`; `discovery_complete` is true | `repositories-before.json` |
| 2 | Plan compiled; batch is historical #3 and #5 | `baseline.json`, `baseline-evaluation.json` |
| 4 | The transfer completed within twenty seconds; the ID, the ruleset and the issue bodies were unchanged | none |
| 5 | Moved repository `verified_move` with expected and observed ID 1490877466; peer `unchanged` | `repositories-after-move.json` |
| 7 | Plan compiled at the canonical home; batch is canonical #3 and #5; destination `verified`, `launch_authorized` false | `candidate.json`, `candidate-evaluation.json`, `destination.json` |
| 8 | Graph `equivalent`, no changed field, equal graph digests; `destination_preflight.verdict` `unverified` | `comparison.json` |
| 9 | The two bundles and the two evaluation records replay with exit 0 and the recorded batches | the test named above |

*Table 2. The successful path.*

The comparison's own `destination_preflight` stays `unverified` with the reason `remaining_live_preflight_not_observed`, even when step 7 verified the destination in the same run. Read the destination verdict from the `taskalisk.repository_alias_destination` result of step 7. That result is the fresh read-only preflight this rehearsal ran at the destination: it read the repository identity, the actor, the effect scope and the rules on `main`, and wrote nothing. The executor's own preflight before a launch (`taskalisk execute`) did not run, because nothing was launched.

To check that no body was edited, record the edit count of every issue before step 4 and require the same count for each issue after the move, and again after a rollback. Record the counts of every repository the graph reaches, not only the moved one. Query the moved repository under `$historical` before the move and under `$canonical` after it. For one repository, with `$owner` and `$name` set to its owner and name, this command prints one line per issue, its number and its edit count. `--paginate` follows `endCursor` until `hasNextPage` is false, so a backlog of more than 100 issues is read in full. Pass both variables with `-f`, which sends them as strings: `-F` converts a value that looks like a number, so a repository whose name is all digits would be sent as a number and refused.

```sh
gh api graphql --paginate -f owner="$owner" -f name="$name" -f query='
query($owner: String!, $name: String!, $endCursor: String) {
  repository(owner: $owner, name: $name) {
    issues(first: 100, after: $endCursor) {
      pageInfo { hasNextPage endCursor }
      nodes { number userContentEdits(first: 1) { totalCount } }
    }
  }
}' --jq '.data.repository.issues.nodes[] | "\(.number) \(.userContentEdits.totalCount)"' > "edit-counts-$owner-$name-before.txt"
```

Require the command to exit 0, and require the file to hold one line per issue: as many lines as the repository has issues, with no number repeated. A failed page can leave a short file that still looks valid, so never compare a file from a run that did not exit 0. The owner is in the file name because a transfer changes it.

Run it again after the move and after any rollback, with `after` or `rollback` in place of `before` in the file name, and require each file to equal its `before` file. For the moved repository, the `after` file is named under `$canonical` and is compared with the `before` file named under `$historical`; after a rollback, the `rollback` file is named under `$historical` again. An issue edited before the move keeps its earlier count, so the rule is an equal count, not zero. An issue filed or deleted between the runs adds or removes a line, so the files differ although no body was edited: account for each such line before treating a difference as an edit. The rehearsal ran the query once, after the rollback, on issues created minutes earlier, and every count was zero, which shows no edit since creation.

A replay prints a different `artifact_hash` from its live run. A capture records no issue title or URL, so the replayed result document differs in those fields. `--from-record` is the check that a capture reproduces its recorded result.

## Refusals and recoveries

Each refusal below was provoked on purpose after the move, and exits 2. [`refusals.jsonl`](../../../tests/fixtures/live/move-rehearsal/refusals.jsonl) retains the error results.

| Attempt | Refusal | Recovery |
| --- | --- | --- |
| A plain `plan --repo .`, with no settings file | `frontmatter.invalid` for the container and the three open issues of the moved repository (".id is not the address of the issue that holds the document") and `graph.unresolved_prerequisites` | Plan with approved alias settings (steps 6 and 7) |
| The retained step 2 settings, `settings-baseline.json`, unchanged (it differs from the candidate as step 6 describes) | `repository_alias.refused`, `ordering_unverified` for the historical name | Approve the alias (step 6) |
| The candidate settings with `read_scope.repositories` holding only the peer repository, so the destination is missing | `repository_alias.refused`, `destination_outside_scope`; the remedy names the member to add | Add the canonical repository to `parameters.read_scope.repositories` |
| The candidate settings with an empty `effect_scope`, in a destination check | The plan compiles, then `repository_alias.destination_refused`, `outside_effect_scope` | Add the canonical repository to `effect_scope.repositories` |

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

The equal capture digest held because no issue changed between the baseline and the rollback, which were about three minutes apart. After any issue activity the digests differ, and the criterion is the comparison alone: both projections `complete` and the graph `equivalent`, or a difference that the activity explains.

A rollback is available only while nothing else has taken the historical name. If the name is reused, follow [Validate retirement of a repository alias](retiring-repository-aliases.md).

## What the rehearsal did not cover

- **Resuming dispatch.** No dispatch, launch or resume happened at the destination. The rehearsal ended at a verified, paused destination.
- **Claims.** No claim existed, so draining and settling a real claim across a move was not exercised.
- **Trust across the move.** GitHub reported the author of every issue as `OWNER` before the move and as `MEMBER` on the five moved issues afterwards, because an organization owns the destination. The one author was on the settings' trust list and no body had an editor. An author outside the trust list and an edited body were not exercised.
- **Pull requests.** The scratch repository had no open pull request, no linked pull request and no check run. Whether a pull request body that says `Closes` with the historical address still closes its issue after a move is not verified.
- **Organization settings.** No workflow ran in the destination. The effect of the organization's Actions policy and its web commit signoff requirement on a release workflow is not verified.
- **Review tooling.** No review bot or merge gate ran against the moved repository.
- **Name reuse.** Nothing took the historical name. The alias retirement fixtures cover reuse offline.
- **Scale.** The graph had seven issues in two repositories. A production backlog has hundreds of issues and references to more repositories, each of which must be enrolled or left intentionally unenrolled.
- **Frontmatter rewrite.** No issue body was rewritten to the canonical name. flyingrobots/taskalisk#214 sets the order that step must follow, and step 10 runs its offline preflight before the first write; the preflight has not been run before a real rewrite.
- **Claims that rest on this record alone.** The fixtures retain results, not exit statuses, so every exit status of a live run named on this page rests on the record; the offline test checks the exit status of each replay and comparison itself. These also rest on the record: that `destination.json` and `candidate.json` came from one run; that `rollback.json` came from a separate run after the rollback (its bytes equal `baseline.json`, so the file itself cannot show which run made it); that no issue body was edited (the edit counts were read live and are not retained; each capture keeps only an empty `editors` list per issue); the unplanned refusal and its fix; the binary commit; the transfer time; and that the ruleset was unchanged by the move. The two settings variants of Table 3 rows 3 and 4 are not retained; each row says how it differs from the candidate settings. Row 1 used no settings file and row 2 used the retained `settings-baseline.json`. That the refusal after the rollback used `settings-candidate.json` also rests on this record.
