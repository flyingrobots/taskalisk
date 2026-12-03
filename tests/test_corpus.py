"""Check the provenance of the corpus used by the Rust conformance tests."""

import pathlib
import shutil
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

from corpus import digest, spec  # noqa: E402

SPEC_COPY = pathlib.Path(__file__).resolve().parent / "fixtures" / "issue-dag"

# The digest of the corpus this suite checks: the issue-dag repository's corpus/DIGEST and the
# version table name the same value. A change to the corpus changes this constant in the same commit.
CORPUS_DIGEST = "sha256:4f008167c292e543961fbdd3604bfc96267323e86ce52fa37c5ccccb22674ab3"
CORPUS_3_DIGEST = "sha256:b53ae1ac40a05f9773671def9143dac4dd26ee3a06d9cd8fb1b4588c282e5a0a"
CORPUS_4_DIGEST = "sha256:a74119f32143b4e51db95971553c8efa25097c6057943ac1c3b2fdac982361ea"


class CorpusPin(unittest.TestCase):
    def test_the_vendored_corpora_match_their_pins(self) -> None:
        versions = (SPEC_COPY / "versions.md").read_text()
        for name, expected in [
            ("corpus", CORPUS_DIGEST),
            ("corpus-3", CORPUS_3_DIGEST),
            ("corpus-4", CORPUS_4_DIGEST),
        ]:
            with self.subTest(corpus=name):
                corpus = SPEC_COPY / name
                self.assertEqual(digest.corpus_digest(corpus), expected)
                self.assertEqual((corpus / digest.DIGEST_FILE).read_text().strip(), expected)
                self.assertIn(expected, versions)


class Digest(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="corpus-digest-"))
        (self.tmp / "b").mkdir()
        (self.tmp / "a.txt").write_bytes(b"one")
        (self.tmp / "b" / "c.json").write_bytes(b"{}\n")

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def test_the_digest_is_deterministic_and_ignores_the_digest_file(self):
        first = digest.corpus_digest(self.tmp)
        (self.tmp / "DIGEST").write_text("sha256:whatever\n")
        self.assertEqual(digest.corpus_digest(self.tmp), first)
        self.assertRegex(first, r"^sha256:[0-9a-f]{64}$")

    def test_the_digest_covers_paths_and_bytes(self):
        first = digest.corpus_digest(self.tmp)
        (self.tmp / "a.txt").write_bytes(b"two")
        second = digest.corpus_digest(self.tmp)
        self.assertNotEqual(first, second)
        (self.tmp / "a.txt").rename(self.tmp / "z.txt")
        self.assertNotEqual(digest.corpus_digest(self.tmp), second)

    def test_a_file_boundary_cannot_be_moved(self):
        first = digest.corpus_digest(self.tmp)
        (self.tmp / "a.txt").write_bytes(b"on")
        (self.tmp / "b" / "c.json").write_bytes(b"e{}\n")
        self.assertNotEqual(digest.corpus_digest(self.tmp), first)


class SpecLabels(unittest.TestCase):
    def test_every_rule_label_of_the_specification_is_found(self):
        labels = spec.rule_labels(SPEC_COPY)
        for label in ("C1", "C10", "M4", "L4", "V11", "V12", "P7", "A9", "N4", "D9", "D10", "X3", "G5", "K8", "B5", "T2", "W1",
                      "I5", "F4", "F5", "E6a", "OB1", "CC7", "CD1"):
            self.assertIn(label, labels)

    def test_the_differences_are_numbered_and_classified(self):
        diffs = spec.differences(SPEC_COPY)
        self.assertEqual(sorted(diffs), list(range(1, len(diffs) + 1)))
        self.assertTrue(all(c in spec.CLASSIFICATIONS for c in diffs.values()), diffs)
