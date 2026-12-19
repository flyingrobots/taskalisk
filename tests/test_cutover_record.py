"""Regression checks for the cutover record and the published-release README instructions.

These checks fail when a reader cannot follow the release builder, cannot locate
the Table 3 inputs, or is shown a refusal record that omits a code the documented
inputs emit. taskalisk/taskalisk#214.
"""

import pathlib
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
README = (ROOT / "README.md").read_text(encoding="utf-8")
CUTOVER = (ROOT / "docs/topics/output/repository-move-cutover.md").read_text(encoding="utf-8")
FIXTURES = ROOT / "tests/fixtures/live/move-cutover"

UNRETAINED_TABLE3_RUNS = (
    "01M9WHDGEXRVYVZQDFESJ3R3R8",
    "01M9WHDQ9V56Q6FDJDQ4Z9B4CX",
    "01M9WHDGGRR9PF0D3F3AGYNGDH",
)


def section(text, heading, next_heading):
    start = text.index(heading)
    end = text.index(next_heading, start + len(heading))
    return text[start:end]


def table3_rows(text):
    block = section(text, "## Offline rewrite-preflight refusals", "## Frontmatter rewrite scope")
    rows = []
    for line in block.splitlines():
        if line.startswith("| ") and not line.startswith("| Case ") and not line.startswith("| ---"):
            rows.append(line)
    return rows


class CutoverRecordTest(unittest.TestCase):
    def test_readme_published_release_build_names_unprefixed_version_and_ref(self):
        build = section(README, "## Build a release archive", "## Test the workspace")
        self.assertIn(
            "without the leading `v`",
            build,
            "README release build omits that --version has no leading v",
        )
        self.assertIn(
            "--ref",
            build,
            "README release build omits --ref for the source revision",
        )

    def test_table3_row1_names_both_emitted_refusals(self):
        rows = table3_rows(CUTOVER)
        self.assertGreaterEqual(len(rows), 1, "Table 3 has no refusal rows")
        row = rows[0]
        self.assertIn("repository_move.baseline_not_alias_intact", row)
        self.assertIn(
            "repository_move.enrolment_missing",
            row,
            "Table 3 row 1 omits repository_move.enrolment_missing",
        )
        self.assertIn("flyingrobots/taskalisk", row)

    def test_table3_inputs_are_locatable(self):
        block = section(CUTOVER, "## Offline rewrite-preflight refusals", "## Frontmatter rewrite scope")
        archive = "~/.local/share/taskalisk/archives/cutover-2026-12-15-214/"
        self.assertIn(archive, block, "Table 3 does not name the operator archive")
        for name in ("baseline.json", "after-rewrite.json", "candidate.json"):
            self.assertIn(name, block)
        for name in ("settings-after-rewrite.json", "settings-missing-peer.json"):
            self.assertIn(f"tests/fixtures/live/move-cutover/{name}", block)
            self.assertTrue((FIXTURES / name).is_file(), f"missing committed input {name}")

    def test_table3_does_not_cite_unretained_run_ids(self):
        block = section(CUTOVER, "## Offline rewrite-preflight refusals", "## Frontmatter rewrite scope")
        for run_id in UNRETAINED_TABLE3_RUNS:
            self.assertNotIn(
                run_id,
                block,
                f"Table 3 cites unretained run {run_id}",
            )


if __name__ == "__main__":
    unittest.main()
