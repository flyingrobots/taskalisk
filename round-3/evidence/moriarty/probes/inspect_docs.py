#!/usr/bin/env python3.13
"""Read-only documentation probe for Baker Street case baker-street-pr-577-r3.

Reads sealed snapshots and the read-only worktree Git objects. Writes only
under the assigned Moriarty directory. Does not invoke doctor, plan, or execute.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

WRITE = Path("$TMPDIR/…")
SNAP = Path("$TMPDIR/…")
WORKTREE = Path("~/git/taskalisk-wt-rfc-0020")
HEAD = "1a8cea364ef13d53998b5a00ec1eb621f8fe68c9"
FROM = "2c22f8fbfbbf1975109a1cb547da3297700176fa"
FOUR = [
    "docs/rfc/0020-published-read-scope.md",
    "docs/decisions/0020-published-read-scope.md",
    "docs/rfc/README.md",
    "docs/README.md",
]
LINK_RE = re.compile(r"\[([^\]]*)\]\(([^)]+)\)")


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def git(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["git", "-C", str(WORKTREE), *args],
        check=False,
        capture_output=True,
        text=True,
    )


def read_text(rel: str) -> str:
    return (SNAP / rel).read_text(encoding="utf-8")


def numbered_lines(text: str) -> list[tuple[int, str]]:
    return list(enumerate(text.splitlines(), start=1))


def main() -> int:
    out: dict[str, object] = {}

    head = git("rev-parse", "HEAD")
    porcelain = git("status", "--porcelain")
    out["head"] = head.stdout.strip()
    out["head_matches_seal"] = head.stdout.strip() == HEAD
    out["porcelain"] = porcelain.stdout
    out["porcelain_empty"] = porcelain.stdout == ""

    hashes = {}
    for rel in FOUR + [
        "docs/threat-model.md",
        "crates/taskalisk/src/doctor.rs",
        "crates/taskalisk/src/preflight.rs",
        "crates/taskalisk/src/cli.rs",
        "crates/taskalisk/src/runner/settings.rs",
    ]:
        snap_bytes = (SNAP / rel).read_bytes()
        shown = git("show", f"{HEAD}:{rel}")
        hashes[rel] = {
            "snapshot_sha256": sha256_bytes(snap_bytes),
            "worktree_object_sha256": sha256_bytes(shown.stdout.encode("utf-8"))
            if shown.returncode == 0
            else None,
            "bytes_match": shown.returncode == 0
            and shown.stdout.encode("utf-8") == snap_bytes,
            "git_blob": git("rev-parse", f"{HEAD}:{rel}").stdout.strip(),
        }
    out["hashes"] = hashes

    rfc = read_text("docs/rfc/0020-published-read-scope.md")
    adr = read_text("docs/decisions/0020-published-read-scope.md")
    rfc_index = read_text("docs/rfc/README.md")
    docs_index = read_text("docs/README.md")
    texts = {
        "docs/rfc/0020-published-read-scope.md": rfc,
        "docs/decisions/0020-published-read-scope.md": adr,
        "docs/rfc/README.md": rfc_index,
        "docs/README.md": docs_index,
    }

    needles = {
        "f13_old_combined_flags": "live planning, doctor, and execute preflight still use the home owner plus",
        "f13_old_adr": "Current live planning, doctor, and execute preflight still use the home owner plus",
        "r1_rfc": "Until that implementation lands, live planning still uses the home owner plus `--trust-owner` and `--trust-repo`. Live doctor and execute preflight still build a home-owner-only scope. Doctor rejects the plan-style flags.",
        "r1_adr": "Current live planning still uses the home owner plus `--trust-owner` and `--trust-repo`. Live doctor and execute preflight still build a home-owner-only scope. Doctor rejects the plan-style flags.",
        "r2_rfc_c6": "After implementation, C6 is amended so C2 may also come from the published allowlist",
        "r2_rfc_invariant": "**Core invariant** (future): After implementation, Taskalisk fetches an issue only when",
        "r2_adr_c6_decision": "After implementation, C6 is amended only so C2 repository scope may also come from the published allowlist",
        "r2_adr_c6_consequences": "After implementation, C6 is amended so the published allowlist can supply C2 scope.",
        "unlabeled_c6_amended": "C6 is amended",
        "today_c2_cli": "Today C2 defaults to the home owner and extends only with CLI flags.",
        "index_compiler_flags": "The current compiler still uses the home owner plus CLI flags",
        "shared_loader_present": "Live doctor and execute preflight use the same loader",
        "motivation_doctor": "Doctor still builds a home-owner-only scope and rejects the plan-style flag.",
        "adr_context_doctor": "Doctor and execute preflight still build a home-owner-only scope.",
        "faq_absent_claim": "This head has no FAQ page.",
        "no_codeowners_claim": "This repository currently publishes no CODEOWNERS file",
        "first_list": 'repositories = ["flyingrobots/baker-street"]',
        "contents_type_file": "type: file",
        "regular_file_blob": "regular-file blob",
        "other_non_regular": "other non-regular object",
        "additive_operator": "additive operator",
    }
    found = {}
    for name, needle in needles.items():
        hits = []
        for rel, text in texts.items():
            for n, line in numbered_lines(text):
                if needle in line:
                    hits.append({"path": rel, "line": n, "text": line})
        found[name] = hits
    out["needles"] = found

    unlabeled_c6 = []
    for rel, text in texts.items():
        for n, line in numbered_lines(text):
            if "C6 is amended" in line and "After implementation" not in line and "(amended, future)" not in line:
                unlabeled_c6.append({"path": rel, "line": n, "text": line})
    out["unlabeled_c6_amended"] = unlabeled_c6

    present_invariant = []
    for rel, text in texts.items():
        for n, line in numbered_lines(text):
            if "Core invariant" in line:
                present_invariant.append({"path": rel, "line": n, "text": line})
    out["core_invariant_lines"] = present_invariant

    # Relative Markdown links in the four files, resolved against the sealed tree.
    link_rows = []
    missing = []
    for rel, text in texts.items():
        base = Path(rel).parent
        for match in LINK_RE.finditer(text):
            target = match.group(2)
            if target.startswith(("http://", "https://", "mailto:", "#")):
                continue
            path_part = target.split("#", 1)[0]
            if not path_part:
                continue
            resolved = os.path.normpath(str(base / path_part))
            exists = git("cat-file", "-e", f"{HEAD}:{resolved}").returncode == 0
            row = {
                "from": rel,
                "label": match.group(1),
                "target": target,
                "resolved": resolved,
                "exists": exists,
            }
            link_rows.append(row)
            if not exists:
                missing.append(row)
    out["relative_links"] = {
        "checked": len(link_rows),
        "missing": missing,
        "rows": link_rows,
    }

    # Index membership
    out["indexes"] = {
        "rfc_index_has_0020": "0020. Published default-branch read scope" in rfc_index,
        "rfc_index_links_rfc": "(0020-published-read-scope.md)" in rfc_index,
        "rfc_index_links_adr": "(../decisions/0020-published-read-scope.md)" in rfc_index,
        "docs_index_links_rfc": "(rfc/0020-published-read-scope.md)" in docs_index,
        "docs_index_links_adr": "(decisions/0020-published-read-scope.md)" in docs_index,
        "adr_has_rfc_hyperlink": "](" in adr and "0020-published-read-scope.md" in adr,
        "adr_names_rfc": "RFC-0020" in adr,
    }

    doctor = read_text("crates/taskalisk/src/doctor.rs")
    preflight = read_text("crates/taskalisk/src/preflight.rs")
    cli = read_text("crates/taskalisk/src/cli.rs")
    settings = read_text("crates/taskalisk/src/runner/settings.rs")
    out["source_claims"] = {
        "doctor_unrecognized_includes_trust_owner_path": '"--trust-owner"' not in doctor.split("fn parse")[1].split("fn validate_options")[0]
        if "fn parse" in doctor
        else None,
        "doctor_parse_mentions_trust_owner": "--trust-owner" in doctor,
        "doctor_trust_repo_outside_moves": "--repository-baseline and --trust-repo belong to --repository-moves" in doctor,
        "doctor_live_default_parameters": "cli::parameters(&cli::Arguments::default(), home.clone())" in doctor,
        "execute_unknown_option_guard": 'unknown execute option {flag}' in preflight,
        "execute_accepts_trust_login": '"--trust"' in preflight,
        "execute_accepts_trust_owner": "--trust-owner" in preflight,
        "execute_accepts_trust_repo": "--trust-repo" in preflight,
        "execute_default_arguments": "let mut arguments = cli::Arguments::default();" in preflight,
        "execute_copies_login_trust_only": "arguments.trust.clone_from(&settings.trust);" in preflight
        and "arguments.trust.extend(options.trust.iter().cloned());" in preflight,
        "parameters_inserts_home_owner": "owners.insert(home.owner().to_owned());" in cli,
        "settings_fields": [
            "agent",
            "trust",
            "max_concurrent_agents",
            "seatbelt",
            "github_broker",
            "disk",
        ],
        "settings_deny_unknown": "deny_unknown_fields" in settings.split("struct SettingsFile")[0][-80:],
        "settings_symlink_metadata_checkout": 'fs::symlink_metadata(worktree.join(".taskalisk").join(FILE)).is_ok()'
        in settings,
        "settings_has_read_scope_field": "read_scope" in settings or "trust_owner" in settings,
    }

    # Delta loci
    delta = Path("$TMPDIR/…").read_text(
        encoding="utf-8"
    )
    out["delta"] = {
        "sha256": sha256_bytes(delta.encode("utf-8")),
        "files": [
            line[6:]
            for line in delta.splitlines()
            if line.startswith("+++ b/")
        ],
    }

    dest = WRITE / "logs" / "inspect_docs.json"
    dest.write_text(json.dumps(out, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(dest)
    print("head_matches_seal", out["head_matches_seal"])
    print("porcelain_empty", out["porcelain_empty"])
    print("all_bytes_match", all(v["bytes_match"] for v in hashes.values()))
    print("relative_links_checked", out["relative_links"]["checked"])
    print("relative_links_missing", len(missing))
    print("unlabeled_c6_amended", unlabeled_c6)
    return 0 if out["head_matches_seal"] and out["porcelain_empty"] else 2


if __name__ == "__main__":
    sys.exit(main())
