# Task claim evidence

The Rust claim authority interface records why a claim attempt received its outcome. It preserves the request, relevant authority observations, any mutation reply, and the resulting receipt in a `taskalisk.claim-evidence/1` record. The executor’s rollout gates control when a store may accept live claims. [ADR 0015](../../decisions/0015-task-claiming.md)

## Identity and admission

Each request names its task, deployment scope, and store. The same-host key uses the verified canonical address as `task/owner/repo#N`. The coordinated GitHub.com key uses the stable numeric issue ID and records the last verified address for display. The operation ID identifies the logical request, and the attempt ID identifies the exact transition submitted to the authority.

The authority observes a claim at its own clock time and supplies a digest of the predecessor when one exists. The store adapter must enforce that predecessor at the mutation, including authoritative absence when no predecessor exists. Acquire and renew require current task eligibility. Release requires the exact unexpired acquisition. An expired lease needs recovery under the rollout policy before a successor may proceed.

A mismatched task, store, scope, or acquisition refuses the attempt before mutation. Claim admission remains tied to the observed task and the selected authority.

## Receipts and offline replay

The receipt distinguishes observation, contention, confirmed actions, ineligibility, an unavailable authority, expired or superseded acquisitions, and an unconfirmed mutation. A lost reply stays unconfirmed until the exact attempt is reconciled. A refused foreign observation records the mismatch without copying the foreign lease.

The Rust `replay` function recomputes and checks the receipt using the retained record alone. The record uses public identifiers, enumerated reasons and authority timestamps. The authority adapter supplies those identifiers separately from credentials and storage paths.
