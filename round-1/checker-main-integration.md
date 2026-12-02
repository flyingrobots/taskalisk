# Taskalisk PR #176 integration decision check

**Technical fit · READY at `f7cc4d003601fb85428564333e857e5276e919ad`.** The integration preserves the qualified PR finding and makes schema 1.2.0 specific to advisory task-writing warnings. The exact issue #41 live backlog assessment still needs authorization for publication. That acceptance item remains open, and GitHub review and CI gates require separate evidence.

## Basis

I continued the independent Baker Street inquiry with prior case evidence and no implementation role. The earlier checker gave READY at `367014d60fd3796721daa57892dbfcff00546d57`. I examined the signed merge `2e0c02dc78a128592865ede6f6165168a7489a6e` against its main parent and merge base `189008a02bd96f05e2e2b25d035a30c460f0d673`, then checked the signed direct successor. The final delta from the merge changes only the new schema and its Python contract test. Local Git reported good signatures on both reviewed heads. The final range passed `git diff --check`. I used exact Git archives and excluded untracked `.graft/`.

## Defect and closure

The intermediate integration selected the right runtime versions but copied legacy finding codes into the new body-warning schema. The canonical repository validator accepted a relabeled `pull_request.untrusted` under 1.2.0 even without a qualified repository or severity. That was a body-only contract failure at `2e0c02d`. The successor permits precisely the six catalogued task-writing codes and requires a subject and warning severity. The old 1.0.0 and qualified 1.1.0 schema Git blob IDs match main byte for byte.

I ran the canonical validator on both archives. At the final head all six proper warnings validate. Missing subject, missing severity and error severity fail. The relabeled qualified PR fails 1.2.0 regardless of whether its detail is complete. A proper qualified PR still validates at 1.1.0, and omitting its repository fails. The maintained negative test and independent witness cover the intended separation. The earlier runtime RED on the pre-correction integration separately captured a body warning being tagged with the wrong 1.1.0 version.

## Integration checks

| Obligation | Result | Evidence |
| --- | --- | --- |
| Existing PR findings and new warnings use their own versions | HOLDS | Remote PR trust tests validate the qualified 1.1.0 finding with its repository, alongside existing 1.0.0 use. The bundled-task fixture validates the new 1.2.0 warnings and their severity and fixed message. The strict final schema closes the mislabeling gap at the reader. |
| Help advertises the findings each command can emit | HOLDS | Independent final-head plan and replay help advertised 1.0.0, 1.1.0 and 1.2.0 in both schema descriptors and command metadata. Edit advertised only 1.0.0. The final binary also returned the exact tightened schema in both help routes. |
| Keep warnings advisory | HOLDS | Warnings are emitted after the planner and stay outside the canonical plan document used for artifact hashing. Paired weighted live and offline runs preserved exit status and 27 scheduling and existing finding lines per pair, including artifact hash. |
| Respect trust and replay evidence | HOLDS | The helper checks observed discovered subjects, excludes untrusted subjects, matches their canonical address, and excludes closed issues and PRs. Valid task bodies are checked using fixed catalog messages. The controlled edits on ineligible subjects produced no new warnings. Body warnings replay from the retained observation; title warnings require live title metadata. The controlled live sentinel was absent from normal output and the ordinary receipt. Both replay entry points completed without adapter calls. |
| Keep prior decisions through the main merge | HOLDS | The applied feature range leaves core graph, rank, dispatch and compatibility logic untouched. The integrated test suite and paired witness preserve weighted behavior. The final replay, parity and edit tests exercise the previously reviewed paths with the stricter schema embedded. |

_Table 1. All technical obligations hold at the final head. The intermediate schema defect remains recorded above._

## Independent evidence and remaining approval

The exact `2e0c02d` archive passed 163 CLI, doctor, edit, replay and parity tests. The supplied integrated workspace evidence reports 628 passed and 13 ignored, plus strict workspace Clippy. My six-process weighted matrix at the intermediate integration is preserved in `checker/integration-probe.py`, `checker/integration-probe-run/` and `integration-probe.stdout`. The successor changes no runtime logic. Exact final evidence includes eight Python schema tests and the canonical before/after witness in `checker/finding-schema-witness.py` and `integration-schema-witness.stdout`.

The exact final archive passed 145 tests using `cargo test --locked --offline --jobs 2 -p taskalisk --test cli --test edit --test replay --test parity`. The executable SHA-256 was `97d704081c6a6595741da1faf049fea592aac09af20597dfb9c2fe5ec4bfb366`. I reran the six-process matrix at the final head with the same successful outcome. Its evidence is in `checker/integration-final-probe.py`, `checker/integration-final-probe-run/` and `integration-final-probe.stdout`. Final help output is in `integration-help-final/`. Rust and Python logs are in `integration-final-rust.*` and `integration-final-python.*`.

The runs used locked offline Cargo, a scoped case target, two jobs, controlled fixtures and a bounded tool environment. I made no writes to the target, shared Git metadata or external services. I did not publish or independently run the live acceptance refresh. The publication approval remains separate from technical fit.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
