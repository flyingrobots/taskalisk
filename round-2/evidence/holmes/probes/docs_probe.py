#!/usr/bin/env python3.13
"""Bounded documentation probes for baker-street-pr-577-r2 Holmes.

Reads scratch copies and sealed evidence. Does not touch the subject worktree.
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

HOLMES = Path("$TMPDIR/…")
SCRATCH = HOLMES / "scratch" / "docs-copy"
EVIDENCE = Path("$TMPDIR/…")
OUT = HOLMES / "probes" / "docs_probe.out.json"

RFC = SCRATCH / "docs/rfc/0020-published-read-scope.md"
ADR = SCRATCH / "docs/decisions/0020-published-read-scope.md"
RFC_INDEX = SCRATCH / "docs/rfc/README.md"
DOCS_INDEX = SCRATCH / "docs/README.md"
THREAT = SCRATCH / "docs/threat-model.md"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def is_name(text: str) -> bool:
    return bool(text) and all(
        ("A" <= c <= "Z")
        or ("a" <= c <= "z")
        or ("0" <= c <= "9")
        or c in "_.-"
        for c in text
    )


def repo_parse(text: str) -> bool:
    if "/" not in text:
        return False
    owner, name = text.split("/", 1)
    return is_name(owner) and is_name(name)


def resolve_link(base: Path, target: str) -> Path | None:
    if target.startswith(("http://", "https://", "mailto:")):
        return None
    path = target.split("#", 1)[0]
    if not path:
        return base
    return (base.parent / path).resolve()


def markdown_links(path: Path) -> list[str]:
    text = path.read_text()
    return re.findall(r"\[[^\]]*\]\(([^)]+)\)", text)


def main() -> int:
    rfc = RFC.read_text()
    adr = ADR.read_text()
    rfc_index = RFC_INDEX.read_text()
    docs_index = DOCS_INDEX.read_text()
    threat = THREAT.read_text()

    grammar_cases = {
        "flyingrobots": is_name("flyingrobots"),
        "baker-street": is_name("baker-street"),
        "flyingrobots/baker-street": repo_parse("flyingrobots/baker-street"),
        "empty": is_name(""),
        "space": is_name("fly robots"),
        "star": is_name("*"),
        "url": repo_parse("https://github.com/flyingrobots/baker-street"),
        "three-segment": repo_parse("a/b/c"),
        "bare-repo": repo_parse("baker-street"),
        "owner-slash": is_name("flyingrobots/x"),
        "underscore.dot": is_name("A_b.c-1"),
    }

    # Relative links from the four PR files. Threat-model is present in scratch
    # so RFC related ../threat-model.md can resolve. Other repo files are not
    # copied; those links are recorded separately.
    link_results = []
    for page in (RFC, ADR, RFC_INDEX, DOCS_INDEX):
        for target in markdown_links(page):
            resolved = resolve_link(page, target)
            if resolved is None:
                link_results.append(
                    {"page": str(page.relative_to(SCRATCH)), "target": target, "kind": "external"}
                )
                continue
            exists_in_scratch = resolved.exists()
            link_results.append(
                {
                    "page": str(page.relative_to(SCRATCH)),
                    "target": target,
                    "kind": "relative",
                    "resolved": str(resolved),
                    "exists_in_scratch": exists_in_scratch,
                }
            )

    needles = {
        "rfc_editors_edition": "Editor’s Edition" in rfc or "Editor's Edition" in rfc,
        "rfc_future_required": "future required behaviour" in rfc,
        "rfc_not_shipped": "It is not current shipped behaviour." in rfc,
        "rfc_until_impl_doctor_flags": "live planning, doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`"
        in rfc,
        "rfc_motivation_doctor_home_only": "Doctor still builds a home-owner-only scope and rejects the plan-style flag."
        in rfc,
        "adr_context_doctor_home_only": "Doctor and execute preflight still build a home-owner-only scope."
        in adr,
        "adr_current_doctor_flags": "Current live planning, doctor, and execute preflight still use the home owner plus `--trust-owner` and `--trust-repo`."
        in adr,
        "rfc_c6_amended_present": "C6 is amended so C2 may also come from the published allowlist"
        in rfc,
        "adr_c6_amended_present": "C6 is amended so the published allowlist can supply C2 scope."
        in adr,
        "rfc_contents_api_regular_file": "The contents API may be used only when the response is that regular-file blob."
        in rfc,
        "rfc_contents_api_follows": "GitHub’s contents API follows an in-repository symlink"
        in rfc,
        "rfc_original_draft": "original draft" in rfc,
        "rfc_faq_absent_claim": "This head has no FAQ page." in rfc,
        "goal_missing_today_default": "A missing published file preserves today’s default: home owner plus CLI flags."
        in rfc,
        "r002_operator_grant": "plus any additive operator grant" in rfc,
        "r010_omits_operator": "the published-file or CLI grant that would admit it" in rfc,
        "validation_missing_no_grant": "A confirmed missing published file keeps the home owner plus CLI flags."
        in rfc,
        "threat_c2_flags_only": "extended with `--trust-owner <owner>`" in threat
        and "published" not in threat.split("### C2.", 1)[1].split("### C3.", 1)[0],
        "docs_index_rfc": "[RFC 0020](rfc/0020-published-read-scope.md)" in docs_index,
        "docs_index_adr": "[ADR 0020](decisions/0020-published-read-scope.md)" in docs_index,
        "rfc_index_link": "[0020. Published default-branch read scope](0020-published-read-scope.md)"
        in rfc_index,
        "rfc_index_adr": "[ADR 0020](../decisions/0020-published-read-scope.md)" in rfc_index,
    }

    github_docs = (HOLMES / "evidence" / "github-contents-api-docs.txt").read_text()
    github_follow = (
        "If the content is a symlink and the symlink's target is a normal file in the repository, then the API responds with the content of the file."
        in github_docs
    )
    github_raw_symlinks = (
        "`application/vnd.github.raw+json`: Returns the raw file contents for files and symlinks."
        in github_docs
    )

    wide = subprocess.run(
        [
            "wide-md",
            "--check",
            str(RFC),
            str(ADR),
            str(RFC_INDEX),
            str(DOCS_INDEX),
        ],
        check=False,
        capture_output=True,
        text=True,
    )

    result = {
        "cwd": os.getcwd(),
        "scratch": str(SCRATCH),
        "hashes": {
            "rfc": sha256(RFC),
            "adr": sha256(ADR),
            "rfc_index": sha256(RFC_INDEX),
            "docs_index": sha256(DOCS_INDEX),
            "threat": sha256(THREAT),
            "delta": sha256(EVIDENCE / "delta-7451764-to-2c22f8fb.diff"),
            "prior": sha256(EVIDENCE / "prior/r1-findings.json"),
            "github_docs": sha256(HOLMES / "evidence" / "github-contents-api-docs.txt"),
        },
        "grammar_cases": grammar_cases,
        "needles": needles,
        "github_docs": {
            "symlink_to_file_returns_file_content": github_follow,
            "raw_returns_files_and_symlinks": github_raw_symlinks,
        },
        "links": link_results,
        "wide_md": {
            "command": [
                "wide-md",
                "--check",
                str(RFC),
                str(ADR),
                str(RFC_INDEX),
                str(DOCS_INDEX),
            ],
            "exit": wide.returncode,
            "stdout": wide.stdout,
            "stderr": wide.stderr,
        },
    }
    OUT.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"wrote": str(OUT), "wide_md_exit": wide.returncode}, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
