#!/usr/bin/env python3
"""Parse every golden Mermaid diagram with Mermaid CLI (`mmdc`): an opt-in check (decision D21).

Every `*.mmd` under `tests/fixtures/render/views/` is parsed. That covers the status-coloured
diagrams the Rust renderer writes (`rust/*.status.mmd`) and the Python's flowcharts
(`python/*.mermaid.mmd`), including the fixtures whose titles attack the views (`*--titles*`).
Run it before any change to a view lands (flyingrobots/taskalisk#68). The golden files themselves
are pinned by `cargo test`; this check proves that Mermaid reads them.

It needs `mmdc` and a browser, so CI and the default test suites never run it
(`tests/test_check_mermaid.py` runs it against a fake `mmdc` and asserts that no workflow calls it).
`mmdc` runs headless Chrome through Puppeteer. To use a Chrome that is already installed instead of
downloading one, set TASKALISK_MERMAID_PUPPETEER_CONFIG to a Puppeteer config file, for example
`{"executablePath": "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"}`.

The diagrams are parsed in batches of BATCH, in sorted order: one `mmdc` holding all of them runs
out of memory. When a batch fails, each of its files is parsed alone and the first failure is
named; when every file in it parses alone, the batch's own error is shown.

Usage: python3 scripts/check_mermaid.py   (exit 0: every diagram parses; 1: one does not, or there
are none; 2: mmdc is not installed)
"""
from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import List, Optional

ROOT = Path(__file__).resolve().parents[1]
VIEWS = Path(os.environ.get("TASKALISK_MERMAID_VIEWS", ROOT / "tests" / "fixtures" / "render" / "views"))
CONFIG = os.environ.get("TASKALISK_MERMAID_PUPPETEER_CONFIG")
# Diagrams per mmdc run: 284 in one run exhausted Node's heap; 144 did not.
BATCH = 50
INSTALL = (
    "check_mermaid: mmdc (Mermaid CLI) is not on PATH. Install it with\n"
    "  npm install -g @mermaid-js/mermaid-cli\n"
    "or `brew install mermaid-cli`. If Puppeteer cannot find a browser, set\n"
    "TASKALISK_MERMAID_PUPPETEER_CONFIG to a Puppeteer config naming one (see this script's docstring)."
)


def parse(mmdc: str, source: Path, work: Path) -> subprocess.CompletedProcess:
    """mmdc rendering `source` into `work`: its exit status says whether the text parses."""
    args = [mmdc, "-q", "-i", str(source), "-o", str(work / (source.stem + ".out.md"))]
    if CONFIG:
        args += ["-p", CONFIG]
    return subprocess.run(args, capture_output=True, text=True)


def fenced(paths: List[Path], work: Path, name: str) -> Path:
    """One Markdown file holding each diagram in a `mermaid` fence, which mmdc renders one by one."""
    target = work / name
    target.write_text("".join(f"```mermaid\n{p.read_text(encoding='utf-8')}\n```\n\n" for p in paths),
                      encoding="utf-8")
    return target


def first_failure(mmdc: str, paths: List[Path], work: Path) -> Optional[tuple]:
    for i, path in enumerate(paths):
        result = parse(mmdc, fenced([path], work, f"one-{i}.md"), work)
        if result.returncode != 0:
            return path, result
    return None


def main() -> int:
    mmdc = shutil.which("mmdc")
    if mmdc is None:
        print(INSTALL, file=sys.stderr)
        return 2
    paths = sorted(VIEWS.rglob("*.mmd"))
    if not paths:
        print(f"check_mermaid: no diagram under {VIEWS}", file=sys.stderr)
        return 1
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        for start in range(0, len(paths), BATCH):
            batch = paths[start:start + BATCH]
            result = parse(mmdc, fenced(batch, work, f"batch-{start}.md"), work)
            if result.returncode == 0:
                continue
            found = first_failure(mmdc, batch, work)
            if found is None:
                print(f"check_mermaid: the batch from {batch[0].relative_to(VIEWS)} failed, but every "
                      f"diagram in it parses alone:\n{result.stderr.strip()[-2000:]}", file=sys.stderr)
                return 1
            path, failed = found
            print(f"check_mermaid: {path.relative_to(VIEWS)} does not parse:\n{failed.stderr.strip()}",
                  file=sys.stderr)
            return 1
    print(f"check_mermaid: {len(paths)} diagram(s) parse with {mmdc}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
