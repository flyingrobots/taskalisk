# Baker Street decision

**READY for the edge-edit contract change at `06fb31224f9d1b4d8d595abbab0acfa992721d92`.** The base and merge base are `1120d519ec0e7432ff36dcacdf6b7956946864e4`.

The operator decision is recorded on #5. The Rust CLI rejects the old reason option before it reads GitHub. Successful add, repeat add, and remove operations preserve their behavior, with one, zero, and one issue-body writes respectively. The edge-edit result now uses schema 2.0.0. The saved 1.0.0 receipt still validates against its unchanged schema.

The first review found stale Unreleased usage, obsolete fields advertised by the new schema, and approval wording that obscured where the rationale goes. The repair aligns the release notes, help, receipt reference, and skill. The rationale belongs in the approval proposal.

The exact-head checker and separate fresh blind reviewer built or tested the sealed source with benign fixtures. The edit suite passed 35 tests. The workspace passed 611 tests with 13 ignored. The Python suite ran 90 tests with one skipped. The focused output probes validated the new result, the receipt, and the historical schema. No live issue write was part of the review. This decision PR is for human merge once its GitHub review gates are clear.
