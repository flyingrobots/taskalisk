"""Check the fixture runner's CLI and its executable boundary."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CHECK = ROOT / "scripts" / "check_mermaid.py"


class MermaidFixtureCheckTest(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name)
        self.fixtures = self.root / "golden fixtures"
        self.fixtures.mkdir()
        self.renderer = self.root / "fake-mmdc"
        self.renderer.write_text(
            "#!/usr/bin/env python3\n"
            "import argparse\n"
            "from pathlib import Path\n"
            "parser = argparse.ArgumentParser()\n"
            "parser.add_argument('-i', type=Path, required=True)\n"
            "parser.add_argument('-o', type=Path, required=True)\n"
            "parser.add_argument('-q', action='store_true')\n"
            "args = parser.parse_args()\n"
            "if 'unclosed' in args.i.read_text():\n"
            "    parser.exit(1, 'fixture syntax error\\n')\n"
            "args.o.write_text('<svg/>')\n",
            encoding="utf-8",
        )
        self.renderer.chmod(0o755)

    def run_check(self):
        return subprocess.run(
            [sys.executable, str(CHECK), "--mmdc", str(self.renderer), str(self.fixtures)],
            capture_output=True,
            text=True,
            check=False,
            timeout=10,
        )

    def test_finds_nested_diagrams_and_reports_count(self):
        nested = self.fixtures / "nested"
        nested.mkdir()
        (nested / "unused class.mmd").write_text("flowchart LR\n  classDef unused fill:red\n")
        (self.fixtures / "simple.mmd").write_text("flowchart LR\n  A --> B\n")
        (self.fixtures / "ignore.md").write_text("unclosed\n")

        result = self.run_check()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Parsed 2 of 2 Mermaid fixtures", result.stdout)

    def test_names_each_failed_fixture_and_counts_valid_files(self):
        (self.fixtures / "bad syntax.mmd").write_text("flowchart LR\n  A[unclosed\n")
        (self.fixtures / "blank.mmd").write_text(" \n")
        (self.fixtures / "valid.mmd").write_text("flowchart LR\n  A --> B\n")

        result = self.run_check()

        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("bad syntax.mmd", result.stderr)
        self.assertIn("fixture syntax error", result.stderr)
        self.assertIn("blank.mmd", result.stderr)
        self.assertIn("empty", result.stderr)
        self.assertIn("Parsed 1 of 3 Mermaid fixtures", result.stdout)

    def test_refuses_source_mermaid_would_replace_without_parsing(self):
        (self.fixtures / "oversized.mmd").write_text(
            "flowchart LR\n  A[" + "\U0001f4a1" * 25_000 + "\n",
            encoding="utf-8",
        )

        result = self.run_check()

        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("oversized.mmd", result.stderr)
        self.assertIn("50,000 UTF-16 code units", result.stderr)
        self.assertIn("Parsed 0 of 1 Mermaid fixtures", result.stdout)

    def test_empty_directory_fails(self):
        result = self.run_check()

        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("No .mmd fixtures found", result.stderr)
