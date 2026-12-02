"""Load versioned schemas and parse output for the independent Parley checker."""

import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCHEMA_DIR = ROOT / "skills" / "taskalisk" / "schemas"
VENDOR_DIR = ROOT / "tests" / "vendor" / "parley"
sys.path.insert(0, str(VENDOR_DIR))

import parley_emit as pe  # noqa: E402


ALL_SCHEMAS = {}
for path in sorted(SCHEMA_DIR.rglob("*.schema.json")):
    doc = json.loads(path.read_text(encoding="utf-8"))
    properties = doc["properties"]["_schema"]["properties"]
    key = properties["id"]["const"], properties["version"]["const"]
    if key in ALL_SCHEMAS:
        raise ValueError(f"{path} duplicates schema {key}")
    ALL_SCHEMAS[key] = doc


def parse(text, stream):
    """Every line of a stream as a JSON object; anything else is a contract failure."""
    lines = []
    # split on "\n" only: str.splitlines() also breaks on U+0085, U+2028 and U+2029, which may sit inside a JSON string
    for n, raw in enumerate(text.removesuffix("\n").split("\n") if text else [], 1):
        try:
            obj = json.loads(raw)
        except json.JSONDecodeError as exc:
            raise AssertionError(f"{stream} line {n} is not JSON ({exc}): {raw[:300]!r}")
        if not isinstance(obj, dict):
            raise AssertionError(f"{stream} line {n} is not a JSON object: {raw[:300]!r}")
        lines.append(obj)
    if text and not text.endswith("\n"):
        raise AssertionError(f"{stream} ends without a newline")
    return lines
