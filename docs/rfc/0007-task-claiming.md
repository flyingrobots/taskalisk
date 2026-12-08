---
title: Taskalisk task claiming
summary: Admit one worker per eligible open issue and preserve ownership through execution and recovery.
type: proposal
status: draft
visibility: public
created: 2026-12-03
related:
  - flyingrobots/taskalisk#9
  - flyingrobots/taskalisk#10
  - flyingrobots/taskalisk#15
  - flyingrobots/taskalisk#187
---

# RFC 0007 · Task claiming

## Summary

[ADR 0015](../decisions/0015-task-claiming.md) records the accepted decision. The RFC retains the design alternatives and verification proposals that led to it.

Taskalisk should let multiple workers use the same backlog without starting the same task twice. A worker may claim only an issue that Taskalisk currently selects for its requested operation and that the issue source confirms is open. Each claim grants one worker an exclusive, renewable lease for one task. The dependency graph continues to determine readiness, so two ready tasks with a common prerequisite can run in parallel.

Start with one Git Locks store shared by all workers on a machine. For multiple machines, this RFC recommends testing a shared Git remote with one fast-forward claim branch per task and a trusted executor that controls publication. The accepted ADR sets a same-host first release and defines recovery evidence for the pilot.

## Design proposal

The issue source decides whether a task is open. Taskalisk decides whether it is eligible to start or resume. The claim store decides which worker has the lease. A plan, an open draft, a GitHub assignment, and a milestone each supply information without granting a lease.

```mermaid
flowchart LR
    issue["Canonical issue and current state"] --> eligibility["Taskalisk checks eligibility"]
    plan["DAG, body approval and PR evidence"] --> eligibility
    eligibility --> acquire["Claim store selects one worker"]
    acquire --> recheck["Taskalisk rechecks eligibility"]
    recheck --> execute["Executor starts the worker"]
    holds["Declared shared resources"] --> execute
```

_Figure 1. Dispatch requires a current eligibility decision, an acquired task lease, and the resources the run needs._

### Start, resume and loss of eligibility

Start requires the final dispatch selection from a fresh, trusted preflight, including dependency readiness and approval bound to the current issue body digest under C9. A user-supplied issue ID asks Taskalisk to check that issue. Resume uses the stalled-task selection and requires the canonical open issue, current C9 body approval, and a trusted, still-open draft on the approved task branch. Before checkout, verify the applicable C10 stage in full. Stage 1 checks the root commit's task identity and approved body digest. Stage 2, if adopted, also checks the approval ledger and required commit signatures. Both operations refuse a closed, missing, transferred, unreadable, or otherwise ineligible issue before a claim attempt. A reopened issue can qualify through fresh selection and approval. Current issue state, rather than an old plan or an existing draft, governs admission. [Start lifecycle](https://github.com/flyingrobots/taskalisk/issues/10) · [Resume lifecycle](https://github.com/flyingrobots/taskalisk/issues/15)

```mermaid
sequenceDiagram
    participant A as Worker A
    participant B as Worker B
    participant E as Taskalisk admission
    participant S as Claim store
    A->>E: Request selected open task
    B->>E: Request the same task
    E->>S: Attempt claim for A
    E->>S: Attempt claim for B
    S-->>E: A acquired, B refused
    E-->>B: Skip this task
    E->>E: Read issue and eligibility again
    alt Still eligible
        E-->>A: Launch after resource admission
    else Closed, ineligible or unavailable
        E->>S: Release A's acquisition
        E-->>A: Stop before launch
    end
```

_Figure 2. If two workers choose one task, the claim store admits one owner. The winner checks eligibility again before any worktree creation or GitHub write._

The issue source and claim store are independent. An issue can close during acquisition, leaving a short-lived reservation that the executor must release. An issue can also close after the post-claim observation. Recheck before launch and before externally visible work, and use periodic checks during long runs. Stop new effects and end the run when the issue is no longer eligible for the current phase or its state cannot be established. For example, the executor's own approved draft changes start-phase eligibility to the in-progress phase. ADR 0015 D3 sets the recheck cadence and requires reconciliation when a human close races an already-submitted write.

### What the task lease covers

Keep one exclusive claim per canonical task across start, resume and retry. Give each acquisition a fresh identity, distinct from the worker identity. The lease covers setup, work, permitted publication and cleanup. The trusted launcher must enforce the active acquisition and deadline for every new protected setup operation and for launch. Loss of the acquisition prevents new effects by the former owner. A paused process cannot authorize work with an earlier check. If already-submitted effects cannot be fenced, recovery must confirm shutdown and reconcile their outcomes before a successor may take ownership. Release compares the acquisition identity so delayed cleanup cannot release a successor's lease. The executor stops the whole worker process group if renewal fails or ownership cannot be confirmed. A worker that recovers connectivity must go through admission again.

Task claims never walk the dependency tree. A task's declared `.holds` are exclusive resources such as a shared device or checkout. Its `.meters` reserve capacity such as Docker worker slots. A short build can claim what it needs for the build alone. Reserve all required resources atomically. Put the task claim and the resource set in the same transaction when they share a store. Across authorities, the executor can stage a task claim and a single atomic reservation for the complete resource set, but must unwind both on failure and refuse to run until both are confirmed. If the resource set itself spans multiple stores, defer admission until those resources can be acquired atomically. [Taskalisk resource model](../frontmatter-model.md#resources)

### Readiness and run phases

A ready task has satisfied its causal prerequisites. A ready task is admissible under the current resource inventory when all required capacity fits. Capacity can change during a race, so the reservation is the authority for running. Development and verification can have different capacity requirements. An independent task may be ready to edit while a Docker verification slot is busy.

This RFC covers acquiring the task lease and the required resources at admission. Phase-specific budgets, critical-path prioritization, and suspension are follow-up scheduling design. A suspended run would give up its execution resources while waiting and reacquire the complete set on resume. The follow-up must decide how Taskalisk retains ownership or hands it off during that wait, as well as what evidence allows a run to resume. Settlement describes accepted completion or accepted cancellation and remains a separate decision from release of execution slots. [Completion evidence proposal](0002-completion-evidence.md)

### Releasing and recovering work

A lease is live while its acquisition remains current and within its deadline. Normal completion releases the lease after protected work and cleanup end. A crash can leave a draft, branch or worktree behind. The planned resume path preserves a trusted stalled draft and uses its approved branch. If a crash leaves a worktree or pushed branch before draft creation, preserve it and hold the task for reconciliation. An intentionally parked draft stays parked. An ADR may later authorize a narrower automatic recovery path for work with verified provenance. An open draft with no live lease is evidence for stalled-work evaluation. A failed or ambiguous lookup belongs in a separate unavailable state and must not be reported as an absent lease.

```mermaid
stateDiagram-v2
    [*] --> Unclaimed
    Unclaimed --> Reserved: Claim confirmed
    Reserved --> Running: Eligibility and resources confirmed
    Reserved --> Unclaimed: Cancel and release
    Reserved --> Recovery: Lease lost during setup
    Running --> Unclaimed: Stop and release
    Running --> Recovery: Lease lost or worker crashed
    Recovery --> Unclaimed: Prior writer fenced or confirmed stopped
```

_Figure 3. Expiry triggers recovery. A successor can do protected work only after the previous writer is fenced from those effects or confirmed stopped._

A fence is an enforcement point that rejects effects from a stale acquisition. The executor should keep publication credentials out of workers and require them to publish through a trusted host or coordinator. Serialize ownership transitions and publication admission there. Until an already-submitted write has a known outcome, hold the task for reconciliation before a successor can publish. A lease read immediately before a direct Git or GitHub write still leaves a race, including with an earlier operation that was sent but has not returned. Where the backend or resource cannot enforce a fence, require verified shutdown or operator recovery before handoff. ADR 0015 D7 chooses mediated publication for enabled scopes. C14 records the governing credential and push contract. [Existing authority policy](../threat-model.md#c14-small-authority-for-agents--policy)

## Technical design

Expose the claim store to the executor as an interface for observing, acquiring, renewing and releasing task leases. Every operation uses a canonical task key and an explicit store identity. Acquire carries a unique attempt ID so a lost response can be reconciled. Renew and release require the acquisition identity. Record the operation, task, authority, acquisition, observation time, expiry, outcome, and the evidence needed to explain the decision. Keep tokens and private paths out of receipts. Plan and replay may report captured observations. Only a live admission operation can grant ownership. [Claim authority and retained evidence](../topics/output/task-claim-evidence.md)

### Identity, freshness and failures

Keep `owner/repo#N` as the display reference and the local key planned in #10 under `task/`. Verify that the issue source returns that canonical issue without a transfer. For cross-host operation, prefer a provider namespace and stable issue identifier if the provider can verify it. Retain the last verified issue reference for display. If a rename or transfer could leave two live keys referring to the same issue, block admission until the prior key has been reconciled. Git branch names may use a deterministic encoding of the task key and must retain the full key in the record to verify the mapping.

Set the deadline in the claim authority's clock where an authority exists. A worker uses a monotonic clock for its local renewal watchdog and stops with a margin before its last confirmed deadline. Worker timestamps alone cannot safely prove remote expiration under unbounded skew. Until remote time and fencing are verified, expiry may report that recovery is needed and automatic takeover stays disabled. An authority outage stops new claims. A timeout after a write yields an unknown outcome. Read back the exact attempt and current owner before launching. A read without the attempt does not establish that a pending write cannot still land. Retry only an idempotent transition with the same attempt identity and expected predecessor, or establish that the earlier write can no longer commit before starting a new attempt.

Represent at least these outcomes separately in diagnostics and receipts. Return the reason that explains what the caller can do next.

| Outcome | Executor action |
| --- | --- |
| Ineligible | Skip without claiming and report the relevant issue or selection decision. |
| Contended | Report another acquisition and pick another eligible task. |
| Unavailable | Refuse to claim and retry the observation within the policy budget. |
| Unconfirmed write | Reconcile the exact attempt before retry or launch. |
| Superseded or expired | Stop the worker. Preserve the successor's state and reconcile outstanding writes. |
| Acquired | Recheck eligibility and resources, then give the worker its bounded run. |

_Table 1. Claim outcomes and the executor's next action._

These outcomes apply equally to a machine-local and remote claim authority. Captured evaluations preserve the inputs and result of an earlier decision even if live ownership has changed.

### Same-host and cross-host storage

For a single machine, every worker uses the same configured Git Locks store. The executor refuses to switch to a different store on an outage. Use guarded renewal and cleanup for the precise acquisition returned at admission. Repository clones or worktrees on that host share ownership only if they resolve to that same store.

The proposed remote Git experiment uses a dedicated repository with one fast-forward-only branch per task, such as `refs/heads/task-claims/<encoded-key>`. A protected namespace and scoped identities control who can advance those branches. A claim commit has exactly one parent, the tip that the worker observed. First creation uses a root commit with a unique attempt ID. Simultaneous claims create different commits and only one branch advance succeeds. After contention the loser fetches again and reevaluates the observed claim before constructing a new transition. Renewal and release append records. Branch deletion, merge commits, history rewrites and blind rebases of claim attempts are prohibited. The append-only history makes recovery and audit possible. A valid Git commit can still encode an illegal lease transition. Require authoritative validation before a recorded transition can grant ownership. The RFC considered writer-side, host-side and receiver-side validation, and the earlier C10 option of signed lease commits with explicit expected ref values. ADR 0015 D5 adopts signed fast-forward transitions from a single trusted coordinator that validates the journal on recovery. [Former C10 lease option](https://github.com/flyingrobots/taskalisk/blob/33c403c4b306020f0668d5a2ec05a4857186065a/docs/threat-model.md#L362-L365) · [Current C10](../threat-model.md#c10-never-check-out-a-branch-the-executor-did-not-create--stage-1-provenance-implemented-10-the-resume-check-planned-15-staged-with-c9) · [Git push rules](https://git-scm.com/docs/git-push#_push_rules)

Other plausible backends are Git Locks with a native remote transaction for its whole reservation store and a dedicated lease service with server time and fencing. A whole-store transaction can admit the task and remote resources together at the cost of contention on a single ref. A lease service can centralize claim checks and publication without relying on Git hosting rules and requires a separately operated service. Retain independent local and remote claim authorities only in disjoint deployment scopes. Mixed-mode workers for the same task need a single authority and a deliberate migration.

## Verification and rollout

First establish the same-host contract using two separate worker processes and a real shared Git Locks store. Use a scripted issue source for deterministic state changes, then confirm the open-issue observations against a test repository. Before enabling cross-host writes, exercise two independent clones against the selected remote and validate the authorization and recovery behavior. Fixtures must distinguish simulated clock and write outcomes from live host evidence.

| Case | Required evidence |
| --- | --- |
| Same-task race | One worker acquires and launches. The other never creates a worktree or draft. |
| Shared prerequisite and resources | Two ready tasks with one common completed prerequisite can launch under separate claims. Conflicting holds or exhausted meters prevent resource admission. |
| Atomic resource set | Pause competing attempts at publication boundaries and have an independent observer read the authority at each boundary. It must never observe a nonempty proper subset of an attempt's resource set. A losing attempt leaves no lease or resource grant and never launches. If staged admission is adopted, exercise a definitive resource rejection and a committed reservation whose reply is lost. In the cancellation case, reconcile that exact attempt, release only its task claim and resource reservation, preserve any successor or unrelated grants, and verify the final state in both authorities. |
| Off-list issue before claim | Closed, unavailable, transferred, absent, unapproved, or no-longer-eligible issues make zero claim attempts. |
| Issue closes during acquisition | The exact acquired lease is released and no worktree, agent, or GitHub write starts. Repeat for resume with an open draft. |
| Close while running | A fresh read stops later publication and stops the worker within the selected observation bound. A write already sent is reconciled. |
| Loss before launch | Pause the first setup process after its last check. After lease loss, show that the stale acquisition cannot start new protected setup or launch. Check worktree creation, branch and draft writes, and worker launch. Where pending effects cannot be fenced, also show that the successor waits for confirmed shutdown and reconciliation before taking over. |
| Renewal loss or partition | The old worker stops, cannot release a successor's lease, and cannot publish after recovery. Unfenceable effects require verified shutdown. |
| Lost or delayed reply | Return a read that omits a timed-out attempt and then allow the old request to land. Retry the same transition idempotently or wait for an authoritative terminal condition. No ambiguous or stale acquisition launches or changes the current owner. |
| Remote ref race | Independent clones race on an absent ref and on an existing tip. Ordinary push admits one winner in each case. An unauthorized update, a malformed record, and a well-formed transition that overrides a live owner cannot grant usable ownership. |
| Crash before draft | Worktree-only and pushed-branch-without-PR cases preserve the discovered work and hold the task for operator reconciliation. No duplicate start or automatic checkout follows. |
| Resume and replay | A trusted stalled draft with current body approval and valid root provenance resumes on the same PR and branch. A stale approval, missing or mismatched root provenance, and an intentionally parked draft refuse before checkout. If Stage 2 is adopted, include a matching trailer whose signature or ledger authority fails verification. Retained evidence reproduces the admission explanation without contacting the forge or acquiring a lease. |

_Table 2. Witnesses for the admission, publication and recovery contract._

Roll out same-host claims first. Enable multi-host execution for a scope only after the ADR's remote tests pass for that scope and all its workers use the same authority. Ship remote inspection separately if recovery and fencing still need evidence. Measure claim latency, contention, refusal reasons, and recovery time before choosing default TTL and retry values.

## Decisions and alternatives

ADR 0015 records the maintainer’s choices. The table preserves the alternatives considered in this RFC. The follow-up ideas describe inspection, replay, recovery, and phase-specific reservations for separate evaluation. [Accepted task-claiming ADR](../decisions/0015-task-claiming.md) · [Follow-up ideas](0007-task-claiming-follow-ups.md) · [Resource scheduling research](https://github.com/flyingrobots/taskalisk/issues/189)

| Decision | Choices and trade-offs | Recommendation |
| --- | --- | --- |
| D1. Deployment | One shared host store, one protected branch per task, a native Git Locks remote transaction, or a dedicated service. The Git branches trade a small protocol for host policy work. A service adds operations but gives authority time and control over publication. | Ship one-host support first. Prototype fast-forward claim branches. Adopt a service if the remote Git design cannot enforce ownership and the chosen recovery model. |
| D2. Identity and moves | Use the canonical issue reference or a provider-stable ID. Reference keys fit local inventory. Stable IDs survive renames where the provider guarantees identity. | Keep the existing local key first. Require verified canonical identity, and specify transfer reconciliation before enabling remote aliases. |
| D3. Eligible set and freshness | Require the current selected batch, or permit an explicit operator to request another task that passes equivalent admission. Reevaluate the whole selection or define a narrower condition with equivalent evidence. Choose an observation cadence and per-phase predicates. | Start with current start or resume selection and fresh issue checks on both sides of acquisition. Define bounded running checks and recheck before publication. |
| D4. Claim and resource transaction | One transaction where all reservations share an authority, or guarded staged admission for a task claim and a resource set in different stores. A resource set split across stores needs a common transaction boundary. | Reserve the complete resource set atomically. Use bounded staging only between the task claim and that single reservation. |
| D5. Remote ref protocol | Single-parent fast-forward branches, the earlier C10 option of signed expected-old-value ref updates, or native whole-store Git Locks transactions. Fast-forward rules cover ref history. Signing and transition validation govern lease authority. | Prototype ordinary fast-forward updates with a fresh read and replan after contention. Specify who verifies signing and transitions, and prove that the chosen authority rejects illegal transitions before they grant a lease. |
| D6. Time and recovery | Authority-clock expiry with a fence, bounded skew with a fence, or operator-confirmed shutdown after uncertain ownership. Automatic takeover needs evidence that protected effects from the former owner cannot land. | Renew using explicit margins and bounded retries. Require fencing before automatic takeover. Route all other uncertain cases to operator recovery. |
| D7. Publication | Host-mediated writes, a provider-enforced fence with scoped credentials, or manual handoff after verified shutdown. Direct credentials require their own enforcement mechanism. | Keep credentials in the trusted publisher. Choose how it serializes claim transfer against in-flight Git and GitHub effects. Reconcile uncertain outcomes before successor publication. |
| D8. Interrupted setup | Preserve and hold pre-draft work for operator recovery, or define automatic repair for artifacts with verified provenance and known write outcomes. | Preserve worktree-only and pushed-branch-without-PR artifacts. Hold those tasks until reconciled. |
| D9. Authorization and revision | Decide who may operate workers, advance the claim namespace, inspect records, resolve uncertainty and migrate a scope. Decide which payload identities are authenticated and how history is retained as the store grows. | Give worker and recovery roles separate authority. Record attributable, versioned transitions and adopt explicit migration and retention procedures. |
| D10. Reporting and contracts | Choose which exclusions and receipt fields become public CLI contracts, and whether future plans capture lease observations under a new planning profile. | Keep admission runtime-only first. Preserve current planner semantics and version any new output contract separately. |

_Table 3. Choices for the ADR and their consequences._

The accepted ADR sets same-host claiming first and defines the evidence required for a coordinated multi-host pilot. Its rollout gates govern when the task-start and resume flow can use the C14 amendment.
