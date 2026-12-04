# Repository move comparison

A repository move comparison receipt records whether two retained Taskalisk evaluations represent the same work graph. An operator can use it to check a rehearsal or cutover under [ADR 0016](../../adr/0016-transparent-repository-moves.md).

The comparison replays each capture with its recorded profile. It correlates enrolled issues by GitHub repository ID and issue number. It compares task and container membership, typed edges, cycle findings, readiness, rank, and batch order. Both evaluations use the alias-capable profile and preserve the verified baseline ordering names.

The receipt records the capture digests, alias approvals, and the result of each comparison. Destination preflight has its own verdict and evidence. Revoking effect scope can stop preflight while the graph stays equivalent. A comparison cannot authorize dispatch.

```sh
taskalisk compare-repo-moves --baseline before.json --candidate after.json
```

Pass two alias observation bundles, two retained evaluation records, or one of each. A record must first reproduce its recorded result. Every compared issue and the canonical home require verified repository enrollment on their respective sides. The receipt identifies the exact input bytes and the canonical capture separately, so a record and the bundle it retains share a capture digest.

The graph verdict is `equivalent`, `different`, or `unverifiable`. The graph digests cover the identity-mapped comparison fields. A cycle can make the graph unverifiable while the receipt still identifies the affected issues by stable identity.

Pass `--execution-scope FILE` to check a separate JSON object with `owners` and `repositories` arrays. If an enrolled candidate repository is outside this scope, the receipt records a preflight refusal and the excluded repositories. Otherwise the preflight verdict remains `unverified` until live destination checks run. Scope changes leave graph digests unchanged.

The [JSON Schema](../../../skills/taskalisk/schemas/taskalisk.repository_move_comparison.schema.json) defines the receipt. Use `compare-repo-moves --schema` to inspect the schema from the CLI.
