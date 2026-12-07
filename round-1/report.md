> **TL;DR** — `CHANGES_REQUIRED` at `613600d`. The fix is correct, CI and the full local suite pass, and the new test fails against the old relay as it should. One small required repair (R-1): the CHANGELOG claims mixed-case-with-parameter coverage the table lacks; add two rows or narrow the wording. Two optional LOW follow-ups (F-2, F-3).

## Decision: CHANGES_REQUIRED (triage, head `613600d`)

The fix is correct and the new test is a genuine witness: run against the old relay it fails on `TEXT/EVENT-STREAM` with `502`. One small repair is required, because the changelog describes test coverage the table does not have. Two follow-ups are optional.

**Path to READY:** R-1 (for F-1).

### Required repair

> *SHA-lock HOLMES ran a finger down the table.* “Six rows, Watson, and only one of them carries a parameter, and that one in plain lower case. The entry in the ledger promises rather more than the table delivers.”

**F-1 — the changelog overstates the test's coverage** (LOW, CONFIRMED by source; repair validated by running)

- `CHANGELOG.md:622-623` says the table test “covers both supported types in mixed case, with and without parameters”.
- `crates/taskalisk/src/runner/model_relay_tests.rs:98-105` has one parameterized row, lowercase `text/event-stream; charset=utf-8`. No `application/json` row and no mixed-case row carries a parameter.
- **R-1:** add two rows, or narrow the wording to “with and without a parameter”:

  ```rust
  ("Application/JSON; charset=utf-8", 200, "application/json"),
  ("Text/Event-Stream; charset=UTF-8", 200, "text/event-stream"),
  ```

  With these rows the test passes at the head and fails against the base relay (`repair-r1-green.out`, `repair-r1-vs-base.out`).

### Optional follow-ups

> *The front office set a forged copy beside the original.* “It forwards the provider's capitals untouched, and the test does not notice.”

**F-2 — the test cannot see whether the forwarded type is lowercase** (LOW, FOLLOW_UP, confirmed by running)

- `model_relay_tests.rs:152-153` lowercases the whole response head before looking for `content-type: {forwarded}`. A mutant that forwards the upstream value verbatim (`TEXT/EVENT-STREAM`) still passes. The code does canonicalize (`model_relay.rs:235-240`, `HeaderValue::from_static`), so the PR's claim holds by source; the test just does not witness it.
- **R-2:** drop `.to_ascii_lowercase()` and match `format!("content-type: {forwarded}\r\n")`. That passes at the head and kills the mutant.

> *SHA-lock HOLMES tapped the space before the semicolon.* “A permitted pause, by the grammar of the thing, and yet the door is shut against it. It was shut before this gentleman arrived.”

**F-3 — whitespace before `;` is still refused** (LOW, FOLLOW_UP, PRE_EXISTING, confirmed by running)

- `model_relay.rs:233` splits at `;` without trimming, so `application/json ; charset=utf-8` (valid under RFC 9110's `*( OWS ";" OWS parameter )`) gets `502`. The base has the same code shape, and issue #303 asks only about case, so this belongs in its own issue (R-3: trim before comparing).

### Withdrawn

**F-4 — no RED run presented.** Withdrawn after the new test was run against the base `model_relay.rs`: it failed diagnostically (`TEXT/EVENT-STREAM: HTTP/1.1 502 Bad Gateway`).

### Checks

| Check | Result |
| --- | --- |
| `cargo test --workspace --locked` at head (macOS, rustc 1.100.1) | pass, 0 failures; new test `ok` |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| New test vs base relay (diagnostic RED) | fails as intended |
| CI at head (`gh pr checks`) | all pass; CodeRabbit skipped |
| `git merge-tree` with `main` `1aba47f` | no conflicts (merged tree not built) |
| CHANGELOG placement (`## Unreleased` → `### Fixed`, cites #303) | correct |
| Author's 8 pre-existing Windows failures | not checked (no Windows host) |

Triage tier: Holmes (fresh context, source only) plus executed checks by the front office. Watson and Moriarty were not commissioned, and the decision check is a self-check, not an independent one. Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
