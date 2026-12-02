"""The committed observation bundle of this repository (flyingrobots/taskalisk#59).

`tests/fixtures/bundles/flyingrobots-taskalisk.bundle.json` was captured by the Rust binary's
`plan --capture-bundle` from flyingrobots/taskalisk, read-only. The Rust suite
(`crates/taskalisk/tests/replay.rs`) replans from it with reads disabled. Check that
nothing secret or machine-local was committed with it.

Run: python3 -m unittest discover -s tests
"""
import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "tests" / "fixtures" / "bundles" / "flyingrobots-taskalisk.bundle.json"

# GitHub token prefixes (classic, OAuth, user-to-server, server-to-server, refresh, fine-grained).
TOKEN = re.compile(r"\b(gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})")


class CommittedBundle(unittest.TestCase):
    def setUp(self):
        self.text = FIXTURE.read_text(encoding="utf-8")

    def test_it_holds_no_token_and_no_machine_local_path(self):
        self.assertIsNone(TOKEN.search(self.text))
        for local in ("/Users/", "/home/", "C:\\"):
            self.assertNotIn(local, self.text)


if __name__ == "__main__":
    unittest.main()
