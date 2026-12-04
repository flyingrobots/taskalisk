# Repository move comparison

A repository move comparison receipt records whether two retained Taskalisk evaluations represent the same work graph. An operator can use it to check a rehearsal or cutover under [ADR 0016](../../adr/0016-transparent-repository-moves.md).

The comparison replays each capture with its recorded profile. It correlates enrolled issues by GitHub repository ID and issue number. It compares task and container membership, typed edges, cycle findings, readiness, rank, and batch order. Both evaluations use the alias-capable profile and preserve the verified baseline ordering names.

The receipt records the capture digests, alias approvals, and the result of each comparison. Destination preflight has its own verdict and evidence. Revoking effect scope can stop preflight while the graph stays equivalent. A comparison cannot authorize dispatch.
