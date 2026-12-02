# Taskalisk

Taskalisk, an agent skill: compile GitHub issues into a transitively reduced
precedence DAG from their frontmatter (`docs/frontmatter-model.md`), across
repositories, rank the open frontier, and edit edges in frontmatter. The skill itself is in
`skills/taskalisk/`. Install it from a release (below), not by linking a working
checkout.

A second skill, `skills/taskalisk-execute/`, is the procedure for executing a compiled
frontier: coordinator-assigned dispatch, draft pull request first, a fresh-context
Baker Street review, and a strict merge gate. It is a written specification, not an
executor, and it is not part of the release ZIP yet.

Repositories are public, so anyone can file an issue or a fork PR. The threat
model and the binding security policy are in `docs/threat-model.md`; the
compiler applies its trust gate on every run.

## Build and run

Build from an approved source revision. Live planning uses `gh` and `git`.

```sh
cargo build --release --locked -p taskalisk
target/release/taskalisk plan --repo . --human
```

Use `cargo install --path crates/taskalisk --locked` from the source checkout to
put the binary on PATH for the skill.

- `plan` compiles and ranks the backlog, proposes a resource-aware batch,
  and can render a roadmap or a Mermaid diagram.
- `plan --capture-bundle` saves the observations and evaluation record.
  `plan --offline --from-bundle FILE` or `--from-record FILE` replays the plan.
- `doctor --bundle FILE` groups findings by issue offline. With `--strict`,
  warnings fail the check.
- `edit` validates and applies one prerequisite edit, then replans.

Output defaults to versioned [Parley](https://github.com/flyingrobots/parley)
JSON Lines. Pass `--human` for prose or use a command's `--help` for its
schemas. Receipts live in `.parley/receipts/`. See the
[output contract](docs/topics/output/README.md) for flags and exit statuses.

## Install a release

Set `version` to the tag of a release that uses the Rust CLI. The skill ZIP
holds the instructions, schemas, issue templates, frontmatter and threat
models, license, and checksums. Install the Rust binary from the source
revision approved for your skill release.

```sh
gh release download "$version" --repo flyingrobots/taskalisk --pattern "taskalisk-${version}.zip" --pattern SHA256SUMS
shasum -a 256 -c SHA256SUMS
unzip "taskalisk-${version}.zip" -d ~/.agents/skills
(cd ~/.agents/skills/taskalisk && shasum -a 256 -c SHA256SUMS)
```

Use your agent host's skills folder in place of `~/.agents/skills`. Move an
existing `taskalisk/` folder aside before installing a newer release.

## Build a release

```sh
python3 scripts/build_skill_release.py --version "${version#v}" --ref "$version" --out ".runs/release-$version"
```

The builder packages the files tracked under `skills/taskalisk/` at the
committed revision `--ref` (default `HEAD`), read from Git rather than the
working folder. Untracked, ignored and uncommitted files never enter a
release, and a checkout without symlink support builds the same archive.
Each link in `skills/taskalisk/references/` is replaced by the tracked
document it names in `docs/`. A link that leaves the repository, names an
untracked file or names another link is refused. An existing output
directory is never overwritten, and a failed build leaves none behind. The
same revision always gives identical archive bytes.

`skills/taskalisk/references/` holds symlinks, and `skills/taskalisk/LICENSE`
and `NOTICE` are symlinks to the files at the root. A checkout made without
symlink support, such as Git for Windows by default, shows them as one-line
files naming their targets; read `docs/` directly there. Release archives
always contain the documents themselves.

## Test

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
python3 -m unittest discover -s tests
```

The Rust tests use the pinned issue-dag conformance corpus and saved
compatibility fixtures. CLI integration tests use `git` 2.36 or later
and `python3` for the fake `gh` and the independent Parley validator. The
skill's ranked-frontier integration test also uses `jq`.
The Python suite checks repository tooling, schemas and fixture provenance.

Run the opt-in, read-only live check with an authenticated `gh`:

```sh
TASKALISK_LIVE_CHECKOUT="$PWD" cargo test --locked -p taskalisk --test live -- --ignored
```

The wall-clock bounds of large graphs are not in the default suite, because a loaded machine would
fail them. CI runs them in a job of their own, in a release build:

```sh
cargo test --workspace --locked --release -- --list perf_ > perf-listed.log 2>&1
cargo test --workspace --locked --release -- --ignored perf_ 2>&1 | tee perf.log
python3 scripts/check_perf_tests.py perf-listed.log perf.log
```

The check fails unless every `perf_` test that exists passed. A bound is a test named `perf_` and
marked `#[ignore = "wall-clock bound; ..."]`. The offline suite fails when the name and the mark
disagree.

## License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE). The test-only Parley
validator, `tests/vendor/parley/parley_emit.py`, is Apache-2.0 under its own
`parley_emit.LICENSE` and `parley_emit.NOTICE` beside it.
