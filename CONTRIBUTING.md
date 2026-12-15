# Contributing

Thank you for helping. Taskalisk plans its own work, so contributions follow the same rules its agents do. [AGENTS.md](AGENTS.md) is the full version; this is the short one.

## Before you start

- Read [GLOSSARY.md](GLOSSARY.md) for how Taskalisk defines tasks, containers, milestones, workstreams, and completion evidence.
- Every open issue carries `issue-dag/2` frontmatter. File a new issue from one of the templates in `.github/ISSUE_TEMPLATE/`, and set its `.id` to the number GitHub assigns.
- Build with `cargo build --release --locked -p taskalisk` and pick work from `target/release/taskalisk plan --repo . --trust-owner flyingrobots --human`.

## How a change lands

- Work on a branch and open a pull request that says `Closes taskalisk/taskalisk#N`. Open it ready for review, not as a draft.
- Write the tests first and show them failing for the intended reason; then make them pass. Every compiler change comes with a test, and a security control without a test is not implemented.
- Describe every user-visible change in the pull request body's `## Changelog` section: one line per change, `- Added: `, `- Changed: ` or `- Fixed: ` followed by the change and its issue as `taskalisk/taskalisk#N`, or the single line `none` (Changelog entries, below). Never edit `CHANGELOG.md` in an ordinary pull request.
- Update the docs your change makes untrue in the same pull request: the skills in `skills/`, the references under `docs/topics/`, and the schemas in `skills/taskalisk/schemas/`.
- A sentence in a skill that states what the binary prints carries a marker, `<!-- claim: ID -->`, and a test file under `crates/taskalisk/tests/` holds the test `skill_claim_ID` (each `-` written `_`) that runs the binary and checks it, beside that command's other tests. A marked claim without a test fails the suite, which lists it as unverified.
- Never amend, rebase or force-push a pushed branch, and never skip hooks.
- `cargo test --workspace --locked` tests the compiler. Run `python3 -m unittest discover -s tests` for repository tooling checks.

## Changelog entries

Each pull request body has a `## Changelog` section, and the pull request template starts one. Nothing acts on it until a release. The Changelog check only reads it: it fails a pull request whose body has no valid section and says what to add, so a malformed section is caught at review time rather than at release time, and it reruns when you edit the body. Nobody edits `CHANGELOG.md` in an ordinary pull request, so two open pull requests never conflict there.

The section holds either the single line `none`, for a change with nothing to tell users, or one line per user-visible change:

```markdown
## Changelog

- Added: `taskalisk widgets` lists the widgets of a plan (flyingrobots/taskalisk#290).
- Fixed: `taskalisk plan` keeps a title that contains a tab (flyingrobots/taskalisk#291).
```

_Listing 1. A `## Changelog` section with two entries. Each becomes one line of the release section, with its tag._

The rules, exactly:

| Rule | Detail |
| --- | --- |
| Heading | A line `## Changelog`. Fenced code blocks and HTML comments (`<!-- -->`) are removed before the section is found, so a heading inside either does not count. A body with two sections is refused. |
| Extent | From the heading to the next heading of any level, or the end of the body. Blank lines are ignored. |
| Entry | One line: `- `, a tag, `: `, then the text. The tag is `Added`, `Changed` or `Fixed`, spelled exactly so. |
| Reference | Each entry's text cites at least one issue as `owner/repo#N`, such as `flyingrobots/taskalisk#254`. A bare `#N` does not count. |
| `none` | The section's only line. It cannot be combined with entries. |

_Table 1. The `## Changelog` grammar that the check and the release workflow share. A body that breaks any rule fails the check with a message naming the line._

## Releases

A maintainer cuts a release by starting the Release changelog workflow (`.github/workflows/release.yml`) with the version, `X.Y.Z`. It finds the pull requests merged into `main` since the latest `v*` tag, from the first-parent merge commits, and reads each body once over the REST API. It writes their entries into a new `## X.Y.Z - DATE` section of `CHANGELOG.md`, in merge order, newest first: one line per entry, `- TAG: text Pull request owner/repo#N.`, and "Contributed by @login." for an author who is not a repository collaborator. A pull request reverted by another in the same release (GitHub's `Reverts owner/repo#N` line, outside code blocks and comments) drops out with its revert. The workflow commits the file to `release/vX.Y.Z` and opens the release pull request; it never pushes to `main`. Because the workflow opens the pull request with `GITHUB_TOKEN`, a maintainer with write access approves the `pull_request` workflow runs in the merge box before the normal merge gate runs. Review checks the final text there; if `main` advances while the release pull request is open, close that pull request and delete `release/vX.Y.Z` before re-running the workflow so the notes cover everything up to the merge base. The release merges through the merge gate, and the maintainer tags the merge commit `vX.Y.Z`.

A merged pull request without a valid section stops the workflow, which names it: correct that body (it can be edited after the merge) and run the workflow again. Pull requests merged before the Changelog check existed (before flyingrobots/taskalisk#254) are listed by number and title instead, and the entries written by hand under `## Unreleased` for that period are folded into the same release. To see the section without writing anything, run `python3 scripts/release_changelog.py release --version X.Y.Z`; `--help` lists the options.

## If you contribute from a fork

- CI does not run on a first-time contributor's pull request until a maintainer approves the workflow run, so expect a short wait before checks appear.
- `main` requires signed commits. If your commits are unsigned, a maintainer squash-merges the pull request, and GitHub signs the resulting commit.
- The Changelog check reads only your pull request body from the event payload and runs the checker script from the default branch, not from your fork, so it needs no secrets and a change to the script in your branch does not change how your body is judged. Fix a failing check by editing the body; the check reruns on the edit.
- Taskalisk never counts a fork's pull request as in-flight work in its plan (the threat model's trust rules). That affects only planning, not whether your change is welcome.

## The merge gate

A pull request merges only with a Baker Street `READY` review, no unresolved review threads or open review requests, and green CI. The maintainers run the review; you do not need to run it yourself. A maintainer records the reviewer's decision on the pull request as a review receipt for its current head (the format is in [the output reference](docs/topics/output/README.md#review-receipts)); a verdict in prose alone does not count. `taskalisk gate` reports all three results at that head, and the merge records them.

## License

By contributing you agree that your contribution is licensed under the [Apache License 2.0](LICENSE).
