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


def renderer_error(renderer: str, fixture: Path, output: Path) -> str | None:
    if not fixture.read_bytes().strip():
        return "empty diagram"
    result = subprocess.run(
        [renderer, "-q", "-i", str(fixture), "-o", str(output)],
        capture_output=True,
        text=True,
        errors="replace",
        check=False,
    )
    if result.returncode:
        return result.stderr.strip() or f"mmdc exited {result.returncode}"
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
                    print(f"  {line}", file=sys.stderr)

    print(f"Parsed {passed} of {len(diagrams)} Mermaid fixtures.")
    return int(passed != len(diagrams))


if __name__ == "__main__":
    sys.exit(main())
