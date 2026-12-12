# Watson recall

Role: Watson, recall.
Case: pr-431-e232e2f0-full
Head: e232e2f0b0747a2f9e1390ff455240a8b44b1e5f
Plain voice: true
Context: new-context recall is not available; this is the same sequential reviewer. The first deposition is preserved unchanged.

## Inputs

Frozen first deposition, Holmes testimony, Moriarty testimony, and the probe artifacts.

## Audience check

Maintainers: the acceptance tests named by issue 391 are present and passed. No required repair is established.

Operators: the docs state the pin flags, the approval digest, and the store trust conditions. An operator can pin and show from that text. The human refusal wording `mission null` is a presentation limit of a pre-parse refusal; the JSON line carries the refusal code. That does not cause a wrong pin.

Consumers: nothing reads a manifest for dispatch yet. Show returns the stored manifest as data.

## Repair menu

No REQUIRED_REPAIR finding is established. No repair is proposed as required.

Optional follow-up, not required for this decision: human refusal prose for `digest_mismatch` could name the unread mission as unknown rather than `null`. Audience: an operator reading `--human` output. Wrong action: none established, because the refusal code and digest problem remain in the same sentence.

## Probe triage

W-P-1. Duplicate-key probes. ARCHIVE. Investigative evidence; the maintained test already covers one duplicated key.
W-P-2. Executor refusal probes. ARCHIVE. The maintained two-identity test covers the contract; extra probes corroborate case folding and app logins.
W-P-3. Concurrent pin and amend probes. ARCHIVE. Investigative evidence of compare-and-swap.
W-P-4. Corruption, missing blob, and replace-ref probes. ARCHIVE. The maintained forgery test covers digest mismatch in the store.
W-P-5. Oversized manifest probes. ARCHIVE. Size refusal is established for the truncated-approval path.
W-P-6. Clock-order probe. ARCHIVE. The constructed older child remained readable.
W-P-7. GIT_DIR redirection probe. ARCHIVE. Inherited GIT_DIR did not redirect the store.
W-P-8. Exact-byte storage probe. ARCHIVE. Stored bytes matched the approved file.

No probe is promoted in this review. Promotion would add maintained tests; that is optional follow-up, not a condition of the scoped decision.

## Nothing to do

For maintainers, operators, and later consumers within the examined scope, no required change follows from the established evidence.
