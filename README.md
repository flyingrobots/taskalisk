# Taskalisk

Taskalisk, an agent skill: compile GitHub issues into a transitively reduced
precedence DAG from their frontmatter (`docs/frontmatter-model.md`), across
repositories, rank the open frontier, and edit edges in frontmatter. The skill itself is in
`skills/taskalisk/`. Install it from a release (below), not by linking a working
checkout.

A second skill, `skills/taskalisk-execute/`, is the procedure for executing a compiled
frontier: coordinator-assigned dispatch, draft pull request first, a fresh-context
Baker Street review, and a strict merge gate. It is a written specification, not an
executor. New release ZIPs package both skills.

Repositories are public, so anyone can file an issue or a fork PR. The threat
model and the binding security policy are in `docs/threat-model.md`; the
compiler applies its trust gate on every run.

## Build and run

Build from an approved source revision. Live planning uses `gh` and `git`.

```sh
cargo build --release --locked -p taskalisk
target/release/taskalisk plan --repo . --human
```

A live plan reads `.taskalisk/scope.toml` from GitHub at this repository's
default-branch commit. This repository's published list names
`flyingrobots/baker-street`. The working-tree copy is never authority. A
missing published file keeps the home owner, and `--trust-owner` or
`--trust-repo` can widen one run.

Use `cargo install --path crates/taskalisk --locked` from the source checkout to
put the binary on PATH for the skill.

- `plan` compiles and ranks the backlog, proposes a resource-aware batch,
  and can render a roadmap or a Mermaid diagram.
- `plan --capture-bundle` saves the observations and evaluation record.
  `plan --offline --from-bundle FILE` or `--from-record FILE` replays the plan.
- `doctor` groups live GitHub findings by issue. Use `doctor --bundle FILE` to check saved observations offline. With `--strict`, warnings fail the check.
- `edit` validates and applies one prerequisite edit, then replans.

Output defaults to versioned [Parley](https://github.com/flyingrobots/parley)
JSON Lines. Pass `--human` for prose or use a command's `--help` for its
schemas. Receipts live in `.parley/receipts/`. See the
[output contract](docs/topics/output/README.md) for flags and exit statuses.

## Install a release

Set `version` to the release tag. New release ZIPs contain `taskalisk/`
and `taskalisk-execute/`. Each folder includes its own `LICENSE`, `NOTICE`
and per-file `SHA256SUMS`. For Rust releases, build and install the binary
from the same source revision as the ZIP so `taskalisk` is on PATH.

For a two-skill ZIP, run the checks in an empty staging directory:

```sh
(
  set -eu
  gh release download "$version" --repo flyingrobots/taskalisk --pattern "taskalisk-${version}.zip" --pattern SHA256SUMS
  shasum -a 256 -c SHA256SUMS
  unzip "taskalisk-${version}.zip" -d verified-skills
  (cd verified-skills/taskalisk && shasum -a 256 -c SHA256SUMS)
  (cd verified-skills/taskalisk-execute && shasum -a 256 -c SHA256SUMS)
)
```

After the checks pass, move the verified folders into your agent host's
skills directory. Move any existing copies aside first. With agent-hub,
pass each verified skill directory separately to `sync-agents --skill`.
For an existing canonical copy, save local edits and use `--force-skill`.

Published ZIPs through v2.1.2 contain only `taskalisk/`. For those ZIPs,
omit the executor checksum command and install just `taskalisk/`.

## Build a release

From the source checkout, build a local archive for verification:

```sh
python3 scripts/build_skill_release.py --version 0.0.0-local --out .runs/release-local
```

For a new published release, pass its version without the leading `v` and
use `--ref` to select its source commit or tag. To reproduce an existing
release, use the builder from that release's tag.

The builder packages the files tracked under `skills/taskalisk/` and
`skills/taskalisk-execute/` at the committed revision `--ref` (default
`HEAD`). Each skill must have a tracked `SKILL.md`, `LICENSE`, and `NOTICE`.
The builder refuses revisions that lack any of these files, including
published tags through v2.1.2. Untracked, ignored and uncommitted files
never enter a release. A checkout without symlink support produces the
same archive.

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

The Mermaid CI job parses every committed `.mmd` in
`tests/fixtures/render/views/` with a pinned Mermaid CLI and browser. To
run the same check locally, install the versions in the
[test workflow](.github/workflows/test.yml) and run
`python3 scripts/check_mermaid.py --mmdc /path/to/mmdc`. The script prints
the number of passing diagrams and names any failures.
See [the toolchain decision](docs/decisions/0014-parse-golden-mermaid-diagrams-in-ci.md).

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
