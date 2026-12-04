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
