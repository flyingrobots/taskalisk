# Same-host task reservations

The Rust library reserves a task and all of its execution resources in one Git Locks 0.9.0 transaction before an executor may launch work. The adapter is `taskalisk::git_locks_reservations`. It holds the canonical task key, every declared hold and every weighted meter under one job, and fails closed when it cannot prove the exact outcome. Its caller is the [task lifecycle](#the-task-lifecycle) (`taskalisk::lifecycle`, flyingrobots/taskalisk#10), through `lifecycle::git_locks::GitLocksLease`; no CLI command runs the lifecycle yet, and the [ADR 0015 rollout gates](../../decisions/0015-task-claiming.md#rollout-gates) decide when a scope may use it. For more than one host, see the [coordinated claim journal](journal.md) and the [multi-host coordinator](coordinator.md).

## What one reservation holds

`GitLocksStore::reserve` runs one `git locks with` invocation against the configured store. That one invocation publishes the task path, the holds and the meters together, so the authority admits all of them or none. Table 1 lists the names the adapter writes.

| Item | Value |
| --- | --- |
| Task path | `task/owner/repo#N`, the verified canonical address. It is always held, even for a task with no declared resources. A task whose owner or repository name is `.` or `..` is refused as `InvalidRequest` before anything is written. |
| Holds | Each `.holds` key as a path prefix, for example `exports/`. A hold under `task/`, or `task` itself, is refused as `TaskNamespaceHold` before anything is written, because it could cover this task's key or the keys of unrelated tasks. |
| Meters | One `--sem name*slots` argument per meter, from the batch lock-argument encoding (flyingrobots/taskalisk#6). |
| Job | `taskalisk-` followed by the SHA-256 of the task path. Same-task requests therefore share one Git Locks job name. |
| Note | `taskalisk-attempt-v1:` followed by the SHA-256 of the 16 attempt bytes. Recovery matches a stored job to its attempt by this note. |
| Admission intent | `taskalisk-admission/<sha256 of task path>` inside the store directory, with format `taskalisk.local-reservation-intent/1`: one JSON object with `format`, `task` and `attempt`, ending in a newline. A permanent `.guard` file beside it serializes same-task submissions. |

_Table 1. The names one reservation writes. Every item derives from the canonical task address or the attempt, so two processes reserving the same task contend on the same names._

The adapter writes and syncs the admission intent before Git Locks starts. It clears the intent only while the store directory still has the identity it had when opened, and only in three cases: its own wrapper exits 0 after release or settled cleanup; the wrapper exits 1 with a definitive refusal correlated to this request, after its lifecycle stream ends and its stdout closes with no output, whether `reserve` or a later `poll_cleanup` observes it; or, after the intent is synced, the operation deadline passes or the client cannot be started before the wrapper runs. A failed write or sync of the intent, a store identity that changed after the intent was synced, and every other failure leave the intent in place. An intent left by a crashed or unsettled attempt blocks every later attempt for that task until recovery settles it.

## Configuration

An operator supplies three values, and the adapter refuses anything it cannot pin. The store must already exist, because the adapter never initializes one. Table 2 lists the inputs to `GitLocksStore::open`.

| Input | Requirement |
| --- | --- |
| Client | Absolute path to the Git Locks executable. `version` must report exactly `0.9.0`. The CI job verifies the release asset by SHA-256 `73fab03f6eb1cdd9b410412f5b18ed18f3f39dfbc81ee40f2c157aaa605da0aa`. |
| Store | Absolute path to an existing Git directory that is its own common directory. Use one store per same-host scope (ADR 0015, D1). A second store creates a second, independent claim authority. |
| Utilities | An absolute-only `PATH` for Git and the client. The adapter clears every other environment variable before running either. |

_Table 2. Inputs to `GitLocksStore::open`. A missing store, a different client version or a relative path returns `Unavailable` or `InvalidRequest` before any write._

Every adapter operation has a five-second deadline that covers its subprocesses. A store whose directory identity changes after opening is refused at the next operation.

## Outcomes

A reservation either returns a verified `Reservation` handle, a definitive refusal, or a `PendingReservation` that the caller must keep until cleanup is confirmed. Only the verified handle authorizes launch. Table 3 lists the results.

| Result | Meaning | What the caller does |
| --- | --- | --- |
| `Ok(Reservation)` | Git Locks reported the complete grant, the internal hold process is running, and one current state tree contains the task path, holds and meter slots under this acquisition. | Launch, `renew` an unmetered reservation while it runs ([Renewal](#renewal)), call `verify_current` before each protected effect, and `release` when done. |
| `Rejected(InvalidRequest)` | The request cannot be represented, for example an empty holder, a zero TTL, or a task name of `.` or `..`. | Fix the request. Nothing was submitted. |
| `Rejected(TaskNamespaceHold)` | A declared hold lies under `task/`. | Rename the hold. Nothing was written or submitted. |
| `Rejected(Unavailable)` | The client, store or deadline failed before submission. If the store identity changed after the intent was synced, the intent stays. | Stop admission. Never switch stores. |
| `Rejected(Contended)` | Git Locks exited 1 after refusing a requested path or meter with a refusal correlated to this request, or after a `transaction` refusal. In Git Locks 0.9.0 the client prints that refusal only after Git rejected every attempt's stale expected value, before commit. No grant exists and the intent is cleared. | Try later or pick other work. |
| `Rejected(UndefinedMeter)` | Git Locks exited 1 after reporting `{"event":"missing","semaphore":...}` for a requested meter. It reports this while planning, before it builds or commits a state tree. No grant exists and the intent is cleared. | Define the meter in the store or fix the request. |
| `Rejected(Unconfirmed)` | The operation deadline passed, or the client could not be started, after the intent was synced and before the wrapper ran, and then the adapter could not remove and sync the intent. Nothing was submitted, but the intent may remain. | Leave the task to recovery. |
| `Rejected(RecoveryRequired)` | An earlier attempt for this task still owns the admission intent, another process is submitting it now, or the intent could not be written and synced completely. | Leave the task to its owner or to recovery. |
| `Pending(PendingReservation)` | The outcome is not proven: a lost or malformed reply, a timeout, a grant that failed verification, an exit 2 store error, a refusal line with any exit status other than 1, or a definitive refusal whose intent could not be cleared. A refusal that arrives after `reserve` returns settles through `poll_cleanup` under the same rule as before it returned: exit 1, lifecycle EOF, and stdout closed with no readiness or other output. Git Locks 0.9.0 also exits 2 when `update-ref` fails while committing, so exit 2 cannot show that nothing was committed. | Keep the handle and never launch from it. `poll_cleanup` retries an unfinished clear without submitting anything. If it cannot settle the operation, the intent stays until host recovery (flyingrobots/taskalisk#195). |

_Table 3. Reservation results. Every result other than a verified handle leaves the protected work unlaunched._

`a_hold_under_the_task_namespace_is_refused_before_submission` shows the `TaskNamespaceHold` refusal, and the tests in Table 5 show the refusal and pending cases.

`verify_current` reads the whole reservation from one immutable state tree and succeeds only if that tree is still current when the read ends. When an unrelated job commits during the read, it verifies again on the newer tree within the same deadline, so independent siblings do not invalidate each other.

## Renewal

`GitLocksStore::renew(&mut reservation, ttl_seconds)` renews a held reservation's task lease and path holds together, to `ttl_seconds` from the authority's current time. It runs one `git locks extend --job <job> --ttl <ttl> --acquisition <acquisition>`, which rewrites the job record and moves every path ref to it in one ref transaction, and only while the job's current record still carries this reservation's acquisition. The acquisition survives renewal, so the wrapper's guarded cleanup still releases a renewed reservation. ADR 0015 D6's pilot cadence is exported as `RENEWAL_LEASE_SECONDS` (60) and `RENEWAL_INTERVAL` (15 seconds). The caller schedules the renewals; the adapter does not run a timer.

A metered reservation is refused renewal. Git Locks 0.9.0 `extend` leaves a job's meter slots at their original expiry. The client's only slot refresh, `sem acquire`, has no acquisition guard: it commits separately from `extend`, and it refreshes any live slot held under the job name, whoever calls it. Renewing the job alone would keep the task lease while its slots expired and became free to others, so the adapter refuses before it submits anything. A metered task keeps the single TTL given to `reserve` until Git Locks can renew slots under the guard.

`renew` returns the renewed lease and stores it in the handle only after one current state tree shows the job and every path under this acquisition at the new expiry. Before it submits anything it checks, in order, and stops at the first failure: meters, the wall clock, the TTL, the hold process, the store, and the lease by the handle's clock. The results:

- `Metered`: the reservation holds meter slots. Nothing was submitted.
- `InvalidRequest`: a zero TTL, or one whose expiry (now, plus the five-second operation deadline, plus the TTL) does not fit a signed 64-bit epoch in seconds or a lease in milliseconds. Nothing was submitted.
- `NotHeld`: the handle was released or its hold process ended. Nothing was submitted.
- `Unavailable`: the wall clock is unusable, the store identity changed, the client could not start, or the deadline had passed. Nothing was submitted.
- `Expired`: the lease had expired by the handle's clock, and nothing was submitted; or the client exited 1 reporting `{"event":"refused","reason":"expired"}` for this job.
- `Superseded`: the client exited 1 reporting `{"event":"refused","reason":"superseded"}` for this job. The job belongs to another acquisition, which is left intact.
- `Missing`: the client exited 1 reporting `{"event":"missing"}` for this job, for example after a release committed first.
- `Unconfirmed`: the renewal was submitted and nothing else applies, including a `transaction` refusal, every exit 2, a timeout, or a renewal the state tree did not confirm.

Every result except `Unconfirmed` leaves the handle's lease as it was. `Superseded`, `Expired` and `Missing` mean the reservation is lost and yields no confirmed hold.

After `Unconfirmed` the renewal may have committed, and its lease may be shorter than the one the handle held: the first 60-second renewal of a reservation taken with a long single TTL, for example. So the handle's deadline becomes the earlier of its previous deadline and the request's start, floored to whole seconds, plus the TTL. Git Locks reads its time with `date +%s` no earlier than the request started, so a committed renewal expires no earlier than that bound. The handle never adopts an expiry the client reported but no state tree confirmed. The bound assumes one host and one wall clock that does not step backwards. When the handle's deadline then differs from the stored record, `verify_current` fails until a later renewal is confirmed. Stopping the run when renewal fails belongs to flyingrobots/taskalisk#193.

## Separate resource authorities

The `staged` module defines the protocol for a scope whose resources live in a different authority from its task claim. It takes the task claim first, then submits the entire resource set in one request. It refuses a resource set split across more than one resource authority before any submission. It unwinds by exact acquisition, and retains an unknown submission for read-only reconciliation. The protocol runs over the `ReservationAuthority` trait. The only implementation is the test authority in `crates/taskalisk/tests/git_locks_staged.rs`, because no deployment configures a separate resource authority yet.

## Limits

The adapter enforces exclusion between cooperating Taskalisk processes on one host. It renews an unmetered reservation under its acquisition guard, but does not fence work. Table 4 lists what it leaves to other work.

| Limit | Owner |
| --- | --- |
| Metered renewal. `renew` refuses a reservation with meter slots, so a metered reservation lives for the single TTL given to `reserve`: choose one that covers the run, stop margin included, and call `verify_current` before each effect. Git Locks 0.9.0 `extend --acquisition` renews a job's task path and holds under the guard but leaves its weighted meter slots at their original expiry, and the client has no guarded slot renewal. | Guarded whole-job renewal, meter slots included: [git-stunts/locks#392](https://github.com/git-stunts/locks/issues/392) |
| `git locks with` does not stop the wrapped work at expiry. [`taskalisk::claim_watch`](#stopping-a-run-when-its-claim-lapses) stops it, and the [task lifecycle](#the-task-lifecycle) constructs one per run, but no CLI command runs the lifecycle yet. | A command that runs the lifecycle against the live forge (a gap of flyingrobots/taskalisk#10) |
| Git Locks 0.9.0 can initialize a store path that is moved after discovery. Keep store maintenance to a frozen, drained deployment. | git-stunts/locks#200 |
| Settling an admission intent left by a crashed worker needs the host recovery path. `observe_pending_task_lease` reports the stored lease without changing anything. | flyingrobots/taskalisk#195 |
| The integrated two-worker rollout evidence for the same-host gate. | flyingrobots/taskalisk#196 |

_Table 4. Behaviour outside this adapter and who owns it. Until those land, a scope stays behind the ADR 0015 rollout gates._

## Verification evidence

The tests in Table 5 show the acceptance cases of flyingrobots/taskalisk#192 and of guarded renewal, flyingrobots/taskalisk#246. The pinned-client tests are ignored by default; the Rust workspace CI job downloads the verified client and runs them.

| Case | Tests |
| --- | --- |
| Competing same-task processes get one owner; ready siblings reserve independent resources | `competing_processes_admit_one_task_owner_and_independent_siblings` (pinned client, six processes); `released_git_locks_holds_the_whole_reservation_for_the_caller` (pinned client); `an_abandoned_submission_blocks_a_new_process`; `verification_follows_a_moved_ref_that_still_holds_the_grant`, `verification_refuses_a_moved_ref_without_the_grant` and `verification_gives_up_when_the_ref_moves_on_every_read` (pinned client; another commit during verification) |
| A contended meter grants nothing, launches nothing and leaves no task lease | `a_contended_meter_grants_nothing_and_leaves_no_task_lease` (pinned client); `released_git_locks_holds_the_whole_reservation_for_the_caller`; `an_undefined_meter_is_refused_without_a_grant` (pinned client); `a_transaction_refusal_is_definitive`; `a_transaction_refusal_with_exit_2_stays_pending` and `an_undefined_meter_with_exit_2_stays_pending` (a refusal line settles nothing unless the client exits 1) |
| Definitive staged rejection | `staged_refusal_unwinds_the_task_and_preserves_unrelated_grants` |
| Committed reservation with a lost acknowledgement | `a_lost_resource_reply_preserves_the_task_until_the_exact_attempt_is_settled` (its staged fixture commits the grant and then reports `Unknown`, through `commit_then_lose_ack`); `recovery_observation_verifies_the_exact_tree_and_intent` (a committed job record for an unacknowledged attempt is identified by its exact lease) |
| Exact-acquisition unwind preserving unrelated grants | `staged_refusal_unwinds_the_task_and_preserves_unrelated_grants`; `a_committed_release_with_a_lost_reply_preserves_its_successor` |
| Resource sets split across authorities are refused | `split_resource_authorities_are_refused_before_admission` |
| Renewing an unmetered reservation extends its job and path leases (flyingrobots/taskalisk#246) | `renewing_an_unmetered_reservation_twice_extends_its_job_and_path_leases` (pinned client; two renewals, then the wrapper's guarded release); `the_renewal_cadence_is_the_adr_0015_pilot_default`; `an_extended_line_for_this_job_confirms_the_new_expiry` and `an_extension_that_does_not_name_this_job_exactly_is_unconfirmed` |
| A renewal under a different acquisition is refused and leaves the holder intact (flyingrobots/taskalisk#246) | `a_renewal_under_a_different_acquisition_is_refused_and_leaves_the_holder_intact` (pinned client) |
| Renewal after release, after a committed release, or after expiry fails with no confirmed hold (flyingrobots/taskalisk#246) | `renewal_after_release_fails`, `a_renewal_that_loses_the_race_with_release_is_missing` (a release committed before the renewal), `renewal_after_the_authority_expired_the_lease_is_refused` and `a_lease_expired_by_the_local_clock_is_not_submitted` (pinned client); `a_correlated_refusal_with_exit_1_is_definitive` and `any_other_answer_is_unconfirmed` |
| An unconfirmed renewal leaves a conservative deadline and never adopts the client's unverified expiry (flyingrobots/taskalisk#246) | `a_committed_but_unconfirmed_renewal_keeps_a_conservative_deadline` (pinned client; a manual clock 120 s ahead of the store makes the committed 60-second renewal fail confirmation); `a_committed_renewal_with_a_lost_reply_leaves_the_lease_no_later_than_the_store` (fault client; one clock; the real renewal commits and its reply is garbled, then dropped); `a_reported_renewal_that_wrote_nothing_is_unconfirmed_and_keeps_the_lease` (fault client; an `extended` reply with nothing written); `the_conservative_expiry_floors_the_start_to_whole_seconds` |
| A metered reservation is refused renewal with a stated reason, never renewed without its slots (flyingrobots/taskalisk#246) | `a_metered_reservation_is_refused_renewal_with_a_stated_reason` (pinned client; the job and slot records are unchanged); `a_ttl_that_cannot_be_represented_is_refused_before_submission` (pinned client, including 1e17 seconds) and `a_ttl_whose_expiry_does_not_fit_a_lease_is_refused` |

_Table 5. Acceptance cases and the tests that show them. The pinned-client tests are in `git_locks_contention.rs`, `git_locks_reservations.rs`, `git_locks_renewal.rs` and `git_locks_renewal_faults.rs`; the staged tests are in `git_locks_staged.rs`; the renewal classifier tests are in `git_locks_reservations/process/renewal.rs`. The fault tests run the adapter against `taskalisk-test-git-locks-fault`, a test-support binary (`crates/taskalisk/tests/support/git_locks_fault.rs`) that Cargo builds only with the test-only `test-clock` feature. It wraps the pinned client and injects one fault into `extend`._

Run the pinned-client tests locally with a verified 0.9.0 client, as in Listing 1. They create their own scratch stores and never touch a host store.

```sh
TASKALISK_TEST_GIT_LOCKS="${TASKALISK_TEST_GIT_LOCKS:?set to a verified Git Locks 0.9.0 client}" \
  cargo test -p taskalisk --locked --test git_locks_reservations --test git_locks_contention \
  --test git_locks_renewal --test git_locks_renewal_faults -- --ignored
```

_Listing 1. Running the pinned-client reservation tests. The variable must name a client whose SHA-256 matches Table 2._

These tests are the evidence a dependent issue can cite for one-owner admission, independent siblings, atomic resources and guarded renewal on one host.

## Stopping a run when its claim lapses

`taskalisk::claim_watch` stops a claimed task when it loses eligibility or ownership (ADR 0015 D3 and D6, flyingrobots/taskalisk#193). A `ClaimWatch` belongs to one acquired task. It neither acquires, renews nor releases a claim; the [task lifecycle](#the-task-lifecycle) (flyingrobots/taskalisk#10) creates one after admission, and the [rollout gates](../../decisions/0015-task-claiming.md#rollout-gates) still decide when a scope may use it.

Each check reads, within one read deadline:

1. the canonical issue, which must be open, at the same address, and whose body text must still have the approved C9 digest (`claim_watch::approval_digest`: the SHA-256 of the text after CRLF and lone CR are turned into LF, the digest `execute --dry-run` reports);
2. the expected draft, once there is one: the same pull request number, open, trusted, not parked, with the approved branch as its head (the resume phase, or the start phase after `draft_created`);
3. the exact acquisition at its authority, through the `Acquisition` trait: `GitLocksAcquisition` calls `GitLocksStore::confirm_current`, which reports a store read that ran out of time as unavailable rather than lost, and `AuthorityAcquisition` observes a claim `Authority` and applies the renewal admission rules (`claim_authority::confirm_current`): the same scope, store and task, a consistent snapshot, the same acquisition, and a deadline later than the observation;
4. the local deadline: the monotonic instant read before the grant or renewal request, plus the confirmed lease, less the stop margin. A lease no longer than the margin leaves no time to run.

`ClaimWatch::guard` runs that check at the point of use, before each protected setup step, launch and forge write, and starts the effect only if it passes. `ClaimWatch::supervise` and `ClaimWatch::run_agent` check before launch, then repeat the check on a background thread every poll interval. The runner (`AgentRunner::run_until`) stops the worker's whole process group as soon as the watch stops, the local deadline passes, or a running check outlives its read deadline, and once cancelled it prepares no further sandbox command, so no scoped credential is issued. Table 6 lists the configuration a dependent issue relies on.

| Setting | Value |
| --- | --- |
| `Policy::ADR_0015.poll_interval` | 15 seconds between running checks |
| `Policy::ADR_0015.read_deadline` | 5 seconds for one complete check; a read that answers later counts as unavailable |
| `Policy::ADR_0015.stop_margin` | 10 seconds before the conservative lease deadline |
| Local deadline | `Grant::new(requested_at, lease).stop_at(stop_margin)`; `ClaimWatch::renewed` only moves it later |

_Table 6. The watch's configuration. The values are the ADR 0015 pilot defaults._

The first failure latches as a `StopReason`: `Ineligible` (closed, transferred, approval changed, or a draft that was replaced, closed, untrusted, parked or moved), `Unavailable` (issue, draft, read deadline or acquisition), `AcquisitionLost`, or `DeadlinePassed`. A stopped watch admits nothing more, even if the issue or claim recovers; the worker goes through admission again. A forge write sent before a human closed the issue may still land, and the executor lifecycle (flyingrobots/taskalisk#10) must reconcile it before any handoff (ADR 0015 D3). `ClaimWatch::admitted` lists the kinds of effect the watch admitted, in memory only, with no operation identity; it is not the durable effect-intent record that ADR 0015 D7 requires; the [trusted publisher](#publishing-through-the-trusted-publisher) keeps that record. A check that outlives its read deadline stops the worker at once, but `supervise` returns only after that check returns, so every `EligibilitySource` and `Acquisition` must bound its reads by the deadline it is given. `Check::eligibility` converts a check into the `Eligibility` that `claim_authority::attempt` takes.

| Acceptance case of flyingrobots/taskalisk#193 | Tests in `crates/taskalisk/tests/claim_watch.rs` |
| --- | --- |
| No new worktree, launch or publication starts after loss or unavailability | `no_worktree_launch_or_forge_write_starts_after_the_claim_is_lost`; `no_worktree_launch_or_forge_write_starts_when_evidence_is_unavailable`; `a_launch_after_loss_starts_no_agent_process`; `effects_stop_at_the_local_deadline_unless_a_renewal_is_confirmed`; `the_local_deadline_counts_from_the_grant_request_less_the_stop_margin`; `an_authority_acquisition_is_current_only_for_the_exact_live_lease`; `a_watched_git_locks_acquisition_is_current_until_its_reservation_is_released` (pinned client, in `git_locks_reservations.rs`); `a_watched_store_read_that_runs_out_of_time_is_unavailable_not_lost` (pinned client, in `git_locks_contention.rs`); `a_check_that_outlasts_the_local_deadline_admits_nothing`; `a_renewal_never_moves_the_deadline_earlier`; `an_authority_lease_without_a_revision_is_unavailable`; `a_cancelled_run_prepares_no_sandbox_command` (in `runner_invocation.rs`); `a_run_cancelled_before_launch_spawns_no_process` (unit test in `runner/process.rs`) |
| A paused setup process is refused when it resumes after losing the claim | `a_paused_setup_is_refused_when_it_resumes_after_losing_the_claim` |
| The worker process group stops on missed renewal, closure or a changed approval digest | `the_worker_group_stops_when_renewal_is_missed`; `the_worker_group_stops_when_the_issue_closes`; `the_worker_group_stops_when_the_approval_digest_changes`; also `the_worker_group_stops_when_the_issue_is_transferred`, `the_worker_group_stops_when_the_acquisition_is_lost`, `the_worker_group_stops_when_a_running_read_hangs`, `a_supervised_run_is_cancelled_within_the_poll_interval_after_closure` and `a_run_that_keeps_its_claim_is_polled_and_finishes_normally` |
| Fixtures cover valid start and resume phases, closed or transferred issues, and an approval mismatch | `a_valid_start_phase_is_eligible`; `a_valid_resume_phase_is_eligible`; `a_closed_issue_is_ineligible_in_start_and_resume`; `a_transferred_issue_is_ineligible_in_start_and_resume`; `an_approval_mismatch_is_ineligible_in_start_and_resume`; `a_body_saved_with_other_line_endings_still_matches_its_approved_digest`; `a_resume_phase_refuses_a_draft_that_is_no_longer_the_trusted_open_one`; `an_unreadable_issue_or_draft_is_unavailable`; `a_read_that_finishes_after_its_deadline_is_unavailable`; `once_its_draft_exists_the_start_phase_requires_that_draft` |
| An issue may close after a forge operation was submitted | `a_forge_write_admitted_before_closure_is_kept_for_reconciliation` |

_Table 7. Acceptance cases and the tests that show them. The process tests launch real process groups through `AgentRunner::run_until` and check that the worker's descendant is gone._

## Publishing through the trusted publisher

`taskalisk::publisher` gates protected task writes for scopes enabled under ADR 0015 (C14 and D7, flyingrobots/taskalisk#194). The `Publisher` owns the `Forge`, the write path and its credentials; a worker never receives either. A worker asks the publisher to set up, launch or publish for one `ProtectedRequest`: the canonical task and the exact acquisition it holds. The launch callback receives only the watch's cancellation test. Its caller is the [task lifecycle](#the-task-lifecycle) (flyingrobots/taskalisk#10); no CLI command runs the lifecycle yet, and the [rollout gates](../../decisions/0015-task-claiming.md#rollout-gates) still decide when a scope may use it.

The publisher keeps one ledger file per task in an operator-chosen directory, created with mode `0700`. A per-task guard file, locked with `flock`, serializes claim transfer and release against setup and publication admission, across threads and processes. Table 8 lists the names it writes.

| Item | Value |
| --- | --- |
| Ledger | `<sha256 of task/owner/repo#N>.json`, format `taskalisk.publisher-ledger/1`: one JSON object with `format`, `task`, `holder` (the current acquisition, or `null`), `pending` and `settled`, ending in a newline. It is replaced atomically through `<name>.json.next`, then the file and the directory are synced. |
| Effect record | `operation` (the caller's operation ID), `acquisition`, `kind` (`push`, `draft_pull_request`, `pull_request_update` or `comment`), `target` (a branch or reference of at most 256 bytes, no control characters), `content_sha256`, `provider_operation` (the forge's own identifier, once known) and `disposition` (`applied`, `not_applied`, or `null` while pending). The written content itself is never stored. |
| Guard | `<name>.guard`, a permanent file beside the ledger. |

_Table 8. The names the publisher writes. A ledger that is missing reads as a task with no holder; one that cannot be read or parsed, or names another task, fails every operation as `Unavailable`._

A protected request is admitted only when all of the following hold, in order, under the task's guard: the watch is for the same task; no write is pending; the request's acquisition is the ledger's holder; and `ClaimWatch::guard` confirms the issue, the approval and the acquisition at its authority at that moment. `Publisher::transfer` moves the holder after the claim authority granted a successor, and `Publisher::release` clears it; both require the exact current holder and no pending write.

`Publisher::publish` then syncs the write's intent to the ledger and only afterwards calls `Forge::send`. The guard is held until the outcome is recorded. A confirmed (`Sent::Applied`) or definitely refused (`Sent::NotApplied`) write moves from `pending` to `settled` in one atomic replacement, so its disposition is durable before the barrier clears. A lost reply (`Sent::Unconfirmed`) stays pending, with the forge's operation identifier when the reply carried one. While any write is pending the task admits no transfer, release, setup, launch or publication, including after a restart and after the issue closes. `Publisher::reconcile` looks each pending write up with `Forge::reconcile` and settles it only on `Lookup::Applied` or the authoritative `Lookup::Excluded`; `Lookup::Unknown`, which includes a lookup that found nothing, leaves it pending. An operation ID is never sent twice.

| Result | Meaning |
| --- | --- |
| `Stale` | The request's acquisition is not the task's holder: it arrived before its acquisition was transferred in, or after a successor's. Nothing ran. |
| `Stopped(StopReason)` | The claim watch refused at the point of use. Nothing ran. |
| `ReconciliationRequired` | A write is pending. Reconcile it first. |
| `InvalidRequest` | The watch is for another task, the target is not representable, or the operation ID was used before. |
| `Unavailable` | The ledger could not be read or written. Nothing was sent. |
| `Published::Unconfirmed` | The write may still land; the task is held until it is reconciled. |

_Table 9. Publisher refusals and the one ambiguous result._

| Acceptance case of flyingrobots/taskalisk#194 | Tests in `crates/taskalisk/tests/publisher.rs` |
| --- | --- |
| An early stale request cannot create a worktree, start the worker or publish. Workers have no protected write token. | `an_early_stale_request_cannot_set_up_launch_or_publish`; `a_lost_acquisition_at_the_authority_refuses_the_holder_at_the_point_of_use`; `a_request_for_another_task_is_refused`; a `Mediated` scope refuses an agent credential in `runner_host_broker.rs` |
| A lost Git or GitHub reply holds successor publication until the recorded operation is reconciled. | `a_lost_reply_holds_successor_publication_until_it_is_reconciled`; `the_intent_is_on_stable_storage_before_the_write_is_sent`; `claim_transfer_waits_for_publication_admission_on_the_same_task`; `a_refused_write_settles_as_not_applied` |
| Restart evidence shows the same barrier, including when the old issue closes immediately after an operation was submitted. | `a_restart_keeps_the_barrier_when_the_issue_closes_right_after_submission`; `an_unreadable_ledger_fails_closed` |

_Table 10. Acceptance cases and the tests that show them._

## The task lifecycle

`taskalisk::lifecycle::start` takes one selected task from lease to a pull request ready for review (flyingrobots/taskalisk#10). It is the first caller of the reservation adapter, the claim watch and the trusted publisher above. Task state is the pull request's state: a draft is `wip`, a pull request marked ready is `in-review`. Table 11 lists its steps; it stops at the first that fails.

| Step | What happens |
| --- | --- |
| Admission | The task must be a candidate of the current dispatch selection, and a fresh read must show the canonical issue open, at the same address, with the approved body digest. Otherwise it is refused (`NotSelected`, `Closed`, `Transferred`, `ApprovalChanged` or `Unavailable`) with no lease attempt. |
| Lease | `TaskLease::acquire` takes the key from `task_lease::key` with the task's holds and meters (`GitLocksLease` on one host). Eligibility is read again at once; if it changed or cannot be confirmed, only this acquisition is released and nothing else happens. |
| Setup | The publisher takes the acquisition as the task's holder and a `ClaimWatch` guards every later effect. The task's standalone checkout is created, and `AgentRunner::verify_sandbox` checks it before any write; a failure releases the acquisition. The lease is renewed every `renew_every` for the rest of the run, to the reservation's own TTL. |
| Start | An empty first commit with the `Issue:` and `Body-SHA256:` trailers (C10 Stage 1), made with hooks running, is pushed, and a draft pull request whose body says `Closes owner/repo#N` and mirrors the trailers in a `<!-- taskalisk:provenance v1 ... -->` marker is opened, both through the publisher. |
| Work | The prompt holds the issue body, the closed blockers and their merged pull requests, trusted comments (all as data blocks, C7), `CLAUDE.md` and `AGENTS.md` from `main` (C11), the branch, its head and the latest CI result. The agent runs in the sandbox under the watch. |
| Publish | New commits are pushed, and one status comment names the pushed SHA and nothing else (C14). |
| Ready | The pull request is marked ready only when the agent exited 0 and CI on the pushed head is green. Red, pending or unreadable CI leaves it a draft. |
| Handoff | Pending writes are reconciled. The holder and the lease are released only when none is pending; otherwise the task stays held (`HeldForReconciliation`). |

_Table 11. The lifecycle's steps._

The preflight reads leases with the same key: a live lease under `task/` that is not exactly a task's canonical key refuses dispatch, and so does a missing store once a lease was taken from it. `GitLocksStore::reserve` records that marker, `<store>.taskalisk-leased`, beside the store before its first lease.

| Acceptance case of flyingrobots/taskalisk#10 | Tests |
| --- | --- |
| A closed, absent, unreadable or unselected issue is refused with zero lease attempts; a close during acquisition releases only that acquisition | `a_closed_absent_unreadable_or_unselected_issue_is_refused_with_no_lease_attempt`; `an_issue_that_closes_during_lease_acquisition_releases_only_that_acquisition` |
| One task end to end: lease, draft pull request, a pushed commit with a SHA comment, un-draft on green CI | `an_eligible_task_runs_from_lease_to_ready_for_review` |
| The prompt has the issue, the closed blockers and the instructions, with issue text as data | `the_built_prompt_has_the_issue_blockers_and_instructions_with_issue_text_as_data`; `a_data_block_cannot_be_closed_by_the_text_inside_it`; `the_start_prompt_excludes_untrusted_comments_and_open_blockers` |
| Red CI leaves a draft | `red_or_pending_ci_at_the_end_of_the_run_leaves_the_pull_request_a_draft` |
| A non-canonical lease or a missing store after a lease refuses dispatch | `executor_refuses_dispatch_over_a_lease_under_a_non_canonical_spelling` and `executor_refuses_dispatch_when_the_store_is_missing_after_a_lease` (in `cli.rs`); the tests in `task_lease.rs` |
| A checkout that fails sandbox verification starts no agent and makes no GitHub write | `a_checkout_that_fails_sandbox_verification_starts_no_agent_and_makes_no_github_write` |
| Guarded reservation (#192) and protected effects (#194) | `a_lost_reply_holds_the_task_for_reconciliation`; `the_lease_is_renewed_while_the_agent_runs`; `the_lifecycle_lease_records_the_store_and_maps_a_definite_refusal` and `the_lifecycle_lease_holds_renews_and_releases_the_exact_reservation` (pinned client, in `git_locks_reservations.rs`) |
| C10 Stage 1 and C11 | `the_first_commit_carries_both_trailers`; `instruction_files_come_from_main_when_the_branch_changes_them`; `the_task_branch_is_cut_from_main` |

_Table 12. Acceptance cases and the tests that show them, in `crates/taskalisk/tests/lifecycle.rs` unless named otherwise. GitHub is an in-process fake forge that is also the publisher's write path; the checkout is a real Git clone; the agent is a shell script launched through the real runner._

The lifecycle is a library. No CLI command runs it yet, and no `Forge` or `TaskReads` adapter writes to or reads from the live GitHub API; those are the remaining parts of a live executor run.
