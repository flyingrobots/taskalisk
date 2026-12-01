# Taskalisk

Taskalisk, an agent skill: compile GitHub issues into a transitively reduced
precedence DAG from their frontmatter (`docs/frontmatter-model.md`), across
repositories, rank the open frontier, and edit edges in frontmatter. The skill itself is in
`skills/taskalisk/`. Install it from a release (below), not by linking a working
checkout.

A second skill, `skills/taskalisk-execute/`, is the procedure for executing a compiled
frontier: coordinator-assigned dispatch, draft pull request first, a fresh-context
Baker Street review, and a strict merge gate. It is a written specification, not an
executor. The release ZIP holds both skills.

Repositories are public, so anyone can file an issue or a fork PR. The threat
model and the binding security policy are in `docs/threat-model.md`; the
compiler applies its trust gate on every run.

## Output

Every line the compiler prints, on stdout and stderr, is JSON under a declared,
separately versioned schema, written through the vendored
[Parley](https://github.com/flyingrobots/parley) writer: the plan summary
first, then the ranked frontier, then the batch and the detail. Add `--human`
for a table, `--schema` for every message's schema. Each run leaves a receipt
in `.parley/receipts/` (ignored by git). The contract is
`docs/topics/output/README.md`; what changed from 1.x is in `CHANGELOG.md`.

## The Rust binary

The Rust rebuild has a binary beside the Python compiler; the skill still runs the Python.
Build it and plan a checkout's backlog:

```sh
cargo build --release --locked
target/release/taskalisk plan --repo ~/git/taskalisk
```

`plan` reads through `gh` and `git` as the Python does and writes the same lines under the same
contract, with a receipt in `.parley/receipts/` of the working directory. It takes `--repo`,
`--root`, `--sem-capacity`, `--trust`, `--trust-owner`, `--trust-repo`, `--trust-codeowners`,
`--emit-roadmap`, `--emit-mermaid` (the status-coloured diagram with its legend), `--human` and
`--help`; any other flag, and the `verify` and `inventory` commands, exits 3
until the binary supports it. Where the Python writer would move a receipt to the state directory,
the binary refuses to start (exit 3): when `.parley` cannot be written, when the working
directory's path holds a token's value, or when a `.parley/.gitignore` you wrote would let
`git add` stage a receipt (it has no line `*`, or a `!` negation that can re-include `receipts/`). Symlinks are followed, as
the Python follows them: `.parley`, its `receipts/` and `--repo` may be links, and every file the
binary writes is created new, never written through an existing one. Its other differences from
the Python are listed under *The Rust binary* in `docs/topics/output/README.md`.

`doctor` prints every finding of a recorded observation bundle (one that
`plan --capture-bundle` wrote), grouped by issue, without reading `gh` or `git`:

```sh
target/release/taskalisk doctor --bundle .parley/receipts/<run>/bundle.json --human
```

It exits 0 with no error finding, 1 with one, and 2 when the bundle cannot be read; `--strict`
counts a warning as an error. Each run writes a receipt under `.parley/receipts/` and keeps the
newest 50, so copy a bundle you want to keep out of that directory. Its lines and statuses are under *doctor* in
`docs/topics/output/README.md`; the finding codes are in `docs/topics/findings/README.md`.

## Install a release

Each release has `taskalisk-v<version>.zip` and `SHA256SUMS`. The ZIP holds one
folder per skill. `taskalisk/` has the skill, its compiler, and the bundled
frontmatter and threat models in `references/`. `taskalisk-execute/` has the
execution procedure. Each folder has `LICENSE`, `NOTICE` and a per-file
`SHA256SUMS`.

```sh
gh release download v1.0.0 --repo flyingrobots/taskalisk --pattern 'taskalisk-v1.0.0.zip' --pattern SHA256SUMS
shasum -a 256 -c SHA256SUMS
unzip taskalisk-v1.0.0.zip -d ~/.agents/skills
(cd ~/.agents/skills/taskalisk && shasum -a 256 -c SHA256SUMS)
(cd ~/.agents/skills/taskalisk-execute && shasum -a 256 -c SHA256SUMS)
```

Use your agent host's skills folder in place of `~/.agents/skills`. Move the
existing `taskalisk/` and `taskalisk-execute/` folders aside before installing
a newer release. Releases up to v2.1.2 hold only `taskalisk/`; leave out the
`taskalisk-execute` check for those.

## Build a release

```sh
python3 scripts/build_skill_release.py --version <version> --ref v<version> --out .runs/release-v<version>
```

The builder packages the files tracked under `skills/taskalisk/` and
`skills/taskalisk-execute/` at the committed revision `--ref` (default
`HEAD`), read from Git rather than the working folder. A revision that lacks
either skill's `SKILL.md` is refused, which includes every tag up to v2.1.2:
rebuild one of those with the builder at that tag. Untracked, ignored and uncommitted files never enter a
release, and a checkout without symlink support builds the same archive.
Each link in a skill's folder is replaced by the tracked file it names, such
as a document in `docs/`. A link that leaves the repository, names an
untracked file or names another link is refused. An existing output
directory is never overwritten, and a failed build leaves none behind. The
same revision always gives identical archive bytes.

`skills/taskalisk/references/` holds symlinks, and `LICENSE` and `NOTICE` in
each skill's folder are symlinks to the files at the root. A checkout made without
symlink support, such as Git for Windows by default, shows them as one-line
files naming their targets; read `docs/` directly there. Release archives
always contain the documents themselves.

## Test

```sh
python3 -m unittest discover -s tests
```

The tests run offline. `tests/fake_gh.py` stands in for `gh` and logs every
call, so a test can check which repository each request went to. Every run in
the suite has each of its lines validated against its schema, and
`tests/fixtures/golden/` holds the 1.x output the lines must reconstruct.

The Rust rebuild ([decision 0001](docs/decisions/0001-rust-issue-dag-contract.md)) is a Cargo
workspace at the repository root. `crates/issue-dag-core` reads and validates `issue-dag/2`
documents and plans the graph and readiness over recorded observations, with no I/O;
`crates/issue-dag-bundle` reads an observation bundle into it. Together they run every document
and graph case of the vendored corpus. `issue-dag-bundle` also writes the evaluation record of a
run (`taskalisk-evaluation/1`: the bundle, the evaluator and the result) and replays a record
offline; replay is unavailable unless the record retains the complete bundle. `crates/issue-dag-gh` answers the same observations from
GitHub through the `gh` command line, failing closed; its tests run against `tests/fake_gh.py`,
never GitHub. `crates/issue-dag-git` answers the core's
`LocalRepository` port (branches, worktrees, ahead/behind) by running `git`; its tests build
temporary repositories, so `git` 2.36 or later must be on `PATH`. A path that is not a
repository's top level, or a `git` call that fails, is an error, never an empty answer. The
adapter only reads, and turns off a configured `core.fsmonitor` command; a clean filter
(`filter.<driver>.clean`) the user configured can still run during `status` when a file's stat
data changed, with the same trust as the user's own `git status`, because a clone cannot set one.
`crates/taskalisk` renders a plan to the skill's lines and is the `taskalisk` binary; its tests run
the binary against `tests/fake_gh.py` and temporary repositories, plan the same backlog with the
Python for comparison, and validate every line with the vendored writer's checker, so they need
`python3` as well. `crates/taskalisk/tests/live.rs` plans a real checkout (opt-in, read-only:
`TASKALISK_LIVE_CHECKOUT=<checkout> cargo test -p taskalisk --test live -- --ignored`).
The toolchain is pinned in `rust-toolchain.toml`, and CI runs the same three
checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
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

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE). The vendored Parley
writer, `skills/taskalisk/scripts/parley_emit.py`, is Apache-2.0 under its own
`parley_emit.LICENSE` and `parley_emit.NOTICE` beside it.
