# Task claim evidence

The Rust claim authority interface records why a claim attempt received its outcome. It preserves the request, relevant authority observations, any mutation reply, and the resulting receipt in a `taskalisk.claim-evidence/1` record. The executor’s rollout gates control when a store may accept live claims. [ADR 0015](../../decisions/0015-task-claiming.md)

## Identity and admission

Each request names its task, deployment scope, and store. The same-host key uses the verified canonical address as `task/owner/repo#N`. The coordinated GitHub.com key uses the stable numeric issue ID and records the last verified address for display. The operation ID identifies the logical request, and the attempt ID identifies the exact transition submitted to the authority.

The authority observes a claim at its own clock time and supplies a digest of the predecessor when one exists. The store adapter must enforce that predecessor at the mutation, including authoritative absence when no predecessor exists. Acquire and renew require current task eligibility. At write admission, the authority verifies that renewal or release still names the current acquisition and that its deadline is strictly later than fresh authority time, even if the predecessor is unchanged. Expiry opens recovery under the rollout policy. A `recover` operation clears the named acquisition only when it is current and its deadline is at or before fresh authority time; a live lease is `held`. Like a release, it needs no eligibility, and a confirmed recovery is `released`. The [multi-host coordinator](../claims/coordinator.md) submits it only after positive shutdown or isolation evidence and resolved effects. An expiry refusal is definitive only once the authority establishes that the requested transition did not apply and cannot still land.

A mismatched task, store, scope, or acquisition refuses the attempt before mutation. For a coordinated task, the stable issue key identifies the task and a changed canonical address independently refuses admission. Reconcile repository moves and aliases before resubmitting work.

## Receipts and offline replay

The receipt distinguishes observation, contention, confirmed actions, ineligibility, an unavailable authority, expired or superseded acquisitions, and an unconfirmed mutation. A lost or uncorrelated reply stays unconfirmed. The authority binds each attempt to its original transition, including its predecessor. Reconciliation queries that binding without writing. An absent lookup leaves the attempt pending until the authority can establish the outcome or establish that the write cannot land. A refused foreign observation records the mismatch without copying the foreign lease.

The Rust `replay` function recomputes and checks the receipt using the retained record alone. The record uses public identifiers, enumerated reasons and authority timestamps. Acquisition IDs are fingerprints derived from private backend handles. The authority adapter keeps those handles separate from receipts. Consumers can validate the record structure against the schema and use replay to check the decision. [Claim evidence schema](task-claim-evidence.schema.json)


The receipt reports `observed_at` in milliseconds on the authority’s clock. It records the original observation time, including after reconciliation. It supplies no common epoch across authorities. `expires_at` reports the deadline of the granted acquisition after a grant or renewal, or the observed lease deadline when the receipt refers to an existing acquisition. A released acquisition can therefore still have a recorded deadline.

Offline replay verifies a historical explanation. Launch requires fresh eligibility, the current task and resource grants, and the executor’s live admission checks. [ADR 0015](../../decisions/0015-task-claiming.md)

On one host, the task and resource grants come from one Git Locks reservation. [Same-host task reservations](../claims/README.md) describes that adapter and links the evidence for the same-host rollout gate's one-owner, sibling and atomic-resource cases. Across hosts, the [coordinated claim journal](../claims/journal.md) keeps claims on signed, fast-forward-only Git refs and links the evidence for its race, refusal and lost-reply cases.
