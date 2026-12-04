# Validate retirement of a repository alias

A repository name can be assigned to a different GitHub repository after a move. A historical reference such as `old/widgets#17` may then point to unrelated work with the same issue number. Verify continuity with the provider instance, numeric repository ID and issue number. [ADR 0016](../../adr/0016-transparent-repository-moves.md)

This investigation uses a retained fixture to compare the graph before retirement, after reuse and after correcting the historical references. The operator holds dispatch for the affected scope while the comparison is unresolved.
