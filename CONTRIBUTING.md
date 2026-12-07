# Contributing

Thank you for helping. Taskalisk plans its own work, so contributions follow the same rules its agents do. [AGENTS.md](AGENTS.md) is the full version; this is the short one.

## Before you start

- Read [GLOSSARY.md](GLOSSARY.md) for how Taskalisk defines tasks, containers, milestones, workstreams, and completion evidence.
- Every open issue carries `issue-dag/2` frontmatter. File a new issue from one of the templates in `.github/ISSUE_TEMPLATE/`, and set its `.id` to the number GitHub assigns.
- Build with `cargo build --release --locked -p taskalisk` and pick work from `target/release/taskalisk plan --repo . --human`.

## How a change lands

- Work on a branch and open a pull request that says `Closes flyingrobots/taskalisk#N`. Open it ready for review, not as a draft.
- Write the tests first and show them failing for the intended reason; then make them pass. Every compiler change comes with a test, and a security control without a test is not implemented.
- Add an entry for every user-visible change to `CHANGELOG.md`, under `## Unreleased` in the matching subsection (`### Added`, `### Changed` or `### Fixed`), and cite the issue as `flyingrobots/taskalisk#N`.
- Update the docs your change makes untrue in the same pull request: the skills in `skills/`, the references under `docs/topics/`, and the schemas in `skills/taskalisk/schemas/`.
- Never amend, rebase or force-push a pushed branch, and never skip hooks.
- `cargo test --workspace --locked` tests the compiler. Run `python3 -m unittest discover -s tests` for repository tooling checks.

## If you contribute from a fork

- CI does not run on a first-time contributor's pull request until a maintainer approves the workflow run, so expect a short wait before checks appear.
- `main` requires signed commits. If your commits are unsigned, a maintainer squash-merges the pull request, and GitHub signs the resulting commit.
- Taskalisk never counts a fork's pull request as in-flight work in its plan (the threat model's trust rules). That affects only planning, not whether your change is welcome.

## The merge gate

A pull request merges only with a Baker Street `READY` review, no unresolved review threads or open review requests, and green CI. The maintainers run the review and post its findings on the pull request; you do not need to run it yourself. The merge records all three results.

## License

By contributing you agree that your contribution is licensed under the [Apache License 2.0](LICENSE).
