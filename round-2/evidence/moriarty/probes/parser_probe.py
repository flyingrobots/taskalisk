#!/usr/bin/env python3
"""Check RFC-0020 stated parser rules against shipped L1 grammar.

Oracle RFC: docs/rfc/0020-published-read-scope.md at sealed head.
Oracle shipped: issue-dag-core is_name / Repo::parse (L1).
This is a documentation oracle, not the unimplemented compiler parser.
"""
from __future__ import annotations

import json
import re
import tomllib
from pathlib import Path

L1 = re.compile(r"^[A-Za-z0-9._-]+$")
RFC_MAX = 16 * 1024


def is_name(text: str) -> bool:
    return bool(text) and L1.fullmatch(text) is not None


def repo_parse(text: str) -> bool:
    if text.count("/") != 1:
        return False
    owner, name = text.split("/", 1)
    return is_name(owner) and is_name(name)


def rfc_accept(raw: bytes) -> tuple[bool, str]:
    if len(raw) > RFC_MAX:
        return False, "oversized"
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        return False, "not-utf-8"
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError as exc:
        return False, f"toml:{exc}"
    allowed = {"version", "owners", "repositories"}
    unknown = sorted(set(data) - allowed)
    if unknown:
        return False, f"unknown-keys:{unknown}"
    if "version" not in data:
        return False, "missing-version"
    if data["version"] != 1:
        return False, "unsupported-version"
    for key in ("owners", "repositories"):
        if key in data and not isinstance(data[key], list):
            return False, f"non-array:{key}"
    owners = data.get("owners", [])
    repos = data.get("repositories", [])
    for owner in owners:
        if not isinstance(owner, str) or owner == "":
            return False, f"empty-or-nonstring-owner:{owner!r}"
        if not is_name(owner):
            return False, f"owner-outside-l1:{owner!r}"
    for repo in repos:
        if not isinstance(repo, str) or repo == "":
            return False, f"empty-or-nonstring-repo:{repo!r}"
        if not repo_parse(repo):
            return False, f"repo-outside-l1:{repo!r}"
    return True, "accepted"


def shipped_names_accept(raw: bytes) -> tuple[bool, str]:
    ok, reason = rfc_accept(raw)
    if not ok and not reason.startswith(("owner-outside-l1", "repo-outside-l1", "empty-or-nonstring")):
        # shipped comparison here is only about names after a parseable file
        if reason in {"oversized", "not-utf-8"} or reason.startswith(("toml:", "unknown-keys", "missing-version", "unsupported-version", "non-array")):
            return False, reason
    try:
        data = tomllib.loads(raw.decode("utf-8"))
    except Exception as exc:  # noqa: BLE001
        return False, f"unparsed:{exc}"
    for owner in data.get("owners", []) if isinstance(data.get("owners", []), list) else []:
        if not isinstance(owner, str) or not is_name(owner):
            return False, f"shipped-owner-rejected:{owner!r}"
    for repo in data.get("repositories", []) if isinstance(data.get("repositories", []), list) else []:
        if not isinstance(repo, str) or not repo_parse(repo):
            return False, f"shipped-repo-rejected:{repo!r}"
    return True, "accepted"


CASES = {
    "good-rfc-example": b'version = 1\nrepositories = ["flyingrobots/baker-street"]\nowners = []\n',
    "unknown-key": b'version = 1\nrepositories = ["flyingrobots/baker-street"]\ntrust = ["x"]\n',
    "missing-version": b'repositories = ["flyingrobots/baker-street"]\nowners = []\n',
    "unsupported-version": b'version = 2\nrepositories = ["flyingrobots/baker-street"]\nowners = []\n',
    "empty-name": b'version = 1\nrepositories = [""]\nowners = []\n',
    "https-url-repo": b'version = 1\nrepositories = ["https://evil.example/x"]\nowners = []\n',
    "three-segment-repo": b'version = 1\nrepositories = ["a/b/c"]\nowners = []\n',
    "owner-star": b'version = 1\nrepositories = []\nowners = ["*"]\n',
    "repo-without-slash": b'version = 1\nrepositories = ["foo"]\nowners = []\n',
    "owner-with-slash": b'version = 1\nrepositories = []\nowners = ["flyingrobots/baker-street"]\n',
    "dotdot-owner": b'version = 1\nrepositories = []\nowners = [".."]\n',
    "repositories-string": b'version = 1\nrepositories = "flyingrobots/baker-street"\nowners = []\n',
    "space-in-repo": b'version = 1\nrepositories = ["flyingrobots/baker street"]\nowners = []\n',
    "underscore-dot-hyphen": b'version = 1\nrepositories = ["a_b.c-d/e_f.g-h"]\nowners = ["Org.Name"]\n',
    "oversized": b"version = 1\nowners = []\nrepositories = []\n" + b"#" * 16400,
}


def main() -> None:
    results = []
    disagreements = []
    for name, raw in CASES.items():
        rfc_ok, rfc_reason = rfc_accept(raw)
        shipped_ok, shipped_reason = shipped_names_accept(raw)
        row = {
            "case": name,
            "bytes": len(raw),
            "rfc_stated_rules_accept": rfc_ok,
            "rfc_reason": rfc_reason,
            "shipped_l1_accept": shipped_ok,
            "shipped_reason": shipped_reason,
        }
        results.append(row)
        if rfc_ok != shipped_ok:
            disagreements.append(name)
    out = {
        "oracle_rfc": "RFC-0020 current stated parser and L1 grammar",
        "oracle_shipped": "current CLI L1 owner and owner/repo grammar",
        "disagreements": disagreements,
        "results": results,
    }
    Path("https://github.com/taskalisk/taskalisk/blob/baker-street/pr-577/round-2/evidence/moriarty/probes/parser-probe.json").write_text(
        json.dumps(out, indent=2) + "\n"
    )
    print(json.dumps({"disagreements": disagreements, "count": len(results)}, indent=2))


if __name__ == "__main__":
    main()
