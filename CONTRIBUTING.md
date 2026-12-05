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
- Write the changelog entry in the pull request body's `## Changelog` section, never in `CHANGELOG.md` (below).

## Changelog entries

Each pull request body has a `## Changelog` section, and the pull request template starts one. The Changelog check fails a pull request whose body has no valid section and says what to add; it reruns when you edit the body. At release time `scripts/release_changelog.py` copies the entries of the merged pull requests into `CHANGELOG.md`, in the release pull request. Nobody edits `CHANGELOG.md` in an ordinary pull request, so two open pull requests never conflict there.

The section holds either the single line `none`, for a change with nothing to tell users, or one line per user-visible change:

```markdown
## Changelog

- Added: `taskalisk widgets` lists the widgets of a plan (flyingrobots/taskalisk#290).
- Fixed: `taskalisk plan` keeps a title that contains a tab (flyingrobots/taskalisk#291).
```

_Listing 1. A `## Changelog` section with two entries. Each becomes one line of the release section, under its tag._

The rules, exactly:

| Rule | Detail |
| --- | --- |
| Heading | A line `## Changelog`. A heading inside a fenced code block does not count, and a body with two sections is refused. |
| Extent | From the heading to the next heading of any level, or the end of the body. HTML comments (`<!-- -->`) and blank lines are ignored. |
| Entry | One line: `- `, a tag, `: `, then the text. The tag is `Added`, `Changed` or `Fixed`, spelled exactly so. |
| Reference | Each entry's text cites at least one issue as `owner/repo#N`, such as `flyingrobots/taskalisk#254`. A bare `#N` does not count. |
| `none` | The section's only line. It cannot be combined with entries. |

_Table 1. The `## Changelog` grammar that the check and the release script share. A body that breaks any rule fails the check with a message naming the line._

The release script credits an author who is not a repository collaborator with "Contributed by @login". A pull request reverted by another in the same release drops out with its revert.

To prepare a release, on a release branch run `python3 scripts/release_changelog.py release --version X.Y.Z`. It prints the section for the pull requests merged since the latest `v*` tag; add `--write` to insert it into `CHANGELOG.md` above the last release, then open the release pull request, where review checks the final text. The script reads each pull request once with `gh api`, never commits or pushes, and exits 1 naming any merged pull request whose body has no valid section: correct that body (it can be edited after the merge) and run it again. `--help` lists the options.

## The merge gate

A pull request merges only with a Baker Street `READY`, no unresolved review threads or open review
requests, and green CI. The merge records all three.

## License

By contributing you agree that your contribution is licensed under the
[Apache License 2.0](LICENSE).
