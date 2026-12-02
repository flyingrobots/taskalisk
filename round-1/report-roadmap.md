# Baker Street decision for Taskalisk PR #184

**READY** for `ea7538d03817e8c192ed3474e06ce2c11e794a83` against `1120d519ec0e7432ff36dcacdf6b7956946864e4`.

The final repair supplies the selected profile to the roadmap renderer. Live planning, observation-bundle replay, and evaluation-record replay all print `--profile issue-dag-planning/3` in the regeneration command. The connector finding reproduced in the maintained CLI test before the fix. Default and weighted roadmaps keep their existing behavior. [Review finding](https://github.com/flyingrobots/taskalisk/pull/184#discussion_r4777336730)

An independent reviewer verified the signed head from its Git archive. All 43 replay and parity tests passed, with 175 agreed cases exercised by the parity harness. The reviewer also ran five direct CLI cases. The same retained bundle produced identical decisions, plan schema and artifact hash on both this commit and its reviewed parent. The exact local workspace passed 627 tests with 13 ignored. Formatting, strict Clippy and the focused 105 CLI and replay tests passed.

CodeRabbit reported `Review rate limited` on this head. The independent review is the fallback. The previous READY finding covers the underlying v3 plan identity, edge-write safety and replay changes. A new declaration on a live issue still requires the reader rollout defined by R1. [Exact-head CI](https://github.com/flyingrobots/taskalisk/actions/runs/46991297541)
