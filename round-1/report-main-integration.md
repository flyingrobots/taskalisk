# Baker Street decision for Taskalisk PR #176

**READY for technical scope** at `f7cc4d003601fb85428564333e857e5276e919ad`, based on `189008a02bd96f05e2e2b25d035a30c460f0d673`.

The new finding schema 1.2.0 requires an issue subject and warning severity and admits the six task-writing codes. Existing schemas are byte-identical to main. The maintained test reproduced an overly permissive candidate that accepted a legacy pull-request finding under 1.2.0. The repaired schema rejects that input and keeps qualified pull-request findings at 1.1.0.

The independent checker passed 145 Rust tests, eight Python schema tests and direct live and offline checks for trusted body scanning and unchanged scheduling. The full local workspace passed 628 tests with 13 ignored. Strict Clippy passed, and the full Python suite passed with one skip. The live candidate reported 10 advisory warnings across six issues, with zero graph violations. The same retained inputs preserved all 29 decision rows and the artifact hash against main in both replay modes.

The issue requires the live warning assessment as a comment. That exact issue write still awaits the operator's approval. This technical decision does not satisfy the pending publication or GitHub merge gates. [Acceptance requirement](https://github.com/flyingrobots/taskalisk/issues/41)
