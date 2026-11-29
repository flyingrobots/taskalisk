"""The Parley schemas the Rust binary's `--help` names are the vendored writer's, byte for byte.

`crates/taskalisk/schemas/` holds copies of the two writer schemas a `plan --help` describes
(`parley.error` and `parley.startup.failed`), because the binary cannot read them from the Python
writer. This fails when a copy differs from the text `parley_emit.py` embeds.
"""
import hashlib
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "skills" / "taskalisk" / "scripts"))

import parley_emit as pe  # noqa: E402
import parley_lines as pl  # noqa: E402

COPIES = ROOT / "crates" / "taskalisk" / "schemas"


class BinaryOnlySchemas(unittest.TestCase):
    """Decision D22: `skills/taskalisk/schemas/binary/` holds the schemas only the Rust binary writes.

    Every schema there is one the binary embeds (`include_str!` from `crates/taskalisk/src/`), and
    no Python command lists it under `--schema`; it folds into the top level at the cutover (#32).
    A schema is its id at its version: the directory may hold a later version of a message the
    Python writes at an earlier one (`taskalisk.rendering` 1.1.0, beside the Python's 1.0.0).
    """

    def test_every_binary_schema_is_written_by_the_binary_and_listed_by_no_python_command(self):
        binary = ROOT / "skills" / "taskalisk" / "schemas" / "binary"
        files = sorted(p.name for p in binary.glob("*.schema.json"))
        self.assertTrue(files, "no binary-only schema")
        sources = "".join(p.read_text(encoding="utf-8") for p in (ROOT / "crates" / "taskalisk" / "src").glob("*.rs"))
        embedded = set(re.findall(r'include_str!\("[./]*skills/taskalisk/schemas/binary/([^"]+)"\)', sources))
        self.assertEqual(set(files), embedded, "a binary-only schema the binary does not embed, or the reverse")
        with tempfile.TemporaryDirectory() as cwd:
            p = subprocess.run([sys.executable, str(ROOT / "skills" / "taskalisk" / "scripts" / "taskalisk.py"), "--schema"],
                               cwd=cwd, capture_output=True, text=True)
        self.assertEqual(p.returncode, 0, p.stderr)
        described = [json.loads(line) for line in p.stdout.splitlines() if '"parley.schema"' in line]
        listed = {(line.get("id"), line.get("version")) for line in described}
        self.assertIn(("taskalisk.rendering", "1.0.0"), listed, "the Python lists its schemas with their versions")
        for name in files:
            doc = json.loads((binary / name).read_text(encoding="utf-8"))
            ref = doc["properties"]["_schema"]["properties"]
            schema_id, version = ref["id"]["const"], ref["version"]["const"]
            self.assertEqual(name, f"{schema_id}.schema.json")
            self.assertNotIn((schema_id, version), listed, f"{schema_id} {version} is listed by a Python command")


# The SHA-256 of each schema file as release 2.0.0 shipped it, the first release to name them
# (`git show v2.0.0:skills/taskalisk/schemas/<name> | shasum -a 256`).
RELEASED = {
    "taskalisk.batch.schema.json": "0877b385e61842f11632dfc97a1b1b4619f567754b8fe1756e18b514cc0b2e77",
    "taskalisk.edge.schema.json": "5e8a18e1f79b0cd5fb20a96320edf275e4c9ab05a675979d3b0015ac0fd36a00",
    "taskalisk.edge_edit.schema.json": "99c755ee94d373c650d0e0a2a8d6d4c2e34132e56af31ca59fea0ecca362535c",
    "taskalisk.finding.schema.json": "47d5764ccb8ee1f374ba794e767c22cd548b4fb44040c0da23f1a37cda1d6294",
    "taskalisk.frontier_change.schema.json": "d3bd5f31a0e04820bc3e6c68094944035f0d7b382a7e3d1aea24e6361cf8bfb1",
    "taskalisk.frontier_node.schema.json": "3224a8915effe475325374849e92fe7a5fe926d5b499d9450b85645ba02667f4",
    "taskalisk.inventory.branch.schema.json": "ebe475649f27b7b358ca37df644e81830ad9fa342da0d0a3bbe60f10165c6f4f",
    "taskalisk.inventory.issue.schema.json": "d5dd96cd3fbfe660a87f5f5489ad4347ad84e5d7aa2e929e922d57042c697d3a",
    "taskalisk.inventory.pull_request.schema.json": "faab4b1f943065ba0b94f9f4f43bbde73cb540066855a075cf9cb65ad6e67159",
    "taskalisk.inventory.summary.schema.json": "ccb28e6161a052ddbbdde926defb7cc6ed3df2b77a0ad3cd3ede55d38e0b09d2",
    "taskalisk.inventory.worktree.schema.json": "af17492b5464dfdd61abc6815f25f73c3d217849abd55e84cf26bdf55a37b9db",
    "taskalisk.node.schema.json": "078700f4918ca4c8779ea8ea7a8cad0f030cdcb6f79ec66a949bff9b4db41471",
    "taskalisk.plan.schema.json": "90b5a27f904e367e89e2e089d5c88018c20707cc5e1cc4781f9fc01f4ac59b98",
    "taskalisk.rendering.schema.json": "3f1d509ebf768dd006720ccaa6b6f260e3129a5fa6c109ed85cd9b7459e79c67",
    "taskalisk.wave.schema.json": "90a495125ff81af1f7f82cfcb130244108f81a0e44bd860e789eb87d5a4e4bb8",
}


class ReleasedSchemas(unittest.TestCase):
    """Decision 0002, item 2: a change to a message after its first release is a new schema version,
    never an edit in place."""

    def test_each_schema_release_2_0_0_named_is_as_it_shipped(self):
        top = ROOT / "skills" / "taskalisk" / "schemas"
        changed = [name for name, digest in RELEASED.items()
                   if hashlib.sha256((top / name).read_bytes()).hexdigest() != digest]
        self.assertEqual(changed, [], "a released schema was edited in place: issue a new version instead")
        self.assertEqual(len(RELEASED), 15)

    def test_a_rendering_line_with_a_legend_validates_at_1_1_0(self):
        line = {"event": "rendering", "t": 0, "seq": 1, "run": "r", "format": "mermaid", "text": "flowchart TD",
                "legend": "**Legend:** green = open.", "_schema": {"id": "taskalisk.rendering", "version": "1.1.0"}}
        result = pe.validate_line(line, pl.ALL_SCHEMAS)
        self.assertTrue(result.ok, (result.errors, result.unsupported))
        self.assertEqual(pl.ALL_SCHEMAS[("taskalisk.rendering", "1.1.0")]["properties"]["legend"]["type"], "string")

    def test_a_legend_that_is_not_text_does_not_validate_at_1_1_0(self):
        line = {"event": "rendering", "t": 0, "seq": 1, "run": "r", "format": "mermaid", "text": "flowchart TD",
                "legend": 1, "_schema": {"id": "taskalisk.rendering", "version": "1.1.0"}}
        self.assertFalse(pe.validate_line(line, pl.ALL_SCHEMAS).ok)


class BinarySchemas(unittest.TestCase):
    def test_each_copy_is_the_writers_text(self):
        names = sorted(p.name for p in COPIES.glob("*.schema.json"))
        self.assertEqual(names, ["parley.error.schema.json", "parley.startup.failed.schema.json"])
        for name in names:
            self.assertEqual((COPIES / name).read_text(encoding="utf-8"), pe._SCHEMA_TEXT[name], name)


if __name__ == "__main__":
    unittest.main()
