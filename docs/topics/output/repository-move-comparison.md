# Repository move comparison

A repository move comparison receipt records whether two retained Taskalisk evaluations represent the same work graph. An operator can use it to check a rehearsal or cutover under [ADR 0016](../../adr/0016-transparent-repository-moves.md).

The comparison replays each capture with its recorded profile. It correlates enrolled issues by GitHub repository ID and issue number. It compares task and container membership, typed edges, cycle findings, readiness, rank, and batch order. Both evaluations use the alias-capable profile and preserve the verified baseline ordering names.

The receipt records the capture digests, alias approvals, and the result of each comparison. Destination preflight has its own verdict and evidence. Revoking effect scope can stop preflight while the graph stays equivalent. A comparison cannot authorize dispatch.

```sh
taskalisk compare-repo-moves --baseline before.json --candidate after.json
```

Pass two alias observation bundles, two retained evaluation records, or one of each. A record must first reproduce its recorded result. Every compared issue and the canonical home require verified repository enrollment on their respective sides. The receipt identifies the exact input bytes and the canonical capture separately, so a record and the bundle it retains share a capture digest.

Exit 0 means Taskalisk produced a receipt. Read the graph and destination verdicts before using the result. A valid receipt can report a graph difference, incomplete graph evidence or an execution scope refusal.

The graph verdict is `equivalent`, `different`, or `unverifiable`. The graph digests cover the identity-mapped comparison fields and compare meter claims by their effective totals. An invalid or incomplete evaluation yields a partial digest and an unverifiable verdict. An invalid evaluation retains known declared relationships, errors and unresolved prerequisites in its diagnostics. An identity remains explicitly unverified when its repository could not be enrolled. An incomplete evaluation retains the recorded reason and any lookup cause. If a required observation was unavailable, capture a new bundle after the read succeeds.

Pass `--execution-scope FILE` to check a separate JSON object with `owners` and `repositories` arrays. If an enrolled candidate repository is outside this scope, the receipt records a preflight refusal and the excluded repositories. Otherwise the preflight verdict remains `unverified` until live destination checks run. An unreadable or invalid scope file also leaves the preflight verdict unverified, with a reason. These outcomes leave the graph verdict and digests available.

The [JSON Schema](../../../skills/taskalisk/schemas/taskalisk.repository_move_comparison.schema.json) defines the receipt. Use `compare-repo-moves --schema` to inspect the schema from the CLI.

## Before a frontmatter rewrite

A comparison needs a baseline captured before the frontmatter rewrite. Run the preflight before the first issue write:

```sh
taskalisk compare-repo-moves --rewrite-preflight --baseline FILE --alias-settings FILE
```

`--baseline` takes the alias-intact baseline: an alias capture or evaluation record taken after the move, under settings that approve the alias, while the issues still name the moved repository by its historical name. In the [rehearsal procedure](repository-move-rehearsal.md) this is the capture of step 7. `--alias-settings` takes the operator settings the rewritten graph will be planned with. The preflight takes no `--candidate` and no `--execution-scope`, and `--alias-settings` is accepted only with `--rewrite-preflight`. It reads only the two files.

It refuses unless all of the following hold:

1. **The baseline is alias-intact.** It replays, it approves at least one alias, and it approves each alias the planned settings approve, with the same historical name, canonical name and ID. Otherwise `repository_move.baseline_not_alias_intact` with reason `no_approved_alias`. For each approved alias, at least one authored frontmatter reference (`.id`, `.blocked_by` or `.children`) names the historical repository (else `no_historical_reference`) and none names the canonical one (else `references_already_canonical`; a partial rewrite counts).
2. **Every reached repository is enrolled on both sides.** A reached repository is one that the baseline's plan reaches: the home, the roots, each node, container member, edge end and authored reference, by its canonical name. Moved or not, the baseline must hold its repository ID, and the planned settings must hold the same ID as an enrolment or an approved alias's canonical name, an `ordering` entry for that ID that anchors it under the same baseline name as the baseline does, and the `historical_ids` entry that ordering names. Each gap is reported in one `repository_move.enrolment_missing`, which names the repository, the side and the missing members. An entry with another ID, or an ordering entry with another anchor, counts as missing: another anchor breaks rank ties by another name, so the comparison would report the rank different.
3. **The comparison could use the evidence.** The baseline's plan compiles with a rank and a batch, and the planned settings verify against the baseline's recorded repository bindings as a live alias plan would. Otherwise `repository_move.rewrite_preflight_refused` with reason `baseline_incomplete` or `settings_refused`.
4. **The planned settings plan the same graph.** The home they resolve to is the baseline's canonical home (else reason `settings_home_differs`), and their roots, each respelt through the approvals with its canonical name, are the baseline's canonical roots (else `settings_roots_differ`). Respelling the home or a root from the historical to the canonical name passes; another home, or an added, removed or changed root, refuses, because the rewritten capture could then reach a repository this preflight never checked.

The `taskalisk.repository_rewrite_preflight` result records the baseline's digests, the settings file's SHA-256, each moved repository with its count of historical and canonical references, and each reached repository with its ID. The [JSON Schema](../../../skills/taskalisk/schemas/taskalisk.repository_rewrite_preflight.schema.json) defines it.

A ready result means the planned captures meet what the comparison checks before it compares. The preflight cannot prove from the file alone that the baseline is the capture of step 7 of the rehearsal procedure: it checks what the capture records, an approved alias verified against the bindings it observed and frontmatter in the historical spelling, not when or by which run it was taken. It does not show that the rewritten graph will be equivalent, and it authorizes no write by itself: the rewrite still needs its own approval. After the rewrite, capture the graph under the planned settings and compare it with the baseline as above.
