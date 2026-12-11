# Coordinated claim journal

The Rust library keeps coordinated task claims in a signed Git journal on a dedicated remote. The adapter is `taskalisk::claim_journal`. It implements the claim authority interface from flyingrobots/taskalisk#191 (`claim_authority::Authority`), so its observations and replies produce the same `taskalisk.claim-evidence/1` receipts as any other store. No CLI command or executor calls it yet. The [ADR 0015 rollout gates](../../decisions/0015-task-claiming.md#rollout-gates) decide when a multi-host scope may use it.

## Layout

The journal has one protected ref for each task. The ref name uses the provider namespace and the verified stable issue ID, so a renamed or moved issue keeps its ref.

| Item | Value |
| --- | --- |
| Claim ref | `refs/heads/task-claims/github.com/<issue database ID>` on the dedicated remote. A same-host subject (`task/owner/repo#N`) has no claim ref and is refused as foreign. |
| Commit | A root commit for the first transition. Each later transition has exactly one parent, the tip the coordinator observed. The coordinator signs every commit with its SSH key. |
| Tree | One regular file, `claim.json`, holding one `taskalisk.claim-journal/1` record and a final newline. |
| Record | `format`; `task_key`, the full key (`github.com:<ID>`); `request`, the claim request with the scope, store, provider namespace, stable ID, last verified display address (`owner/repo#N`), operation ID, attempt ID and operation; `acquisition`; `at`, the coordinator time in milliseconds; `expires_at`, the granted deadline, or `null` for a release. |
| Acquisition | An acquisition's ID is derived from its attempt ID (`claim_journal::acquisition_for`), so it is unique when the attempt ID is unique. |
| Intent | `refs/taskalisk/claim-attempts/<attempt ID in hex>` in the coordinator's own repository names the signed commit for that attempt. The coordinator writes it before it pushes the commit. |
| Last fetched tip | `refs/taskalisk/claims/github.com/<ID>` in the coordinator's own repository. |

_Table 1. The names and record the journal writes. The record fields reuse the claim request encoding from [task claim evidence](../output/task-claim-evidence.md)._

## Writing a transition

`GitJournal::prepare` fetches the claim ref and verifies its whole history. It then checks the transition against the observed predecessor and against the lease rules at fresh coordinator time. Finally it builds and signs the commit and records the commit as the attempt's intent. `mutate` pushes that exact commit with an ordinary `git push`, never forced. A retry of the same attempt, whether from the same process or after a restart, pushes the same recorded commit again.

| Case | Result |
| --- | --- |
| The attempt is already in the verified history | The disposition recorded there. Nothing is pushed. |
| The tip is not the observed predecessor | `Contended`. Nothing is written. |
| An acquisition while any lease, live or expired, is recorded | `Contended`. An expired lease opens recovery, never an automatic takeover (ADR 0015 D6). The [coordinator](coordinator.md) recovers it with a `recover` transition after positive shutdown or isolation evidence. |
| A renewal, release or recovery that names another acquisition, or no lease is recorded | `Superseded`. Nothing is written. |
| A recovery while the named lease is still live | `Contended`. Nothing is written. |
| A renewal at or after the recorded deadline | `Expired`. Nothing is written. |
| The history fails verification, the clock is unusable or runs backwards, or the attempt ID was already used for another transition | `Unavailable`. Nothing is written. |
| The remote accepts the push, or already has the commit | `Granted` or `Released`, read from the signed record. |
| The remote refuses the push | The verified history decides. A landed attempt reports its disposition. A different successor of the predecessor reports `Contended`. Otherwise the reply stays unconfirmed. |
| No reply, or a reply the coordinator cannot read | Unconfirmed. |

_Table 2. Outcomes of one submission. Every refusal before the push leaves the remote unchanged._

`reconcile` looks up the exact attempt without writing anything. It returns the attempt's recorded disposition once the attempt is in the verified history. It returns `Contended` once a different direct successor occupies the attempt's predecessor. Under fast-forward rules, such a successor means the attempt can never land. An absent attempt with an unchanged predecessor stays unconfirmed, because the delayed push may still arrive.

## Recognizing ownership

A pushed commit is only Git history. Ownership needs a verified history. `GitJournal::verify` and every observation check the whole claim ref from its root. They check that:

1. The commits form one chain of single-parent commits from one root.
2. The chain extends the tip this coordinator last fetched, and a ref it fetched before still exists.
3. Every commit has a trusted signature: `git verify-commit` succeeds against the configured allowed-signers file at full trust.
4. Every tree is exactly one `claim.json` with a well-formed record. A record must have no unknown or repeated members, must use the right format, and must be internally consistent.
5. Every record names this task's stable ID, scope and store.
6. Every transition is legal. Time does not run backwards, and each attempt ID appears only once. An acquisition starts only from a free task. A renewal names the current acquisition before its deadline and extends that deadline. A release names the current acquisition. A recovery names the current acquisition at or after its deadline.

The first failure refuses the whole history: `UnexpectedAncestry`, `BadSignature`, `Malformed` or `IllegalTransition`, naming the commit. An observation of a refused history is `Unavailable`, never a free task, so no claim can be acquired, renewed or released through it. The observed subject carries the last recorded display address. A request that names another address is therefore refused as a changed canonical address until the alias is reconciled.

## Configuration

`GitJournal::open` takes a `Config` and an authority clock. The clock returns milliseconds, or `None` when the time is unusable.

| Input | Requirement |
| --- | --- |
| `scope`, `store` | The deployment scope and the store identity that every record must name. |
| `repository` | The coordinator's own Git directory, absolute. The journal writes its objects, its intent refs and its last fetched tips there. |
| `remote` | The dedicated claim remote, as a URL or an absolute path. A value that starts with `-` is refused. |
| `signing_key` | The coordinator's SSH signing key, absolute, passed as `user.signingKey`. |
| `allowed_signers` | An SSH allowed-signers file naming the trusted coordinator keys, absolute. |
| `lease_ms` | The lease that each acquisition or renewal grants. ADR 0015 D6 sets a pilot default of 60 seconds. |
| `remote_deadline_ms` | How long one read (the ref listing and the fetch together) or one push may wait on the remote. When it passes, the journal kills Git's process group, including any transport helper or `ssh` that Git started and that stayed in the group. A read that outlives it returns `Unavailable`; a push that outlives it gets no reply, so the caller treats it as unconfirmed and reconciles (flyingrobots/taskalisk#515). |

_Table 3. Inputs to `GitJournal::open`. A relative path, an option-like remote or a directory that Git cannot open returns `Unavailable`._

The journal always passes the signing and verification settings on the command line (`gpg.format=ssh`, `gpg.ssh.program=ssh-keygen`, `gpg.ssh.allowedSignersFile`, `gpg.minTrustLevel=fully`), so the user's Git configuration cannot change which keys are trusted. It removes every inherited `GIT_*` variable. The remote must protect the `task-claims/` namespace. Only the coordinator may create or advance those refs, and the remote must refuse non-fast-forward updates and deletion. A GitHub ruleset that restricts updates and blocks force pushes and deletion does this.

## Limits

| Limit | Owner |
| --- | --- |
| The journal checks only what it can see. A coordinator that has never fetched a ref cannot tell a rewritten history from the original, so the remote's protection rules carry that guarantee. | Remote configuration for the multi-host staging gate |
| A refused history stays refused. Repairing a malformed, forged or rewound ref needs operator recovery. The journal records a `recover` transition for an expired lease; deciding when one is safe belongs to the [coordinator](coordinator.md) (flyingrobots/taskalisk#199). | Migration (ADR 0015 D9) |
| Each fetch and push ends by `remote_deadline_ms` (Table 3). The journal does not choose that deadline: `claim_watch` stops a worker when a check outlives its read deadline, but `ClaimWatch::supervise` returns only after the fetch does, and `AuthorityAcquisition` expects the authority to bound its own reads, so the caller sets a deadline shorter than its read deadline. A push that outlives its deadline may still land; the caller treats it as unconfirmed and reconciles. | flyingrobots/taskalisk#515 bounds every fetch and push; the caller that configures the journal chooses the deadline. |
| Each observation re-verifies every signature in the ref's history. | A cached verified tip, if pilot measurements need one |

_Table 4. Behaviour outside this adapter and who owns it._

## Verification evidence

The tests in `crates/taskalisk/tests/claim_journal.rs` run against real Git. A bare remote refuses non-fast-forward updates and deletion. Each coordinator has its own repository, and commits are signed with SSH keys generated for the test. Commits written straight into the remote stand for a writer that the host admitted, whom the journal must still refuse.

| Acceptance case (flyingrobots/taskalisk#198) | Tests |
| --- | --- |
| Independent clones race first creation and existing-tip updates; the observed winner has one authoritative transition | `independent_clones_racing_first_creation_admit_one_owner`, `independent_clones_racing_an_existing_tip_admit_one_owner` (both coordinators sign before either pushes), `concurrent_coordinators_admit_exactly_one_acquisition` (four threads) |
| Reject a malformed record, bad signature, unexpected ancestry, and an illegal transition that overrides a live owner | `a_malformed_record_is_refused`, `a_record_under_another_task_ref_is_refused`, `a_commit_without_a_trusted_signature_is_refused`, `a_merge_commit_is_unexpected_ancestry`, `a_rewound_or_deleted_claim_ref_is_unexpected_ancestry`, `an_illegal_transition_that_overrides_a_live_owner_is_refused`, `the_lease_rules_refuse_stale_and_expired_transitions` |
| A timed-out push may still land; a replay converges or stays unresolved without a second claim | `a_push_whose_reply_is_lost_converges_without_a_second_claim`, `a_timed_out_push_stays_unresolved_until_it_lands_once` (restart replays the durable intent), `a_delayed_push_excluded_by_a_successor_is_definitely_contended` |
| Identity: provider namespace, stable ID, full key and last display address; refused transfers and unresolved aliases | `the_record_names_the_provider_stable_id_full_key_and_display_address`, `a_same_host_or_foreign_store_subject_is_refused`, `a_moved_issue_is_refused_until_its_alias_is_reconciled` |
| The lease lifecycle | `renewal_and_release_append_signed_transitions`, `an_expired_lease_is_not_renewed`, `a_claim_watch_confirms_a_journal_acquisition_until_it_is_released` (`claim_watch::AuthorityAcquisition` over the journal) |
| Operator recovery of an expired lease (flyingrobots/taskalisk#199) | `an_expired_lease_is_recovered_only_after_its_deadline`, `a_recovery_recorded_before_the_deadline_is_an_illegal_transition` |
| A remote that never answers: the fetch ends by its deadline as unavailable, and the push ends by its deadline as unconfirmed, then reconciles (flyingrobots/taskalisk#515) | `a_fetch_from_a_remote_that_never_answers_ends_by_its_deadline_as_unavailable`, `a_push_to_a_remote_that_never_answers_ends_by_its_deadline_as_unconfirmed` (both check that the silent remote process was killed with Git) |

_Table 5. Acceptance cases and the tests that show them. They run in the default `cargo test --workspace --locked` and need `git` and `ssh-keygen` on `PATH`._
