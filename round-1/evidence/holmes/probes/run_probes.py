#!/usr/bin/env python3.13
"""Offline published-scope probes against the scratch HEAD binary.

Uses the repository fake gh copied into each fixture. Does not touch the
subject worktree. Network is unused; gh is the fixture executable.
"""

from __future__ import annotations

import hashlib
import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
from pathlib import Path

BIN = Path("$TMPDIR/…")
ROOT = Path("$TMPDIR/…")
FAKE_GH = ROOT / "tests" / "fake_gh.py"
OUT = Path("round-1/evidence/holmes/probes")
HOME = "acme/app"
FOREIGN = "other/lib"
COMMIT = "a" * 40
SCOPE = 'version = 1\nrepositories = ["other/lib"]\nowners = []\n'


def body(ref: str, blocked: list[str]) -> str:
    blocked_s = ", ".join(f'"{item}"' for item in blocked)
    return (
        "```yaml\n.dag: issue-dag/2\n.id: "
        + ref
        + "\n.kind: task\n.type: feature\n.blocked_by: ["
        + blocked_s
        + "]\n```\n\n# Task\n\n## Outcome\n\nDone.\n\n## Scope\n\nOne.\n\n## Acceptance\n\n- ok\n"
    )


def issue(n: int, ref: str, blocked: list[str], association: str = "OWNER") -> dict:
    return {
        "id": n,
        "title": ref,
        "state": "open",
        "labels": [],
        "body": body(ref, blocked),
        "state_reason": None,
        "author": "acme" if ref.startswith("acme/") else "other",
        "association": association,
    }


def base_state(scope: str | None) -> dict:
    state = {
        "home": HOME,
        "default_branch": "main",
        "published_commit": COMMIT,
        "issues": {
            "acme/app#1": issue(1, "acme/app#1", ["other/lib#2"]),
            "other/lib#2": issue(2, "other/lib#2", []),
        },
        "repositories": [HOME, FOREIGN],
    }
    if scope is not None:
        state["published_scope"] = {"kind": "file", "text": scope}
    return state


class Fixture:
    def __init__(self, state: dict, fake_gh: Path | None = None):
        self.dir = Path(tempfile.mkdtemp(prefix="holmes-scope-"))
        (self.dir / "bin").mkdir()
        gh = self.dir / "bin" / "gh"
        src = fake_gh or FAKE_GH
        gh.write_text(f"#!/bin/sh\nexec python3.13 '{src}' \"$@\"\n")
        gh.chmod(gh.stat().st_mode | stat.S_IEXEC)
        (self.dir / "state.json").write_text(json.dumps(state))
        (self.dir / "log").write_text("")
        self.repo = self.dir / "repo"
        self.repo.mkdir()
        env = os.environ.copy()
        env.update(
            {
                "GIT_AUTHOR_NAME": "Fixture",
                "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
                "GIT_COMMITTER_NAME": "Fixture",
                "GIT_COMMITTER_EMAIL": "fixture@example.invalid",
            }
        )
        for args in (
            ["git", "init", "-q", "-b", "main"],
            [
                "git",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "base",
            ],
        ):
            subprocess.run(args, cwd=self.repo, env=env, check=True)
        self.work = self.dir / "work"
        self.work.mkdir()

    def write_checkout_scope(self, text: str, where: Path | None = None) -> None:
        target = (where or self.repo) / ".taskalisk"
        target.mkdir(parents=True, exist_ok=True)
        (target / "scope.toml").write_text(text)

    def run(self, args: list[str], cwd: Path | None = None) -> dict:
        env = os.environ.copy()
        env["PATH"] = str(self.dir / "bin") + ":" + env.get("PATH", "")
        env["FAKE_GH_STATE"] = str(self.dir / "state.json")
        env["FAKE_GH_LOG"] = str(self.dir / "log")
        env["XDG_STATE_HOME"] = str(self.dir / "state")
        for name in (
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
        ):
            env.pop(name, None)
        proc = subprocess.run(
            [str(BIN), *args],
            cwd=cwd or self.work,
            env=env,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
        )
        return {
            "args": args,
            "cwd": str(cwd or self.work),
            "status": proc.returncode,
            "stdout": proc.stdout,
            "stderr": proc.stderr,
            "log": (self.dir / "log").read_text(),
        }

    def close(self) -> None:
        shutil.rmtree(self.dir, ignore_errors=True)


def json_lines(text: str) -> list[dict]:
    out = []
    for line in text.splitlines():
        if line.strip():
            out.append(json.loads(line))
    return out


def receipt_text(run: dict) -> str:
    boot = json_lines(run["stdout"])[0]
    return Path(boot["paths"]["receipt"]).read_text()


def save(name: str, payload) -> None:
    path = OUT / name
    if isinstance(payload, (dict, list)):
        path.write_text(json.dumps(payload, indent=2) + "\n")
    else:
        path.write_text(str(payload))


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    results: dict = {"binary": str(BIN), "binary_sha256": hashlib.sha256(BIN.read_bytes()).hexdigest()}

    # 1. Golden plan receipt digest and sources (R-008)
    fx = Fixture(base_state(SCOPE))
    try:
        run = fx.run(["plan", "--repo", str(fx.repo), "--capture-bundle"])
        receipt = receipt_text(run) if run["status"] in (0, 2) and run["stdout"] else ""
        digest = "sha256:" + hashlib.sha256(SCOPE.encode()).hexdigest()
        bundle = None
        receipts_dir = Path(run["cwd"]) / ".parley" / "receipts"
        if receipts_dir.exists():
            for bundle_path in receipts_dir.glob("*/bundle.json"):
                bundle = json.loads(bundle_path.read_text())
                break
        plan = next((line for line in json_lines(run["stdout"]) if line.get("_schema", {}).get("id") == "taskalisk.plan"), None)
        results["golden_plan"] = {
            "status": run["status"],
            "admitted_foreign": bool(
                plan
                and (
                    FOREIGN in plan.get("source", {}).get("trust", {}).get("repos", [])
                    or "other" in plan.get("source", {}).get("trust", {}).get("owners", [])
                )
            ),
            "receipt_has_commit": COMMIT in receipt,
            "receipt_has_digest": digest in receipt,
            "receipt_has_default_branch_main": '"default_branch":"main"' in receipt.replace(" ", "")
            or "default_branch" in receipt and "main" in receipt,
            "receipt_has_published": "published" in receipt,
            "expected_digest": digest,
            "bundle_published_scope": None if bundle is None else bundle.get("parameters", {}).get("published_scope"),
            "gh_log": run["log"],
            "used_contents_api": "/contents/" in run["log"],
            "used_git_trees": "/git/trees/" in run["log"],
            "used_git_blobs": "/git/blobs/" in run["log"],
            "blob_sha_requested": "e" * 40 in run["log"],
        }
        save("golden-plan-stdout.jsonl", run["stdout"])
        save("golden-plan-stderr.jsonl", run["stderr"])
        save("golden-plan-receipt.jsonl", receipt)
        save("golden-plan-log.txt", run["log"])
        if bundle is not None:
            save("golden-plan-bundle.json", bundle)
    finally:
        fx.close()

    # 2. Missing published file: D3 finding text and remedy (R-010)
    fx = Fixture(base_state(None))
    try:
        run = fx.run(["plan", "--repo", str(fx.repo)])
        findings = [
            line
            for line in json_lines(run["stdout"])
            if line.get("_schema", {}).get("id") == "taskalisk.finding"
        ]
        errors = json_lines(run["stderr"])
        results["missing_scope_out_of_scope"] = {
            "status": run["status"],
            "findings": findings,
            "errors": errors,
        }
        save("missing-scope-stdout.jsonl", run["stdout"])
        save("missing-scope-stderr.jsonl", run["stderr"])
    finally:
        fx.close()

    # 3. Doctor from checkout with working-tree copy (R-012)
    fx = Fixture(base_state(SCOPE))
    try:
        fx.write_checkout_scope('version = 1\nrepositories = ["evil/repo"]\nowners = []\n')
        run = fx.run(["doctor"], cwd=fx.repo)
        receipt = receipt_text(run) if run["stdout"] else ""
        results["doctor_from_checkout_working_tree"] = {
            "status": run["status"],
            "receipt_mentions_ignored": "ignored" in receipt.lower() and "scope.toml" in receipt,
            "log_reads_foreign": "other/lib" in run["log"],
            "log_reads_evil": "evil/repo" in run["log"],
            "stdout_tail": run["stdout"][-2000:],
            "stderr": run["stderr"],
        }
        save("doctor-checkout-receipt.jsonl", receipt)
        save("doctor-checkout-log.txt", run["log"])
        save("doctor-checkout-stderr.jsonl", run["stderr"])
    finally:
        fx.close()

    # 4. Doctor --repo OWNER/NAME from a cwd that is not the checkout
    fx = Fixture(base_state(SCOPE))
    try:
        fx.write_checkout_scope('version = 1\nrepositories = ["evil/repo"]\nowners = []\n')
        run = fx.run(["doctor", "--repo", HOME], cwd=fx.work)
        receipt = receipt_text(run) if run["stdout"] else ""
        results["doctor_named_repo_cwd_without_copy"] = {
            "status": run["status"],
            "receipt_mentions_ignored": "ignored" in receipt.lower() and "scope.toml" in receipt,
            "log_reads_foreign": "other/lib" in run["log"],
            "cwd_has_scope": (fx.work / ".taskalisk" / "scope.toml").exists(),
            "checkout_has_scope": (fx.repo / ".taskalisk" / "scope.toml").exists(),
        }
        save("doctor-named-receipt.jsonl", receipt)
        save("doctor-named-log.txt", run["log"])
    finally:
        fx.close()

    # 5. Plan --repo checkout vs doctor named, same fixture, admitted scope
    fx = Fixture(base_state(SCOPE))
    try:
        plan = fx.run(["plan", "--repo", str(fx.repo)])
        doctor = fx.run(["doctor", "--repo", HOME])
        plan_line = next(
            (line for line in json_lines(plan["stdout"]) if line.get("_schema", {}).get("id") == "taskalisk.plan"),
            None,
        )
        results["plan_doctor_named"] = {
            "plan_status": plan["status"],
            "doctor_status": doctor["status"],
            "plan_repos": None if plan_line is None else plan_line.get("source", {}).get("trust", {}).get("repos"),
            "plan_owners": None if plan_line is None else plan_line.get("source", {}).get("trust", {}).get("owners"),
            "doctor_read_foreign": "other/lib" in doctor["log"],
            "plan_read_foreign": "other/lib" in plan["log"],
        }
    finally:
        fx.close()

    # 6. Shared commands: parked, views, audit, edit admission via gh log
    fx = Fixture(base_state(SCOPE))
    try:
        parked = fx.run(["parked", "--repo", str(fx.repo)])
        audit = fx.run(["audit", "--repo", str(fx.repo)])
        # views needs a roadmap; still records whether published scope is loaded before later failure
        views = fx.run(["views", "render", "--repo", str(fx.repo), "--roadmap", "acme/app#1"])
        edit = fx.run(
            [
                "edit",
                "--repo",
                str(fx.repo),
                "--add-edge",
                "other/lib#2->acme/app#1",
            ]
        )
        results["shared_commands"] = {
            "parked": {
                "status": parked["status"],
                "log_has_trees": "/git/trees/" in parked["log"],
                "log_has_foreign": "other/lib" in parked["log"],
                "stderr": parked["stderr"][-1500:],
            },
            "audit": {
                "status": audit["status"],
                "log_has_trees": "/git/trees/" in audit["log"],
                "log_has_foreign": "other/lib" in audit["log"],
                "stderr": audit["stderr"][-1500:],
            },
            "views": {
                "status": views["status"],
                "log_has_trees": "/git/trees/" in views["log"],
                "log_has_foreign": "other/lib" in views["log"],
                "stderr": views["stderr"][-1500:],
            },
            "edit": {
                "status": edit["status"],
                "log_has_trees": "/git/trees/" in edit["log"],
                "log_has_foreign": "other/lib" in edit["log"],
                "stderr": edit["stderr"][-1500:],
            },
        }
        save("parked-log.txt", parked["log"])
        save("audit-log.txt", audit["log"])
        save("views-log.txt", views["log"])
        save("edit-log.txt", edit["log"])
        save("parked-stderr.jsonl", parked["stderr"])
        save("audit-stderr.jsonl", audit["stderr"])
        save("views-stderr.jsonl", views["stderr"])
        save("edit-stderr.jsonl", edit["stderr"])
    finally:
        fx.close()

    # 7. Preview of a foreign trusted task when published scope admits it
    fx = Fixture(base_state(SCOPE))
    try:
        fx.write_checkout_scope('version = 1\nrepositories = ["evil/repo"]\nowners = []\n')
        preview = fx.run(["execute", "--preview-body", "other/lib#2"], cwd=fx.repo)
        preview_missing = None
        results["preview_admitted"] = {
            "status": preview["status"],
            "stdout": preview["stdout"][-2000:],
            "stderr": preview["stderr"][-2000:],
            "log_has_trees": "/git/trees/" in preview["log"],
            "log_mentions_ignored": "ignored" in (preview["stdout"] + preview["stderr"]).lower(),
        }
        save("preview-admitted-stdout.jsonl", preview["stdout"])
        save("preview-admitted-stderr.jsonl", preview["stderr"])
        save("preview-admitted-log.txt", preview["log"])
    finally:
        fx.close()

    fx = Fixture(base_state(None))
    try:
        preview = fx.run(["execute", "--preview-body", "other/lib#2"], cwd=fx.repo)
        results["preview_missing_scope"] = {
            "status": preview["status"],
            "stderr": preview["stderr"][-2000:],
            "stdout": preview["stdout"][-2000:],
        }
        save("preview-missing-stderr.jsonl", preview["stderr"])
    finally:
        fx.close()

    fx = Fixture(base_state("version = 2\nrepositories = []\nowners = []\n"))
    try:
        preview = fx.run(["execute", "--preview-body", "acme/app#1"], cwd=fx.repo)
        results["preview_invalid_scope"] = {
            "status": preview["status"],
            "stderr": preview["stderr"][-2000:],
            "stdout": preview["stdout"][-2000:],
        }
        save("preview-invalid-stderr.jsonl", preview["stderr"])
        save("preview-invalid-stdout.jsonl", preview["stdout"])
    finally:
        fx.close()

    # 8. Truncated tree and 404 on git/trees: mutate a scratch copy of fake_gh
    mutated = OUT / "fake_gh_truncated.py"
    text = FAKE_GH.read_text()
    text = text.replace(
        'print(json.dumps({"sha": tree, "truncated": False, "tree": entries})); return\n        if tree == nested:',
        'print(json.dumps({"sha": tree, "truncated": True, "tree": entries})); return\n        if tree == nested:',
        1,
    )
    mutated.write_text(text)
    fx = Fixture(base_state(SCOPE), fake_gh=mutated)
    try:
        run = fx.run(["plan", "--repo", str(fx.repo)])
        results["truncated_tree"] = {
            "status": run["status"],
            "stderr": run["stderr"],
            "listed_issues": "issues?state=open" in run["log"],
        }
        save("truncated-stderr.jsonl", run["stderr"])
        save("truncated-log.txt", run["log"])
    finally:
        fx.close()

    mutated404 = OUT / "fake_gh_tree_404.py"
    text = FAKE_GH.read_text()
    # Force the root tree read to 404 after successful commit read.
    needle = '    m = re.fullmatch(r"repos/([^/]+/[^/]+)/git/trees/([0-9a-f]{40})", path)\n    if m:\n'
    insert = needle + '        fail("gh: Not Found (HTTP 404)")\n'
    if needle not in text:
        results["tree_404"] = {"setup": "needle missing"}
    else:
        mutated404.write_text(text.replace(needle, insert, 1))
        fx = Fixture(base_state(SCOPE), fake_gh=mutated404)
        try:
            run = fx.run(["plan", "--repo", str(fx.repo)])
            results["tree_404"] = {
                "status": run["status"],
                "stderr": run["stderr"],
                "listed_issues": "issues?state=open" in run["log"],
            }
            save("tree-404-stderr.jsonl", run["stderr"])
        finally:
            fx.close()

    # 9. fake_gh blob handler ignores requested SHA: request a different blob
    # by rewriting nested tree sha while blob handler still returns SCOPE.
    mutated_sha = OUT / "fake_gh_wrong_blob_sha.py"
    text = FAKE_GH.read_text().replace('"sha": "e" * 40', '"sha": "1" * 40')
    mutated_sha.write_text(text)
    fx = Fixture(base_state(SCOPE), fake_gh=mutated_sha)
    try:
        run = fx.run(["plan", "--repo", str(fx.repo)])
        plan = next(
            (line for line in json_lines(run["stdout"]) if line.get("_schema", {}).get("id") == "taskalisk.plan"),
            None,
        )
        results["blob_sha_oracle"] = {
            "status": run["status"],
            "plan_ok": None if plan is None else plan.get("ok"),
            "requested_blob": "1" * 40 in run["log"],
            "requested_original_e": "e" * 40 in run["log"],
            "log": run["log"],
            "note": "If the plan still admits other/lib, the fake returns published_scope text for any blob SHA.",
        }
        save("blob-sha-oracle-log.txt", run["log"])
    finally:
        fx.close()

    # 10. HEAD published file digest
    scope_bytes = (ROOT / ".taskalisk" / "scope.toml").read_bytes()
    results["head_scope_toml"] = {
        "text": scope_bytes.decode(),
        "sha256": hashlib.sha256(scope_bytes).hexdigest(),
        "bytes": len(scope_bytes),
    }

    save("probe-results.json", results)
    print(json.dumps({k: (v if k != "missing_scope_out_of_scope" else {"status": v["status"], "finding_count": len(v["findings"]), "error_codes": [e.get("code") for e in v["errors"]]}) for k, v in results.items()}, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
