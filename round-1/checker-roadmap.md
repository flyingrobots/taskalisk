# Taskalisk PR #184 roadmap regeneration decision check

**READY at `ea7538d03817e8c192ed3474e06ce2c11e794a83` for the examined roadmap and planning scope.** The v3 roadmap identifies the active profile and puts it in the command a reader would use to regenerate the roadmap. The GitHub review and CI gates remain separate.

I continued the independent decision check with prior case exposure and no implementation role. Local Git reported a good signature on the exact direct child of `0820a7670feb8c6cf535b2fed4b541fa64f777f8`. I inspected the two-file delta and the live and replay callers, and ran tests against the exact Git archive. The Git whitespace check passed. Untracked `.graft/` was outside the sealed evidence.

| Check | Result | Evidence |
| --- | --- | --- |
| Regeneration under v3 | HOLDS | The old roadmap omitted the active profile, so its command invoked the default reader, which can refuse a v3 issue. The supplied maintained RED failed on the missing profile text. Now the shared roadmap renderer receives the selected `Display.profile` and emits both profile provenance and `--profile issue-dag-planning/3`. The exact fixture passed for live plan, bundle replay and evaluation-record replay. |
| Weighted and default roadmaps | HOLDS | Weighted output keeps the profile flag and the estimated-critical-path row. That row depends on the numeric weighted metric, so it stays out of v3 and default output. The default command and provenance remain in their previous form. The exact binary and existing parity suite verified both paths. |
| Plan, hash and schema scope | HOLDS | The change happens after building the result document and only in the roadmap branch. It does not feed back into result data, ranking, Mermaid or schema registration. The same retained v3 bundle produced identical non-rendering Taskalisk output on the reviewed parent and successor after removing only run-envelope fields. Artifact hash, frontier, batch, metrics and public plan schema remained equal. The roadmap continued to use rendering schema 1.1.0 and displayed the prefix of its plan hash. |
| Regression scope | HOLDS | The shared test helper now excludes human rendering when comparing decision lines. Its prior call sites compared runs without a rendering flag. The new roadmap checks separately assert the contractual text on all three paths while the decision comparison still checks the full decision lines. |

_Table 1. The patch changes the roadmap instruction and leaves the underlying result semantics intact._

The repair corrects the connector's reported command without changing the previous identity decision. Its maintained test has a diagnostic RED and exact GREEN. The direct fixture matrix is retained as additional compatibility evidence.

The exact archive under `source-ea7538d/` ran `cargo test --locked --offline --jobs 2 -p taskalisk --test replay --test parity`. All 43 Rust tests passed, including the 175 agreed parity cases exercised by the parity harness. Logs are in `roadmap-tests.stdout` and `roadmap-tests.stderr`. The exact CLI binary SHA-256 was `fef9ad9890a724db38d1da7ba55583b0c3cbd13ce61bf576998e7d9bcfbdca6e`.

The five-case independent CLI witness used `check-roadmap-final.py`. It checked v3 live and both replays, plus legacy default and weighted live output. The initial probe expected the legacy rendering version 1.0.0 in error. Inspection confirmed that the renderer already uses 1.1.0 for all views. The corrected probe passed against the same binary, and both attempts are retained. Invocation arguments, output and exit statuses are in `roadmap-probe-final/` and `roadmap-probe-final.stdout`. Tests used a case-owned Cargo target, bounded offline execution, local fake GitHub for live fixture reads and no executable search path during offline replay. I made no target, shared Git or external writes.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
