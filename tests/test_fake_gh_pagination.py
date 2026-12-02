"""Check the offline GitHub edit-history pagination boundary."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

FAKE_GH = Path(__file__).resolve().with_name("fake_gh.py")


class FakeGhPaginationTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.scratch = Path(directory.name)
        self.state = {
            "issues": {
                "o/r#1": {"body": "current body", "editors": ["a", "b", "c"]}
            }
        }

    def query(self, count, after=None):
        state_path = self.scratch / "state.json"
        state_path.write_text(json.dumps(self.state), encoding="utf-8")
        query = (
            "query($owner:String!,$name:String!,$number:Int!,$after:String){"
            "repository(owner:$owner,name:$name){issue(number:$number){body "
            f"userContentEdits(after:$after, first: {count})"
            "{pageInfo{hasNextPage endCursor} nodes{editor{login __typename}}}}}}"
        )
        args = ["api", "graphql", "-f", f"query={query}", "-f", "owner=o", "-f", "name=r", "-F", "number=1"]
        if after is not None:
            args.extend(["-f", f"after={after}"])
        return subprocess.run(
            [sys.executable, str(FAKE_GH), *args],
            env=dict(os.environ, FAKE_GH_STATE=str(state_path), FAKE_GH_LOG=str(self.scratch / "calls.jsonl")),
            capture_output=True,
            text=True,
            timeout=10,
            check=False,
        )

    def test_refuses_requests_outside_github_limits(self):
        for count, error_type, message in (
            (-1, "INVALID_PAGINATION", "`first` on the `userContentEdits` connection cannot be less than zero."),
            (101, "EXCESSIVE_PAGINATION", "Requesting 101 records on the `userContentEdits` connection exceeds the `first` limit of 100 records."),
            (1000, "EXCESSIVE_PAGINATION", "Requesting 1000 records on the `userContentEdits` connection exceeds the `first` limit of 100 records."),
        ):
            with self.subTest(count=count):
                result = self.query(count)
                self.assertEqual(result.returncode, 1, result.stdout)
                issue = json.loads(result.stdout)["data"]["repository"]["issue"]
                self.assertIsNone(issue["userContentEdits"])
                self.assertEqual(issue["body"], "current body")
                error, = json.loads(result.stdout)["errors"]
                self.assertEqual(error["type"], error_type)
                self.assertEqual(error["path"], ["repository", "issue", "userContentEdits"])
                self.assertEqual(error["message"], message)
                self.assertEqual(result.stderr.strip(), f"gh: {message}")

    def test_honors_query_size_and_narrower_fixture_override(self):
        for requested, cap in ((2, None), (2, 3), (100, 2)):
            with self.subTest(requested=requested, cap=cap):
                if cap is None:
                    self.state.pop("edits_page_size", None)
                else:
                    self.state["edits_page_size"] = cap
                first = self.connection(requested)
                self.assertEqual([node["editor"]["login"] for node in first["nodes"]], ["a", "b"])
                self.assertTrue(first["pageInfo"]["hasNextPage"])
                second = self.connection(requested, after=first["pageInfo"]["endCursor"])
                self.assertEqual([node["editor"]["login"] for node in second["nodes"]], ["c"])
                self.assertFalse(second["pageInfo"]["hasNextPage"])

    def test_zero_size_returns_only_page_information(self):
        page = self.connection(0)
        self.assertEqual(page["nodes"], [])
        self.assertEqual(page["pageInfo"], {"hasNextPage": True, "endCursor": None})

    def connection(self, count, after=None):
        result = self.query(count, after)
        self.assertEqual(result.returncode, 0, result.stderr)
        return json.loads(result.stdout)["data"]["repository"]["issue"]["userContentEdits"]
