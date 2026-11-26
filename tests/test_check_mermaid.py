"""`scripts/check_mermaid.py`, the opt-in Mermaid CLI parse of the golden diagrams (decision D21).

The real check needs `mmdc` and a browser, so it is never run by CI or by this suite: these tests
run the script against a fake `mmdc` on `PATH`, and assert that no workflow calls it.
"""
import os
import pathlib
import shutil
import stat
import subprocess
import sys
import tempfile
import textwrap
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "check_mermaid.py"

# A fake mmdc: it logs each input, and fails any input whose text holds BROKEN.
FAKE_MMDC = textwrap.dedent(
    """\
    #!{python}
    import sys
    args = sys.argv[1:]
    source = args[args.index("-i") + 1]
    with open({log!r}, "a") as log:
        log.write(" ".join(args) + "\\n")
    text = open(source, encoding="utf-8").read()
    if "BROKEN" in text:
        print("Error: Parse error on line 2", file=sys.stderr)
        sys.exit(1)
    if "HEAVY" in text and text.count("```mermaid") > 1:
        print("FATAL ERROR: JavaScript heap out of memory", file=sys.stderr)
        sys.exit(134)
    """
)


class CheckMermaid(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp())
        self.bin = self.tmp / "bin"
        self.bin.mkdir()
        self.views = self.tmp / "views"
        (self.views / "rust").mkdir(parents=True)
        (self.views / "python").mkdir()
        self.log = self.tmp / "mmdc.log"

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def fake_mmdc(self):
        path = self.bin / "mmdc"
        path.write_text(FAKE_MMDC.format(python=sys.executable, log=str(self.log)))
        path.chmod(path.stat().st_mode | stat.S_IXUSR)

    def diagram(self, name, text="flowchart TD\n  A --> B"):
        path = self.views / name
        path.write_text(text)
        return path

    def run_script(self, env=None):
        full = {"PATH": str(self.bin), "TASKALISK_MERMAID_VIEWS": str(self.views)}
        full.update(env or {})
        return subprocess.run([sys.executable, str(SCRIPT)], capture_output=True, text=True, env=full)

    def calls(self):
        return self.log.read_text().splitlines() if self.log.exists() else []

    def test_without_mmdc_it_says_how_to_install_it_and_exits_2(self):
        self.diagram("rust/a.status.mmd")
        p = self.run_script()
        self.assertEqual(p.returncode, 2, p.stderr)
        self.assertIn("npm install -g @mermaid-js/mermaid-cli", p.stderr)

    def test_every_diagram_is_parsed_in_one_batch(self):
        self.fake_mmdc()
        for name in ("rust/a.status.mmd", "rust/b--titles.status.mmd", "python/a--titles.mermaid.mmd"):
            self.diagram(name)
        self.diagram("python/a.roadmap.md", "not a diagram")
        p = self.run_script()
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(len(self.calls()), 1, self.calls())
        self.assertIn("3 diagram(s) parse", p.stdout)

    def test_a_failure_names_the_first_file_that_does_not_parse(self):
        self.fake_mmdc()
        self.diagram("rust/a.status.mmd")
        self.diagram("rust/b.status.mmd", "flowchart TD\n  BROKEN")
        self.diagram("rust/c.status.mmd", "flowchart TD\n  BROKEN")
        p = self.run_script()
        self.assertEqual(p.returncode, 1, p.stderr)
        self.assertIn("rust/b.status.mmd", p.stderr)
        self.assertNotIn("rust/c.status.mmd", p.stderr)
        self.assertIn("Parse error", p.stderr)

    def test_the_diagrams_are_parsed_in_bounded_batches(self):
        # One mmdc holding every golden diagram runs out of memory: 50 diagrams per batch.
        self.fake_mmdc()
        for i in range(120):
            self.diagram(f"rust/d{i:03}.status.mmd")
        p = self.run_script()
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(len(self.calls()), 3, self.calls())
        self.assertIn("120 diagram(s) parse", p.stdout)

    def test_a_batch_that_fails_while_each_file_parses_shows_the_batchs_error(self):
        self.fake_mmdc()
        self.diagram("rust/a.status.mmd", "flowchart TD\n  HEAVY")
        self.diagram("rust/b.status.mmd")
        p = self.run_script()
        self.assertEqual(p.returncode, 1, p.stderr)
        self.assertIn("every diagram in it parses alone", p.stderr)
        self.assertIn("heap out of memory", p.stderr)

    def test_the_chrome_config_is_passed_to_mmdc(self):
        self.fake_mmdc()
        self.diagram("rust/a.status.mmd")
        config = self.tmp / "puppeteer.json"
        config.write_text("{}")
        p = self.run_script({"TASKALISK_MERMAID_PUPPETEER_CONFIG": str(config)})
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn(f"-p {config}", self.calls()[0])

    def test_no_diagrams_is_a_failure_not_a_pass(self):
        self.fake_mmdc()
        p = self.run_script()
        self.assertEqual(p.returncode, 1, p.stderr)


class NeverInCi(unittest.TestCase):
    def test_no_workflow_calls_the_check(self):
        for workflow in (ROOT / ".github" / "workflows").glob("*.y*ml"):
            self.assertNotIn("check_mermaid", workflow.read_text(), workflow.name)


if __name__ == "__main__":
    unittest.main()
