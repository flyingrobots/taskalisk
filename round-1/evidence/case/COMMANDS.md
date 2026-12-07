# Front-office executed checks (macOS, cargo/rustc 1.100.1 Homebrew; repo pins 1.100.0)

All runs in detached worktrees of head 613600db991f610fcfb0ca83201963476667f219, CARGO_TARGET_DIR outside the worktree, network available, no sandbox.

| ID | Command | Change applied | Exit | Output |
| --- | --- | --- | --- | --- |
| E-1 | `cargo test --workspace --locked` | none | 0 | head-workspace-test.out |
| E-2 | `cargo fmt --all -- --check` | none | 0 | head-fmt.out |
| E-3 | `cargo clippy --workspace --locked --all-targets -- -D warnings` | none | 0 | head-clippy.out |
| A-1 | `cargo test --locked -p taskalisk --lib the_relay_accepts_supported_media_types` | mutant-old-relay.patch (base model_relay.rs) | 101 (RED: `TEXT/EVENT-STREAM: HTTP/1.1 502`) | mutant-old-relay.out |
| A-2 | same | mutant-verbatim-type.patch (forward upstream value verbatim) | 0 (mutant survives) | mutant-verbatim-type.out |
| A-3 | same | probe-params-ows.patch (3 extra rows) | 101 (rows 1-2 pass; `application/json ; charset=utf-8` -> 502) | probe-params-ows.out |
| R-1 | same | repair-r1-test.patch | 0 at head; 101 with base relay | repair-r1-green.out, repair-r1-vs-base.out |
| R-2 | same | repair-r2-test.patch | 0 at head; 101 with A-2 mutant | repair-r2-green.out, repair-r2-vs-verbatim-mutant.out |

Merge check: `git merge-tree --write-tree origin/main(1aba47f) 613600d` reported no conflicts; the merged tree was not built or tested. Relay files are unchanged on main since c09cd37.
