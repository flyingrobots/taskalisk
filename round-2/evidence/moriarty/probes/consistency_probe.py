#!/usr/bin/env python3
"""Extract current-versus-future and C2-source sentences from the four records."""
from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path("round-2/evidence/moriarty/docs")
FILES = {
    "rfc": ROOT / "rfc/0020-published-read-scope.md",
    "adr": ROOT / "decisions/0020-published-read-scope.md",
    "rfc_index": ROOT / "rfc/README.md",
    "docs_index": ROOT / "README.md",
}

PATTERNS = {
    "home_owner_plus_flags": re.compile(
        r"home owner plus `--trust-owner` and `--trust-repo`|home owner plus CLI flags|home-owner-only",
        re.I,
    ),
    "c2_sources": re.compile(
        r"published|operator-local|CLI flags|home owner|regular-file",
        re.I,
    ),
    "future_or_current": re.compile(
        r"future required|not yet implemented|not current|until that implementation|After implementation|binding shipped",
        re.I,
    ),
    "c1_owner": re.compile(r"OWNER|never trusts|C1 still", re.I),
    "symlink": re.compile(r"symlink|contents API|regular-file", re.I),
    "editor": re.compile(r"Editor"),
    "original_draft": re.compile(r"original draft"),
    "faq": re.compile(r"FAQ"),
}


def sentences(text: str) -> list[str]:
    parts = re.split(r"(?<=[.!?])\s+", text.replace("\n", " "))
    return [p.strip() for p in parts if p.strip()]


def main() -> None:
    report = {}
    for name, path in FILES.items():
        text = path.read_text()
        hits = {}
        for key, pat in PATTERNS.items():
            hits[key] = [s for s in sentences(text) if pat.search(s)]
        report[name] = {
            "sha_note": str(path),
            "hits": hits,
        }
    # Direct contradiction candidates
    rfc = FILES["rfc"].read_text()
    adr = FILES["adr"].read_text()
    contradictions = []
    if "doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`" in rfc:
        if "Doctor still builds a home-owner-only scope" in rfc:
            contradictions.append(
                {
                    "file": "rfc",
                    "a": "Until that implementation lands, live planning, doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`.",
                    "b": "Doctor still builds a home-owner-only scope and rejects the plan-style flag.",
                }
            )
    if "doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`" in adr:
        if "Doctor and execute preflight still build a home-owner-only scope." in adr:
            contradictions.append(
                {
                    "file": "adr",
                    "a": "Current live planning, doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`.",
                    "b": "Doctor and execute preflight still build a home-owner-only scope.",
                }
            )
    out = {"contradictions": contradictions, "files": report}
    Path("https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-2/evidence/moriarty/probes/consistency-probe.json").write_text(
        json.dumps(out, indent=2) + "\n"
    )
    print(json.dumps({"contradictions": contradictions}, indent=2))


if __name__ == "__main__":
    main()
