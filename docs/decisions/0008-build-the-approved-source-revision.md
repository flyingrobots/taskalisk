# 0008. Build the approved source revision in CI

Status: DECIDED — APPROVE A: build the approved immutable Rust revision with locked dependencies and a controlled cache. Recorded on 2026-11-28 by the lead assistant under delegated design authority. Repository integration and implementation remain open. This uses the ADR number already reserved in the supplied ledger. Ratified by the owner on 2026-11-28: asked "Do you ratify the eight rulings as yours, including the amendment to 0007?", the owner answered "yes".

## Ruling and rationale

This follows ADR 0001's source-build policy and Python freeze. A release pipeline is not a prerequisite to this feature. The approved source identity must actually identify the executable used by the publisher. The exact policy and its failure boundaries are in the [adopted rulings](decision-rulings.md). Request decision 5 is settled by option A with the clarifications in that record.

Record the actual build identity and executable digest; a cache key is not provenance and a source pin is not binary reproducibility.

The strongest alternatives were retained through review and rejected for these reasons: Waiting for release binaries adds a dependency that does not currently supply the feature. Extending Python violates the accepted freeze. A moving branch or tag does not identify an immutable execution revision. Committing a binary to each consumer creates an artifact-distribution obligation without the corresponding provenance process.

## Authority and reviewed evidence

James requested that the supplied ledger be filled and the decisions made. The supplied ledger, section 3, delegates its eight noncritical choices to the author after counsel, subject to owner override. These rulings are by the lead assistant exercising that delegation; they are not invented quotations or personal approvals by James. Original evidence is packet `P514d27359e40`, with file SHA-256 values preserved in the [evidence manifest](council/evidence-manifest.json). The revised proposal reviewed by all three independent same-model counsel agents has SHA-256 `20ad1129b53608b3580992ffb684d11c34f472b2679040889630b55726d2d76c`.

Round 2 raised concrete scope and evidence defects. Round 3 approved the narrowed choices; final wording incorporates only the reviewed clarifications about identity, version-transition precedence, missing guard evidence and visible comments spanning runs. The [ledger](decisions-ledger.md) records each disposition. No approval here is a runtime test result, external mutation or newly observed personal approval by James.

## Required actions and reconsideration

The implementation/integration actions are A-02 in the ledger. Each has an owner, observable acceptance criteria and an OPEN status until evidence is recorded. These actions implement a settled design; none is represented as already complete.

Reconsideration condition: Reconsider when a verified release distribution path exists or measured build cost materially impedes adoption.

## Original argument submitted to counsel

The following argument is retained from revision 3 of the original request. Its historical claims and recommendations describe the submitted state; the ruling above and the pinned supplement govern current conclusions. It preserves the options, benefits, costs and trade-offs without implying that every reported source fact was independently rechecked.

This decision asks how the workflow gets a Taskalisk binary. The recommendation is unchanged: build the pinned revision from source, with a cache. All three advisors agree.

### Background

Release binaries are out of scope for the cutover issue #32, and the Python compiler is frozen by decision 0001. The view writer can only live in the Rust binary, which has no release artifact.

### Options

| Option | Pros | Cons | Trade-off |
| --- | --- | --- | --- |
| A. Build the pinned revision from source, with locked dependencies and a cache | No release process is needed. The source is identifiable and auditable. | A cache miss costs a full build. The build time is UNVERIFIED. | Independence now, against build time. |
| B. Wait for release binaries | A download with a checksum. | The feature waits for a release process that is not designed. | A cleaner install later, against delay now. |
| C. Use the Python compiler | Exists today. | It cannot gain the writer. | Not a path to the feature. |

_Table 7.1. Three sources for the sync tool. Option A is the only one that needs nothing new before work starts._

Revision 1 called the pinned build reproducible. That was more than a pinned commit proves. It makes the source identifiable and auditable; it does not prove bit-for-bit identical output across build environments. The workflow must build the approved revision, never the triggering pull request's code.

### Recommendation

If this were my project, I would choose option A, record the source commit, and file release binaries as a separate issue.

### Alternatives considered

- **Commit a built binary to each repository.** Rejected. A binary in version control is harder to audit than pinned source.
- **Install from a branch.** Rejected. A branch moves.

Decision 5 is low-risk, and nothing waits on it except the workflow itself.
