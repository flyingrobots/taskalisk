# Holmes: taskalisk-pr-362-r1 (triage, initial inquiry)

The fix is small and correct. The one thing missing is the failing run that the contributing rules require.

## Reading and execution basis

- **Role:** Holmes, the only investigator in this triage case, working in a fresh context. Watson and Moriarty did not take part.
- **Target:** flyingrobots/taskalisk PR #362.
  - Head: `613600db991f610fcfb0ca83201963476667f219`.
  - Base and merge base: `c09cd379aac8d2fa345c2ea3ea07f536ebe8046c`.
  - The head has one commit, `613600d`, by SatriaBagusNurhadianto.
- **Read (SOURCE):**
  - the complete diff `c09cd37..613600d`;
  - `model_relay.rs` lines 1-60 and 150-280 at the head, and the matching base hunk;
  - the test module `model_relay_tests.rs`: the new test, the existing streaming test, and the helpers `accept`, `post`, `read_head` and `assert_status`;
  - the module gating in `runner.rs`;
  - the CHANGELOG headings and the new entry;
  - CONTRIBUTING.md and the merge gate in AGENTS.md;
  - the macOS job in `.github/workflows/test.yml`.
- **Read (REPORTED, read-only `gh`):** the PR #362 title and body, issue #303, and `gh pr checks 362`. All checks pass except CodeRabbit, which skipped. "Rust native runner (macOS)" passed in 3m42s.
- **Ran:** no cargo, no tests, no code. I used only git and gh reads. The worktree was not modified.
- **Already known:** nothing about this repository beyond what the packet says.
- **Instructions inside evidence:** none attempted to redirect this inquiry.

### Evidence manifest

| ID | Locator | Object |
| --- | --- | --- |
| EV-1 | `crates/taskalisk/src/runner/model_relay.rs` @head | blob `937b8240963484938518ede3a586bc4127ef0053` |
| EV-2 | `crates/taskalisk/src/runner/model_relay.rs` @base | blob `9829fab1983eabe789caf8425ef4a6adb8e27beb` |
| EV-3 | `crates/taskalisk/src/runner/model_relay_tests.rs` @head | blob `d1a2f30d0c1aa23382bbfed357dfeaaa3011171d` |
| EV-4 | `CHANGELOG.md` @head | blob `61b7716d9ac1ad6859abd4fb9bb3cf4894c80da3` |
| EV-5 | `CONTRIBUTING.md` @head | blob `f2d4aed9712ade1e92bcb7fd429eecbb5a7ae570` |
| EV-6 | `crates/taskalisk/src/runner.rs` @head | blob `7ef9fea466f5fe611be57504ac3ba011a9b6887e` |
| EV-7 | `.github/workflows/test.yml` @head | blob `cdd34fd55e8852563c3f196a062631c8be924022` |
| EV-8 | `AGENTS.md` @head | blob `986c018dfb1eaeb05651114e2fbaee5f276b5d41` |
| EV-9 | `gh pr view 362`, `gh issue view 303`, `gh pr checks 362` | mutable, retrieved 2026-12-07; not saved to disk |

_Table 1. Evidence examined, with the object each locator resolved to._

## Claims

### H-C-1: The head compares the media type without case and forwards the lowercase form

- **Proposition:** At the head, the relay does three things with the upstream `Content-Type`:
  - it takes the text before the first `;`;
  - it compares that text with `text/event-stream` and `application/json` using ASCII case-insensitive comparison;
  - on a match, it forwards the canonical lowercase value.
- **Source:** PR body, CHANGELOG, and commit message.
- **Assessment:** SUPPORTED.
- **Basis:** SOURCE.
- **Evidence:** `flyingrobots/taskalisk:crates/taskalisk/src/runner/model_relay.rs#L229-L249@613600db991f610fcfb0ca83201963476667f219`
- **Reasoning:**
  - `split(';').next()` always yields a value, so `unwrap_or_default()` never takes its default.
  - `eq_ignore_ascii_case` is the comparison used.
  - `HeaderValue::from_static` writes the lowercase string, and line 249 inserts it into the reply.
- **Limits:** This is source reasoning only.

### H-C-2: Unsupported, missing or non-ASCII media types still return 502

- **Proposition:** At the head, an unsupported, missing or non-visible-ASCII `Content-Type` still produces `502 Bad Gateway`.
- **Source:** PR body and CHANGELOG ("still refuses unsupported types with 502").
- **Assessment:** SUPPORTED.
- **Basis:** SOURCE.
- **Evidence:** `flyingrobots/taskalisk:crates/taskalisk/src/runner/model_relay.rs#L229-L242@613600db991f610fcfb0ca83201963476667f219`
- **Reasoning:**
  - A missing header gives `None`.
  - `to_str()` failing gives `None`.
  - Any other value fails both guards.
  - In each case the `_` arm returns `BAD_GATEWAY`.
- **Limits:** None stated.

### H-C-3: The base refused mixed-case types with 502

- **Proposition:** At the base, `Application/JSON` and `TEXT/EVENT-STREAM` were refused with 502.
- **Source:** CHANGELOG and issue #303.
- **Assessment:** SUPPORTED.
- **Basis:** SOURCE.
- **Evidence:** `flyingrobots/taskalisk:crates/taskalisk/src/runner/model_relay.rs#L229-L238@c09cd379aac8d2fa345c2ea3ea07f536ebe8046c`
- **Reasoning:** The base matched exact string literals `Some("text/event-stream")` and `Some("application/json")`. Anything else fell to `_ => BAD_GATEWAY`.
- **Limits:** None stated.

### H-C-4: The new test is a parameterized table meeting the issue's acceptance wording

- **Proposition:** The new test is a parameterized table that covers supported types in mixed case (expected 200) and one unsupported type (expected 502). This matches the Acceptance line of issue #303.
- **Source:** Issue #303 Acceptance.
- **Assessment:** SUPPORTED.
- **Basis:** SOURCE.
- **Evidence:** `flyingrobots/taskalisk:crates/taskalisk/src/runner/model_relay_tests.rs#L96-L164@613600db991f610fcfb0ca83201963476667f219`
- **Reasoning:**
  - The table has six rows, at lines 99-105:
    - `text/event-stream`, `TEXT/EVENT-STREAM` and `text/event-stream; charset=utf-8`, each expecting 200 with forwarded `text/event-stream`;
    - `Application/JSON` and `APPLICATION/JSON`, each expecting 200 with forwarded `application/json`;
    - `text/plain`, expecting 502.
  - Each row starts a fresh provider fixture and relay session.
  - The status is asserted at lines 145-148. The forwarded lowercase type is asserted at lines 150-154.
- **Limits:** See H-C-6 for the parameter coverage.

### H-C-5: The new test would fail at the base on the first mixed-case row

- **Proposition:** Run against the base implementation, the new test fails on its first mixed-case row with a status assertion. It does not hang or fail during setup.
- **Source:** Issue #303 Risks ("a witness that distinguishes the old behavior").
- **Assessment:** SUPPORTED as source reasoning only. It has not been executed.
- **Basis:** SOURCE, INFERENCE.
- **Evidence:**
  - `flyingrobots/taskalisk:crates/taskalisk/src/runner/model_relay_tests.rs#L99-L148@613600db991f610fcfb0ca83201963476667f219`
  - `flyingrobots/taskalisk:crates/taskalisk/src/runner/model_relay.rs#L229-L238@c09cd379aac8d2fa345c2ea3ea07f536ebe8046c`
- **Reasoning:**
  - Row 2 (`TEXT/EVENT-STREAM`) would get a 502 from the base. The `starts_with("HTTP/1.1 200")` assertion at lines 145-148 would then fail, and the panic message names the row.
  - The provider thread still finishes writing its response before the relay replies, so `provider.join()` is not starved.
  - The panic leaves `with_session` by unwinding. That drops `stop`, which closes the oneshot, so the scoped worker exits. The RED therefore looks diagnostic rather than a setup failure.
- **Limits:**
  - Nothing was executed.
  - The test is compiled only under `#[cfg(all(target_os = "macos", test))]` (`flyingrobots/taskalisk:crates/taskalisk/src/runner.rs#L21-L22@613600db991f610fcfb0ca83201963476667f219`).

### H-C-6: The "with and without parameters" claim is only partly true

- **Proposition:** The CHANGELOG and PR body say the test "covers both supported types in mixed case, with and without parameters".
- **Source:** CHANGELOG and PR body.
- **Assessment:** The two readings get different answers:
  - SUPPORTED if read as "both types in mixed case; some rows with and without parameters";
  - REFUTED if read as each type, or mixed case, also tested with parameters.
- **Basis:** SOURCE.
- **Evidence:**
  - `flyingrobots/taskalisk:crates/taskalisk/src/runner/model_relay_tests.rs#L99-L105@613600db991f610fcfb0ca83201963476667f219`
  - `flyingrobots/taskalisk:CHANGELOG.md#L619-L623@613600db991f610fcfb0ca83201963476667f219`
- **Reasoning:** Only one row carries a parameter, and it is lowercase `text/event-stream`. No row has `application/json` with a parameter, and no row has a mixed-case type with a parameter.
- **Limits:** The code splits at `;` before comparing, so the missing combinations are unlikely to hide a defect today. This is a wording precision issue, not a behavioral gap.

### H-C-7: The CHANGELOG entry is in the right place

- **Proposition:** The CHANGELOG entry sits under `## Unreleased` → `### Fixed` and cites `flyingrobots/taskalisk#303`.
- **Source:** PR body; the acceptance criterion from CONTRIBUTING.md.
- **Assessment:** SUPPORTED.
- **Basis:** SOURCE.
- **Evidence:**
  - Headings: `## Unreleased` at line 7, `### Changed` at line 595, `### Fixed` at line 613, `## 2.1.2` at line 725.
  - The entry is at `flyingrobots/taskalisk:CHANGELOG.md#L619-L623@613600db991f610fcfb0ca83201963476667f219`.
  - The rule is at `flyingrobots/taskalisk:CONTRIBUTING.md#L14@613600db991f610fcfb0ca83201963476667f219`.
- **Reasoning:** Line 619 falls between line 613 and line 725, so the entry is in `### Fixed` under `## Unreleased`.
- **Limits:** None stated.

### H-C-8: The test was not shown failing before the fix

- **Proposition:** The contribution followed "Write the tests first and show them failing for the intended reason".
- **Source:** The CONTRIBUTING.md rule (acceptance criterion). The PR does not explicitly claim to have met it.
- **Assessment:** UNRESOLVED. No evidence of a RED run exists, and the visible evidence points the other way.
- **Basis:** SOURCE, REPORTED, INFERENCE.
- **Evidence:**
  - `flyingrobots/taskalisk:CONTRIBUTING.md#L13@613600db991f610fcfb0ca83201963476667f219`
  - The PR body (EV-9).
  - `git log c09cd37..613600d` shows one commit.
- **Reasoning:**
  - Test and fix land in a single commit.
  - The PR body's Tests section lists only a post-fix run. That run reports "54 passed, 8 failed", including "one Windows path-separator assertion".
  - The body also says "The new test is macOS-only, so it does not compile on Windows".
  - Taken together, the author's local run most likely did not compile the new test at all (INFERENCE). No RED output appears anywhere.
- **Limits:** The author may have run RED elsewhere and not reported it. That is UNKNOWN.

### H-C-9: The macOS CI job ran the new test and it passed at the head

- **Proposition:** The macOS CI job ran the new test, and it passed at the head.
- **Source:** The PR body (expectation) and `gh pr checks` (outcome).
- **Assessment:** SUPPORTED, by REPORTED evidence only.
- **Basis:** REPORTED, SOURCE.
- **Evidence:**
  - `flyingrobots/taskalisk:.github/workflows/test.yml#L86-L102@613600db991f610fcfb0ca83201963476667f219` runs `cargo test -p taskalisk --locked` on `macos-15`.
  - `gh pr checks 362` reports "Rust native runner (macOS) pass" (EV-9).
  - The new test carries no `#[ignore]` attribute (lines 96-97).
- **Reasoning:** The job compiles the macOS-only test module and runs all non-ignored tests, so a pass covers the new test.
- **Limits:** I did not open the job log to see the test name in it. Which head the check ran on was inferred from `gh pr checks`, which reports the current head (`613600d`).

## Findings

### H-F-1: No RED evidence for the new witness

- **Related:** H-C-5, H-C-8; CONTRIBUTING.md line 13; issue #303 Risks.
- **Status:** CONFIRMED that no RED evidence is presented. Whether the witness *would* go RED is supported only by source reasoning (H-C-5).
- **Basis:** SOURCE, REPORTED, INFERENCE.
- **Evidence:**
  - `flyingrobots/taskalisk:CONTRIBUTING.md#L13@613600db991f610fcfb0ca83201963476667f219`
  - The PR body Tests section (EV-9).
  - The single commit `613600d`.
- **Impact:** A merge without a demonstrated RED → maintainers and the merge gate → the repository's test-first rule and the issue's demand for a distinguishing witness rest on reasoning alone. In practice the test logic is plain and H-C-5 finds it would fail at the base, so the risk of a non-distinguishing witness is low. The obligation is still recorded and unmet.
- **Severity:** LOW. The impact is a process and evidence gap, and the behavior itself is supported by source reading.
- **Prevalence:** This PR.
- **Origin:** INTRODUCED, as a process omission in this PR.
- **Intentionality:** UNKNOWN.
- **Disclosure:**
  - The macOS-only limit and the absence of a local run of the new test are DISCLOSED to maintainers in the PR body.
  - The absence of a RED run is UNDISCLOSED.
- **Disposition:** INVESTIGATE. Run it before deciding. If the RED run succeeds, the obligation is discharged and no code repair is needed.
- **Decision relevance:** This bears on the acceptance criteria "CONTRIBUTING.md: test first" and "the witness must distinguish the old behavior".
- **Next check:** See N-1 below.

### H-F-2: The parameter-coverage wording in the CHANGELOG and PR body says more than the table tests

- **Related:** H-C-6; the acceptance criterion "PR body and CHANGELOG claims are accurate".
- **Status:** CONFIRMED on the distributive reading. The sentence is ambiguous.
- **Basis:** SOURCE.
- **Evidence:**
  - `flyingrobots/taskalisk:CHANGELOG.md#L622-L623@613600db991f610fcfb0ca83201963476667f219`
  - `flyingrobots/taskalisk:crates/taskalisk/src/runner/model_relay_tests.rs#L99-L105@613600db991f610fcfb0ca83201963476667f219`
- **Impact:** A reader of the CHANGELOG or PR body → maintainers → may believe that `application/json; …` and mixed-case-with-parameter values are each witnessed when they are not. The code path makes a defect there unlikely.
- **Severity:** LOW.
- **Prevalence:** One sentence in the CHANGELOG and the matching sentence in the PR body.
- **Origin:** INTRODUCED.
- **Intentionality:** NO evidence of intent.
- **Disclosure:** UNDISCLOSED.
- **Disposition:** FOLLOW_UP. The front office may raise it if it reads the criterion strictly. Either fix closes it:
  - add rows such as `Application/JSON; charset=utf-8` and `Text/Event-Stream; charset=utf-8`;
  - or narrow the wording to "with and without a parameter".
- **Decision relevance:** It touches the "claims are accurate" criterion only on the stricter reading.
- **Next check:** None needed beyond choosing one of the two fixes.

### H-F-3: Optional whitespace before `;` is still refused (pre-existing, out of scope)

- **Related:** H-C-1. This is outside the case-only scope of issue #303.
- **Status:** CONFIRMED by source reading.
- **Basis:** SOURCE, INFERENCE.
- **Evidence:** `flyingrobots/taskalisk:crates/taskalisk/src/runner/model_relay.rs#L233-L241@613600db991f610fcfb0ca83201963476667f219`. The same behavior exists at the base, at lines 233-237.
- **Impact:** A provider that sends `text/event-stream ; charset=utf-8` → model users of the relay → receive a 502. Optional whitespace before `;` is valid in HTTP (RFC 9110 `parameters = *( OWS ";" OWS parameter )`). The code splits at `;` and does not trim, so the compared value carries a trailing space.
- **Severity:** INFORMATIONAL for this PR. No affected provider is identified.
- **Prevalence:** UNKNOWN.
- **Origin:** PRE_EXISTING. The PR neither introduced nor exposed it.
- **Intentionality:** UNKNOWN.
- **Disclosure:** UNDISCLOSED. It is not claimed either way.
- **Disposition:** FOLLOW_UP. A candidate is a `bad-code` issue to `trim()` the media type.
- **Decision relevance:** None. It is outside the scoped diff's contract, and the issue asks for case-insensitivity only.
- **Next check:** None needed for this decision.

## Coverage limits

- Nothing was executed (triage rule). H-C-5 and H-C-9 rest on source reasoning and reported CI status.
- I did not read the macOS CI job log, so I cannot confirm that the new test name appears in it.
- I did not inspect hyper's handling of `Content-Type` values, including possible header folding or trimming of surrounding whitespace. H-F-3 assumes hyper trims only the leading and trailing OWS of the whole field value.
- Other runner behavior, the remaining findings of PR #161, and the eight local Windows failures the author describes as pre-existing are excluded by scope and were not examined.
- I did not read any other docs or skills that might describe relay media-type behavior. A `git grep` for `event-stream` in Markdown at the head returned no matches.

## Next checks

- **N-1 (for H-F-1):** On macOS, check out the head into a scratch worktree. Restore only the base `model_relay.rs` (`git show c09cd37:crates/taskalisk/src/runner/model_relay.rs`) and run `cargo test -p taskalisk --locked --lib the_relay_accepts_supported_media_types_in_any_case_and_refuses_the_rest`.
  - Expected RED: an assertion failure mentioning `TEXT/EVENT-STREAM` and `HTTP/1.1 502`.
  - Then run the same test at the unmodified head. Expected GREEN.
  - Record the exit codes and output.
- **N-2 (for H-C-9, optional):** Open the "Rust native runner (macOS)" job log and confirm that the new test name appears with `ok`.

These findings rest on the source reading. N-1 is the run that would close H-F-1.
