# Live CLI fixtures

The fake GitHub state files are saved inputs from the CLI tests before the
Rust cutover. The rich backlog's reference output was captured from the
Python compiler at commit `5125590` with `--sem-capacity gpu=1 --emit-roadmap`.
The capture omits the run envelope and retains the result payloads. Rust
compares its output with those payloads and the separate conformance corpus.
