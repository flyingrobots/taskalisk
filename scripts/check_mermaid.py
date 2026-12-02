#!/usr/bin/env python3
"""Render each golden Mermaid fixture with mmdc and report any failures."""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT_FIXTURES = Path(__file__).resolve().parents[1] / "tests/fixtures/render/views"
# Beyond this default, Mermaid can render a fallback SVG without parsing the input.
MAX_TEXT_UNITS = 50_000


def renderer_error(renderer: str, fixture: Path, output: Path) -> str | None:
    try:
        source = fixture.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        return "expected UTF-8 source"
    if not source.strip():
        return "empty diagram"
    if len(source.encode("utf-16-le")) // 2 > MAX_TEXT_UNITS:
        return f"source exceeds Mermaid's {MAX_TEXT_UNITS:,} UTF-16 code units for parsing"
    with tempfile.TemporaryFile() as diagnostics:
        result = subprocess.run(
            [renderer, "-q", "-i", str(fixture.resolve()), "-o", str(output)],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=diagnostics,
            check=False,
        )
        if result.returncode:
            diagnostics.seek(0)
            detail = diagnostics.read(4096).decode("utf-8", errors="replace").strip()
            return detail or f"mmdc exited {result.returncode}"
    if not output.is_file():
        return "mmdc produced no SVG"
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixtures", nargs="?", type=Path, default=DEFAULT_FIXTURES)
    parser.add_argument("--mmdc", default="mmdc", help="Mermaid CLI executable")
    args = parser.parse_args()

    fixtures = args.fixtures
    diagrams = sorted(path for path in fixtures.rglob("*.mmd") if path.is_file())
    if not diagrams:
        print(f"No .mmd fixtures found in {str(fixtures)!r}.", file=sys.stderr)
        return 1
    renderer = shutil.which(args.mmdc)
    if renderer is None:
        print(f"Mermaid CLI executable {args.mmdc!r} was not found.", file=sys.stderr)
        return 1

    passed = 0
    with tempfile.TemporaryDirectory() as directory:
        for index, diagram in enumerate(diagrams):
            output = Path(directory) / f"{index}.svg"
            try:
                problem = renderer_error(renderer, diagram, output)
            except OSError as error:
                problem = str(error)
            if problem is None:
                passed += 1
            else:
                print(f"Failed fixture {str(diagram.relative_to(fixtures))!r}", file=sys.stderr)
                for line in problem.splitlines():
                    print(f"  mmdc: {line}", file=sys.stderr)

    print(f"Parsed {passed} of {len(diagrams)} Mermaid fixtures.")
    return int(passed != len(diagrams))


if __name__ == "__main__":
    sys.exit(main())
