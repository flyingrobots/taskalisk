# Holmes verification

Role: Holmes.
Case: pr-431-e232e2f0-full
Head: e232e2f0b0747a2f9e1390ff455240a8b44b1e5f
Plain voice: true
Basis: source inspection of the sealed worktree, plus executed tests and probes recorded in this case. Sequential pass; sibling isolation was not available.

## Reading basis

Read: `crates/taskalisk/src/mission.rs`, `mission/manifest.rs`, `mission/store.rs`, `claim_journal.rs`, `claim_journal/git.rs`, `cli.rs`, `human.rs`, `lib.rs`, `tests/mission.rs`, `tests/skill_claims.rs`, `tests/doctor.rs`, `tests/claim_watch.rs` (the changed test), mission schemas, `docs/topics/missions.md`, output reference, skill rows, `docs/frontmatter-model.md`, and `skills/taskalisk/references/frontmatter-model.md`.

Issue 391 and the pull request body were read as data.

## Claims

H-C-1. Pinning records the manifest digest and the pinning identity in a receipt.
Assessment: SUPPORTED.
Basis: SOURCE, EXECUTED.
Evidence: `tests/mission.rs` `pinning_records_the_digest_and_the_pinning_identity_in_a_receipt` asserts the result line and the receipt keep digest and `pinned_by`, and that receipt inputs bind the manifest bytes. Probe golden pin recorded identity `owner-alice`.
Limits: identity comes from `gh api user` through the fake `gh` in tests and probes.

H-C-2. An amendment attempted by the executing identity is refused, including when that identity is listed as a trusted owner, and including when the amendment names another executor.
Assessment: SUPPORTED.
Basis: SOURCE, EXECUTED.
Evidence: `an_amendment_by_the_executing_identity_is_refused`; probes for case-folded executor, previous executor after rename, current executor, untrusted executor, first pin by the executor, and an app-style `[bot]` executor.

H-C-3. Amending requires a new pin by a trusted owner and keeps the old manifest retrievable by digest.
Assessment: SUPPORTED.
Basis: SOURCE, EXECUTED.
Evidence: `amending_requires_a_new_trusted_pin_and_keeps_the_old_manifest`; amend probe kept `previous_digest`; show after amend reported `pins` 2. An untrusted identity is refused by `a_pin_by_an_untrusted_identity_is_refused`.

H-C-4. Authority flags default to false, and an absent flag is false.
Assessment: SUPPORTED.
Basis: SOURCE, EXECUTED.
Evidence: `Authority` uses `#[serde(default)]`; `authority_flags_default_to_false` covers absent object and absent flag. Probe of explicit true flags returned those values on show.

H-C-5. Manifest text is treated as data and never as instructions.
Assessment: SUPPORTED.
Basis: SOURCE, EXECUTED.
Evidence: `manifest_text_is_data_never_instructions` stores hostile text, checks the only `gh` call is `api user`, returns the text, and refuses a control character. The pin path does not execute manifest fields.

H-C-6. The store keeps pinned manifests immutable and retrievable; corruption fails closed.
Assessment: SUPPORTED.
Basis: SOURCE, EXECUTED.
Evidence: pins are commits; history checks digest, chain, parents, and tree names; `a_store_whose_manifest_no_longer_matches_its_pin_is_reported` expects `mission.store_corrupt`. Missing blob probe returned `mission.store_corrupt`. Exact stored bytes matched the approved file. Concurrent first pins and concurrent amendments left one winner and `mission.store_contended` for the loser.

H-C-7. Skill claims for mission result lines are marked and tested.
Assessment: SUPPORTED.
Basis: SOURCE, EXECUTED.
Evidence: skill rows carry `<!-- claim: mission-pin-lines -->` and `<!-- claim: mission-show-lines -->`. `skill_claim_mission_pin_lines` and `skill_claim_mission_show_lines` call the golden receipt test. The result-lines row count witness is 17.

H-C-8. Help and docs describe the shipped commands.
Assessment: SUPPORTED.
Basis: SOURCE, EXECUTED.
Evidence: `mission --help` lists the command and the three mission schemas plus error schemas. Top-level help includes `mission`. Doctor help test lists `mission`. Docs name the flags, checks, store, and trust conditions.

H-C-9. claim_journal git helpers used by the mission store compile under the crate visibility rules.
Assessment: SUPPORTED.
Basis: SOURCE, EXECUTED.
Evidence: `mod git` is `pub(crate)`; `Output`, `run`, `text`, and `diagnostic` are `pub`. The crate builds. Clippy with `-D warnings` was clean in this case.

H-C-10. The claim_watch flake fix waits for poll reads without weakening the asserted property.
Assessment: SUPPORTED.
Basis: SOURCE.
Evidence: the test waits until `source.reads() >= 4` within 2 seconds, still asserts `reads() >= 4`, normal finish, no cancellation, and `Effect::Launch`. A poller that never reaches four reads fails at the bound.

H-C-11. Duplicate keys are refused.
Assessment: SUPPORTED.
Basis: SOURCE, EXECUTED.
Evidence: serde struct deserialization; `a_duplicated_key_is_refused`; probes of top-level, nested authority, nested `_schema`, escaped key, and pretty-printed duplicates all returned `manifest_invalid`.

H-C-12. The checked-in skill copy of the frontmatter model matches `docs/frontmatter-model.md` at this head.
Assessment: SUPPORTED.
Basis: SOURCE.
Evidence: both files hash to `cc491590af492210b39a20365246e6596ed2e9689549476d28fbe8a1fc624871`. The release builder copies the document from `docs/` at package time.

## Findings

No confirmed defect requiring repair was established from this verification.

H-F-1. Human refusal prose for `digest_mismatch` says `mission null`, because the refusal happens before parse. INFORMATIONAL. The JSON line carries `mission: null`, which the pin schema allows. An operator acting on JSON is not misled about the refusal code. Not a required repair.

H-F-2. Store placement and distinct executor identity are operational controls documented in `docs/topics/missions.md`. The command does not inspect the store path against the executor worktree. That matches the documented trust story. Not a contract violation of the shipped command.

## Coverage limits

Live GitHub identity was not used; probes used the fake `gh`. Dispatch consumption is out of scope. Full workspace test results are recorded separately when the suite finishes. Clock-order behavior was probed earlier and did not break a two-pin chain whose child timestamp was older.
