#!/usr/bin/env python3
"""Resolve relative Markdown links from the four changed documentation files."""
from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path("$TMPDIR/…")
WORKTREE = Path("~/git/taskalisk-wt-rfc-0020")
FILES = [
    ROOT / "docs/README.md",
    ROOT / "docs/rfc/README.md",
    ROOT / "docs/rfc/0020-published-read-scope.md",
    ROOT / "docs/decisions/0020-published-read-scope.md",
]
LINK = re.compile(r"\[[^\]]*\]\(([^)]+)\)")


def main() -> None:
    rows = []
    missing = []
    for path in FILES:
        text = path.read_text()
        for href in LINK.findall(text):
            if href.startswith(("http://", "https://", "mailto:")):
                continue
            target, _, _frag = href.partition("#")
            if not target:
                continue
            resolved = (path.parent / target).resolve()
            # Map scratch docs tree back to worktree-equivalent existence.
            try:
                rel = resolved.relative_to(ROOT)
            except ValueError:
                exists = resolved.exists()
                mapped = str(resolved)
            else:
                wt = WORKTREE / rel
                exists = wt.exists()
                mapped = str(wt)
            row = {
                "from": str(path.relative_to(ROOT)),
                "href": href,
                "resolved": mapped,
                "exists": exists,
            }
            rows.append(row)
            if not exists:
                missing.append(row)
    out = {"checked": len(rows), "missing": missing, "rows": rows}
    Path("https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-2/evidence/moriarty/probes/link-probe.json").write_text(
        json.dumps(out, indent=2) + "\n"
    )
    print(json.dumps({"checked": len(rows), "missing": missing}, indent=2))


if __name__ == "__main__":
    main()
