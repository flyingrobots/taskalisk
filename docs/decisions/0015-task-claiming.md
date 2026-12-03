# ADR · Taskalisk task claiming

**Status** — Accepted by the Taskalisk maintainer\
**Ruling** — ENHANCE RFC 0007\
**Date** — 2026-12-03\
**Related** — Taskalisk #9, #10, #15, #187

## Decision

Ship same-host claiming first and make the coordinated multi-host pilot the next rollout gate. Use Git fetch and ordinary guarded push for a shared claim journal. Give each deployment scope one active coordinator across all its worker hosts. The coordinator validates transitions, supplies authority time, and mediates publication. Git serializes ref updates.

## MUST

| Decision | Rule |
| --- | --- |
| D1 · Deployment | Use one shared Git Locks store per single-host scope. For multi-host, use one coordinator, supervised executors on each worker host, and a dedicated remote repository with a protected claim ref per task. Pause admission on authority failure. Disable automatic coordinator failover in the pilot. |
| D2 · Identity | Keep `task/owner/repo#N` locally. Use verified provider instance and stable issue ID across hosts, with full key and last verified display reference in each record. Refuse transfers and unresolved aliases. Reconcile reference keys to stable IDs before migration. |
| D3 · Eligibility | Require fresh trusted start or stalled-resume selection and a canonical open issue before acquisition and again afterward. An explicit issue ID filters the selection. Recheck before launch if setup intervenes. C9 approval must match the current body digest. Resume requires a trusted open unparked draft and approved branch, with applicable C10 checks before checkout. During execution check phase-specific eligibility, including open issue, current approval and the expected draft once created. Poll every 15 seconds with a 5-second read deadline and check again before each forge mutation. Stop admitting effects and initiate shutdown on loss of eligibility or unavailable evidence. A human close can race an already-submitted write, so reconcile that write before handoff. |
| D4 · Resources | Atomically acquire task and resources when they share a transactional authority. Otherwise stage the task claim, then reserve all holds and meters in one atomic operation at a single resource authority. Launch only after both grants and fresh eligibility are confirmed. On failure reconcile ambiguity and unwind exact IDs. Refuse resource sets split across authorities. Shared prerequisites never acquire claims. |
| D5 · Git protocol | Protect ref creation and advancement for the coordinator alone. Create claims with unique root commits and append single-parent transitions with unique IDs. Forbid merge commits, rewrites and deletion. Require coordinator-signed journal commits. Verify trusted signing key, full task key, schema and legal transitions on recovery. Preserve applicable C10 task-branch provenance, including the ledger and signatures if Stage 2 is adopted. |
| D6 · Time and recovery | Use coordinator time for journal expiry and monotonic executor watchdogs. Pilot defaults are a 60-second lease, renewal every 15 seconds, and a 10-second stop margin. Derive a conservative local deadline from request start and confirmed lease duration. On failed renewal or lost ownership, block new effects and terminate the supervised run tree. Expiry opens recovery. Require positive evidence of shutdown or enforced isolation and resolved outstanding effects before granting a successor. Apply the same recovery rule after coordinator restart. |
| D7 · Publication | Amend C14 for enabled scopes. Keep protected write credentials with the trusted publisher. Gate worktree creation and launch in the host executor at the point of effect. Serialize claim transfer against publication admission per task. Durably record effect intent before dispatch and disposition before clearing its barrier. Hold the task if a provider operation may still land. |
| D8 · Interrupted setup | Preserve worktree-only and pushed-branch-without-draft artifacts for operator reconciliation. Resume a trusted stalled draft through fresh admission after prior effects are resolved. Parked drafts stay excluded. |
| D9 · Authorization | Authenticate worker hosts and bind effects to acquisition IDs. Separate worker requests, inspection, and operator recovery and migration roles. Retain attributable, versioned history during the pilot. Freeze, drain, reconcile, verify routing, and switch the entire scope during migration. |
| D10 · Contracts | Claims are live execution operations. Plans and replay report observations. Version any public CLI contract. Record task, store, attempt, acquisition, operation, observation time, expiry, outcome and reason. Redact secrets and private paths. Distinguish ineligible, contended, unavailable, unconfirmed, superseded or expired, and acquired. |

### Multi-host write path

1. The coordinator fetches the task ref, verifies the observed predecessor, and constructs a legal transition. It pushes the exact commit as an ordinary fast-forward. After definite contention it fetches again and reevaluates.
2. If a reply is lost, reconcile the exact commit and current tip. Retry that commit only while the original transition remains valid. An absent attempt after a read is still ambiguous. Wait for authoritative completion or exclusion, such as a different direct successor occupying the predecessor under protected fast-forward rules.
3. Before protected setup, launch or publication, verify the exact acquisition and deadline at the enforcement point. Persist and track any submitted effect through completion. On shutdown, release only the matching acquisition after cleanup. Hold successor launch while shutdown or a prior effect is unresolved.

### Rollout gates

| Gate | Required evidence |
| --- | --- |
| Same-host | Run two real worker processes against one Git Locks store. Prove one launch under contention, parallel siblings, atomic resources and cleanup after a lost reply, zero claims for off-list issues, close during acquisition and execution, stale setup rejection, renewal loss, preserved pre-draft artifacts, trusted resume, and offline replay. Confirm issue reads in a test repository. |
| Multi-host staging | Use two worker hosts and independent clones on the selected remote. Race first creation and existing-tip updates. Verify protected namespace enforcement, rejection of malformed or illegal transitions, and fail-closed signature checks. Exercise delayed writes, partition, stale launch, restart during publication, and staged resource rollback with lost acknowledgements. Verify final state across both authorities. |
| Multi-host pilot | Migrate one real scope after staging passes. Show contention and operator recovery end to end. Measure claim latency, contention, refusal reasons, renewal margins and recovery time before broader rollout. |

## SHOULD

- Expose read-only claim inspection with the owner, phase, expiry and the exact reason for any hold.
- Use provider operation identifiers for reconciliation wherever available.
- Tune the pilot lease and polling defaults against observed forge limits and tail latency.

## COULD

- Add automatic takeover once every protected effect has a proven fence or an equivalent recovery guarantee.
- Evaluate a native Git Locks remote transaction if staged resource reservations become costly.

## DONT

- Treat a successful push, a draft, an assignment or a cached plan as launch authority.
- Blindly rebase a claim attempt, force a ref update, or infer a timed-out write’s outcome from an empty lookup.
- Mix local and remote authority for the same task.

## SENSEI WISDOM™

Git can tell you who won the ref update. The executor still has to enforce who can act on that win. The test that matters pauses the old worker after its last check and then gives it a chance to act.
