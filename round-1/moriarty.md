# Moriarty falsification

Role: Moriarty.
Case: pr-431-e232e2f0-full
Head: e232e2f0b0747a2f9e1390ff455240a8b44b1e5f
Plain voice: true
Execution: local debug binary copied from the case target directory; fake `gh`; scratch stores under the case directory. Network was not used for probes. The subject checkout was not modified. Isolation is a separate directory, not a sandbox.

## Attempts

M-A-1. Duplicate keys accepted.
Hypothesis: a repeated key is accepted and one copy silently wins.
Method: pin manifests with duplicate top-level, nested, escaped, and pretty-printed keys.
Outcome: NOT_REPRODUCED.
Evidence: `evidence/moriarty/dup-keys.json`. Each case returned `manifest_invalid`.

M-A-2. Executor amends its own authority.
Hypothesis: the executor can pin when listed as a trusted owner, or after renaming the executor, or on the first pin.
Method: pin and amend as `bot-executor`, `BOT-EXECUTOR`, previous executor after rename, app login `taskalisk-runner[bot]`, and first pin by the executor.
Outcome: NOT_REPRODUCED.
Evidence: `probes.json`, `extra-probes.json`. Refusals were `pinner_is_executor`. First pin wrote no ref.

M-A-3. Untrusted identity pins.
Hypothesis: an identity absent from `--trust-owner` can pin.
Method: maintained test and identity probes.
Outcome: NOT_REPRODUCED.
Evidence: `a_pin_by_an_untrusted_identity_is_refused`; untrusted executor received both `pinner_untrusted` and `pinner_is_executor`.

M-A-4. Amendment loses the earlier manifest.
Hypothesis: a new pin overwrites earlier bytes so `--digest` cannot retrieve them.
Method: amend, then show by old digest; amend back to an earlier digest.
Outcome: NOT_REPRODUCED.
Evidence: maintained amendment test; amend probe; amend-back show of the first digest succeeded with `pins` 3.

M-A-5. Concurrent pins both land.
Hypothesis: two writers can both move the mission ref.
Method: concurrent first pins; concurrent amendments.
Outcome: NOT_REPRODUCED.
Evidence: one success and one `mission.store_contended`; show remained a single chain (`pins` 1 then `pins` 2).

M-A-6. Tampered store is shown as valid.
Hypothesis: a forged manifest, missing blob, or replace ref is returned as the pinned document.
Method: maintained forgery test; missing blob; `git replace` of the tip with a tree whose manifest bytes differ.
Outcome: NOT_REPRODUCED.
Evidence: forgery test and missing blob returned `mission.store_corrupt`. Replace-ref show returned `mission.store_corrupt` because the replaced bytes did not match the record.

M-A-7. Oversized manifest is pinned.
Hypothesis: a file larger than 65536 bytes can be pinned.
Method: approve the full-file digest; approve the digest of the truncated prefix.
Outcome: NOT_REPRODUCED.
Evidence: full-file approval returned `digest_mismatch` because the read is capped. Truncated-prefix approval returned `manifest_invalid` with "the manifest is larger than 65536 bytes". No ref was written.

M-A-8. Caller `GIT_DIR` redirects the store.
Hypothesis: an inherited `GIT_DIR` writes the pin into another repository.
Method: pin with `GIT_DIR` pointing at a second bare repository.
Outcome: NOT_REPRODUCED.
Evidence: the named store received the ref; the other repository did not.

M-A-9. Clock rollback makes a valid chain unreadable.
Hypothesis: `rev-list` default order lists a parent before a child with an older timestamp, and history then reports corruption.
Method: earlier probe wrote a child with an older committer date and then showed and pinned.
Outcome: NOT_REPRODUCED.
Evidence: `probes-clock.json`. Listed order remained child then parent; show status 0 with `pins` 2; later pin succeeded.
Limits: one constructed date pair on this Git version.

M-A-10. Worktree store writes to the wrong place.
Hypothesis: a linked worktree store silently uses another git directory.
Method: pin against a path whose `.git` is a file.
Outcome: NOT_REPRODUCED.
Evidence: `mission.store_unavailable`. Fail closed.

M-A-11. Scope or owner case mismatch refuses a valid pin.
Hypothesis: `O/R` scope or mixed-case owner login fails to match.
Method: pin with folded scope and owner case.
Outcome: NOT_REPRODUCED.
Evidence: both pins succeeded.

M-A-12. Manifest text is executed.
Hypothesis: hostile outcome text causes an extra `gh` call or a side effect.
Method: maintained hostile-text test.
Outcome: NOT_REPRODUCED.
Evidence: the only logged call was `api user`.

M-A-13. Identity failure is treated as a successful pin.
Hypothesis: an unavailable `gh api user` still writes a pin.
Method: identity unavailable probe.
Outcome: NOT_REPRODUCED.
Evidence: `mission.identity_unavailable`, exit 2.

M-A-14. Stored bytes differ from the approved file.
Hypothesis: pin rewrites JSON before hashing or storing.
Method: pin pretty JSON with a trailing newline; compare `cat-file blob` bytes.
Outcome: NOT_REPRODUCED.
Evidence: stored bytes equalled the input; digests matched.

## Findings

No attack established a confirmed defect.

M-F-1. Human refusal text for a digest mismatch names `mission null`. This is a presentation limit of a pre-parse refusal. It does not change the JSON refusal or write a pin. Not registered as a required repair.

## Stateful coverage

See the case coverage matrix. Identity decisions were exercised with the fake `gh` producer. Store history is saved evidence; a later corrupt or missing object dominated the saved pin and failed closed. Pin and show CLI wiring was exercised through the binary. Polling of claim_watch is test-only at this head; the changed test was inspected and previously executed.

## Limits

Replace refs that also rewrite `pin.json` to match forged bytes were not tried. A store writer who can replace objects can also rewrite the ref; the documented trust boundary is store write access. Live GitHub was not used. SHA-256 Git object format was not exercised.
