# Issue-dag/3 conformance cases

This corpus is evidence for [issue-dag/3](../formats/issue-dag-3.md) and [issue-dag-planning/3](../profiles/issue-dag-planning-3.md). It uses the case layout and digest encoding of the [version-two corpus](../corpus/README.md), with the rules below. Keep the two corpus roots separate so a version-two reader can run its original fixtures.

**C3C1.** Cases in this corpus are normative and do not use the historical Python comparison in CC4. In a document case, the decoded record follows M6. Consequently an absent deferral omits the member. An absent inherited field still uses its version-two representation.

**C3C2.** Calculate the digest under CD1 relative to this directory. Store it in this directory's DIGEST file. The version-two digest remains scoped to its own corpus root.
