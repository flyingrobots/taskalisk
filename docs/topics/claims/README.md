# Same-host task reservations

The Rust library reserves a task and all of its execution resources in one Git Locks 0.9.0 transaction before an executor may launch work. The adapter is `taskalisk::git_locks_reservations`. It holds the canonical task key, every declared hold and every weighted meter under one job, and fails closed when it cannot prove the exact outcome. No CLI command calls it yet: the executor lifecycle in flyingrobots/taskalisk#10 is its first caller, and the [ADR 0015 rollout gates](../../decisions/0015-task-claiming.md#rollout-gates) decide when a scope may use it.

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
| `git locks with` does not stop the wrapped work at expiry. | Stopping a run on loss of the claim: flyingrobots/taskalisk#193 |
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
