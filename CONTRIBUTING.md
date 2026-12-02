# Contributing

Thank you for helping. Taskalisk plans its own work, so contributions follow the same rules its
agents do. [AGENTS.md](AGENTS.md) is the full version; this is the short one.

## Before you start

- Every open issue carries `issue-dag/2` frontmatter. File a new issue from one of the templates in
  `.github/ISSUE_TEMPLATE/`, and set its `.id` to the number GitHub assigns.
- Build with `cargo build --release --locked -p taskalisk` and pick work
  from `target/release/taskalisk plan --repo . --human`.

## How a change lands

- Work on a branch and open a draft pull request that says `Closes flyingrobots/taskalisk#N`.
- Write the tests first and show them failing for the intended reason; then make them pass. Every
  compiler change comes with a test, and a security control without a test is
  not implemented.
- Never amend, rebase or force-push a pushed branch, and never skip hooks.
- `cargo test --workspace --locked` tests the compiler. Run
  `python3 -m unittest discover -s tests` for repository tooling checks.

## The merge gate

A pull request merges only with a Baker Street `READY`, no unresolved review threads or open review
requests, and green CI. The merge records all three.

## License

By contributing you agree that your contribution is licensed under the
[Apache License 2.0](LICENSE).
