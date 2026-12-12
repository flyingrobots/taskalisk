#!/usr/bin/env python3
"""Bounded probes of mission pin/show against the sealed debug binary."""
import hashlib
import json
import os
import shutil
import subprocess
import time
from pathlib import Path

CASE = Path("~/.grok/agent-host/projects/Users-james-git-taskalisk/baker-street/pr-431-e232e2f0")
ROOT = Path("~/git/taskalisk-wt/pr-431")
BIN = CASE / "scratch-extra/taskalisk"
SCRATCH = CASE / "scratch-extra"
OUT = CASE / "evidence/moriarty/extra-probes.json"

BASELINE = "sha256:" + ("0123456789abcdef" * 4)


def sha256(data: bytes) -> str:
    return "sha256:" + hashlib.sha256(data).hexdigest()


def manifest(**changes):
    value = {
        "_schema": {"id": "taskalisk.mission_manifest", "version": "1.0.0"},
        "mission": "W1",
        "outcome": "The coordinator dispatches only authorized tasks.",
        "executor": "bot-executor",
        "baseline_plan_digest": BASELINE,
        "authorized_tasks": ["o/r#1", "o/r#2"],
        "acceptance_witnesses": ["cargo test --workspace --locked"],
        "authority": {"waive_merge_gates": False, "admit_plan_delta": False},
    }
    value.update(changes)
    return value


class Fixture:
    def __init__(self, name):
        self.dir = SCRATCH / name
        if self.dir.exists():
            shutil.rmtree(self.dir)
        (self.dir / "bin").mkdir(parents=True)
        (self.dir / "home").mkdir()
        (self.dir / "cwd").mkdir()
        (self.dir / "log").write_text("")
        gh = self.dir / "bin" / "gh"
        gh.write_text(
            "#!/bin/sh\nexec python3 '%s' \"$@\"\n" % (ROOT / "tests/fake_gh.py")
        )
        gh.chmod(0o755)
        subprocess.run(
            ["git", "init", "-q", "--bare", str(self.dir / "store.git")],
            check=True,
            env={**os.environ, "HOME": str(self.dir / "home"), "GIT_DIR": ""},
        )
        self.login("owner-alice")

    def login(self, login):
        (self.dir / "state.json").write_text(
            json.dumps({"home": "o/r", "issues": {}, "writer": {"login": login, "type": "User"}})
        )

    def run(self, args, extra_env=None):
        env = os.environ.copy()
        env["PATH"] = str(self.dir / "bin") + ":" + env.get("PATH", "")
        env["HOME"] = str(self.dir / "home")
        env["XDG_CONFIG_HOME"] = str(self.dir / "home/.config")
        env["XDG_STATE_HOME"] = str(self.dir / "state")
        env["FAKE_GH_STATE"] = str(self.dir / "state.json")
        env["FAKE_GH_LOG"] = str(self.dir / "log")
        for name in ("GH_TOKEN", "GITHUB_TOKEN", "GH_ENTERPRISE_TOKEN", "GITHUB_ENTERPRISE_TOKEN"):
            env.pop(name, None)
        if extra_env:
            env.update(extra_env)
        started = time.time()
        proc = subprocess.run(
            [str(BIN), "mission", *args],
            cwd=self.dir / "cwd",
            env=env,
            capture_output=True,
            text=True,
        )
        lines = []
        for raw in proc.stdout.splitlines():
            try:
                lines.append(json.loads(raw))
            except json.JSONDecodeError:
                lines.append({"_raw": raw})
        errors = []
        for raw in proc.stderr.splitlines():
            try:
                errors.append(json.loads(raw))
            except json.JSONDecodeError:
                errors.append({"_raw": raw})
        return {
            "status": proc.returncode,
            "stdout": proc.stdout,
            "stderr": proc.stderr,
            "lines": lines,
            "errors": errors,
            "elapsed": round(time.time() - started, 3),
        }

    def pin_bytes(self, data: bytes, owners=("owner-alice",), extra=None):
        path = self.dir / "cwd" / "manifest.json"
        path.write_bytes(data)
        args = [
            "pin",
            "--file",
            str(path),
            "--approve",
            sha256(data),
            "--store",
            str(self.dir / "store.git"),
            "--scope",
            "o/r",
        ]
        for owner in owners:
            args.extend(["--trust-owner", owner])
        if extra:
            args.extend(extra)
        return self.run(args)

    def pin(self, value, owners=("owner-alice",)):
        return self.pin_bytes(json.dumps(value, indent=2).encode(), owners)

    def show(self, extra=None):
        args = ["show", "--store", str(self.dir / "store.git"), "--mission", "W1"]
        if extra:
            args.extend(extra)
        return self.run(args)

    def result(self, run, schema):
        found = [line for line in run["lines"] if line.get("_schema", {}).get("id") == schema]
        return found[0] if found else None

    def tip(self):
        proc = subprocess.run(
            ["git", "--git-dir", str(self.dir / "store.git"), "rev-parse", "--verify", "-q", "refs/taskalisk/missions/W1"],
            capture_output=True,
            text=True,
            env={**os.environ, "HOME": str(self.dir / "home")},
        )
        return proc.stdout.strip() if proc.returncode == 0 else None

    def git(self, args, input_text=None, env_extra=None):
        env = {**os.environ, "HOME": str(self.dir / "home")}
        if env_extra:
            env.update(env_extra)
        proc = subprocess.run(
            ["git", "--git-dir", str(self.dir / "store.git"), *args],
            input=input_text,
            capture_output=True,
            text=True,
            env=env,
        )
        return proc


def summarize(run, schema=None):
    line = None
    if schema:
        found = [item for item in run["lines"] if item.get("_schema", {}).get("id") == schema]
        line = found[0] if found else None
    return {
        "status": run["status"],
        "codes": [item.get("code") for item in run["errors"] if isinstance(item, dict)],
        "refusals": None if line is None else line.get("refusals"),
        "problems": None if line is None else line.get("problems"),
        "pinned": None if line is None else line.get("pinned"),
        "changed": None if line is None else line.get("changed"),
        "identity": None if line is None else line.get("identity"),
        "digest": None if line is None else line.get("digest"),
        "pins": None if line is None else line.get("pins"),
        "current": None if line is None else line.get("current"),
        "previous_digest": None if line is None else line.get("previous_digest"),
        "stdout_head": run["stdout"][:400],
        "stderr_head": run["stderr"][:400],
    }


def main():
    SCRATCH.mkdir(parents=True, exist_ok=True)
    report = {}

    # First pin by the named executor is refused.
    fx = Fixture("first-executor")
    fx.login("bot-executor")
    run = fx.pin(manifest(), owners=("owner-alice", "bot-executor"))
    report["first_pin_by_executor"] = summarize(run, "taskalisk.mission_pin")
    report["first_pin_by_executor"]["tip"] = fx.tip()

    # App-style executor login is stored lower case and refused on amend.
    fx = Fixture("app-executor")
    run = fx.pin(manifest(executor="Taskalisk-Runner[bot]"))
    report["app_executor_pin"] = summarize(run, "taskalisk.mission_pin")
    fx.login("taskalisk-runner[bot]")
    amended = manifest(executor="someone-else", outcome="Amended outcome text.")
    run = fx.pin(amended, owners=("owner-alice", "taskalisk-runner[bot]"))
    report["app_executor_amend"] = summarize(run, "taskalisk.mission_pin")

    # Re-pin of the current digest by another trusted owner is idempotent.
    fx = Fixture("repin-other")
    first = fx.pin(manifest(), owners=("owner-alice", "owner-carol"))
    report["repin_other_first"] = summarize(first, "taskalisk.mission_pin")
    tip = fx.tip()
    fx.login("owner-carol")
    again = fx.pin(manifest(), owners=("owner-alice", "owner-carol"))
    report["repin_other"] = summarize(again, "taskalisk.mission_pin")
    report["repin_other"]["tip_unchanged"] = fx.tip() == tip
    line = fx.result(again, "taskalisk.mission_pin")
    report["repin_other"]["pinned_by"] = None if line is None else line.get("pinned_by")

    # Concurrent amendments of an existing mission.
    fx = Fixture("concurrent-amend")
    fx.pin(manifest())
    tip_before = fx.tip()
    path_a = fx.dir / "cwd" / "a.json"
    path_b = fx.dir / "cwd" / "b.json"
    bytes_a = json.dumps(manifest(outcome="Amendment A"), indent=2).encode()
    bytes_b = json.dumps(manifest(outcome="Amendment B"), indent=2).encode()
    path_a.write_bytes(bytes_a)
    path_b.write_bytes(bytes_b)

    def pin_path(path, data):
        return [
            str(BIN),
            "mission",
            "pin",
            "--file",
            str(path),
            "--approve",
            sha256(data),
            "--store",
            str(fx.dir / "store.git"),
            "--scope",
            "o/r",
            "--trust-owner",
            "owner-alice",
        ]

    env = os.environ.copy()
    env["PATH"] = str(fx.dir / "bin") + ":" + env.get("PATH", "")
    env["HOME"] = str(fx.dir / "home")
    env["XDG_CONFIG_HOME"] = str(fx.dir / "home/.config")
    env["XDG_STATE_HOME"] = str(fx.dir / "state")
    env["FAKE_GH_STATE"] = str(fx.dir / "state.json")
    env["FAKE_GH_LOG"] = str(fx.dir / "log")
    procs = [
        subprocess.Popen(pin_path(path_a, bytes_a), cwd=fx.dir / "cwd", env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True),
        subprocess.Popen(pin_path(path_b, bytes_b), cwd=fx.dir / "cwd", env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True),
    ]
    outcomes = []
    for proc in procs:
        out, err = proc.communicate()
        codes = []
        for raw in err.splitlines():
            try:
                codes.append(json.loads(raw).get("code"))
            except json.JSONDecodeError:
                pass
        pinned = None
        changed = None
        for raw in out.splitlines():
            try:
                line = json.loads(raw)
            except json.JSONDecodeError:
                continue
            if line.get("_schema", {}).get("id") == "taskalisk.mission_pin":
                pinned = line.get("pinned")
                changed = line.get("changed")
        outcomes.append({"status": proc.returncode, "codes": codes, "pinned": pinned, "changed": changed})
    shown = fx.show()
    report["concurrent_amend"] = {
        "runs": outcomes,
        "tip_before": tip_before,
        "tip_after": fx.tip(),
        "show": summarize(shown, "taskalisk.mission"),
    }

    # Oversized file approved at the digest of the truncated prefix.
    fx = Fixture("oversized-truncated")
    body = json.dumps(manifest()).encode()
    big = body + b" " * (65536 + 10 - len(body) + 1)
    # read_capped takes MAX_BYTES+1 bytes.
    truncated = big[: 65536 + 1]
    path = fx.dir / "cwd" / "manifest.json"
    path.write_bytes(big)
    run = fx.run(
        [
            "pin",
            "--file",
            str(path),
            "--approve",
            sha256(truncated),
            "--store",
            str(fx.dir / "store.git"),
            "--scope",
            "o/r",
            "--trust-owner",
            "owner-alice",
        ]
    )
    report["oversized_truncated_approve"] = summarize(run, "taskalisk.mission_pin")
    report["oversized_truncated_approve"]["tip"] = fx.tip()
    report["oversized_truncated_approve"]["size"] = len(big)

    # Exact stored bytes match the approved file.
    fx = Fixture("exact-bytes")
    data = json.dumps(manifest(), indent=2).encode() + b"\n"
    run = fx.pin_bytes(data)
    tip = fx.tip()
    blob = fx.git(["cat-file", "blob", f"{tip}:manifest.json"])
    report["exact_bytes"] = {
        "status": run["status"],
        "stored_equals_input": blob.stdout.encode() == data or blob.stdout == data.decode(),
        "stored_sha": sha256(blob.stdout.encode() if isinstance(blob.stdout, str) else blob.stdout),
        "input_sha": sha256(data),
        "blob_len": len(blob.stdout),
        "input_len": len(data),
    }
    # git text mode may alter newlines; compare via binary.
    raw = subprocess.run(
        ["git", "--git-dir", str(fx.dir / "store.git"), "cat-file", "blob", f"{tip}:manifest.json"],
        capture_output=True,
        env={**os.environ, "HOME": str(fx.dir / "home")},
    )
    report["exact_bytes"]["stored_equals_input"] = raw.stdout == data
    report["exact_bytes"]["stored_sha"] = sha256(raw.stdout)

    # Replace refs: if history follows a replacement, show could diverge from the named commit.
    fx = Fixture("replace-ref")
    fx.pin(manifest())
    tip = fx.tip()
    forged = json.dumps(manifest(authority={"waive_merge_gates": True, "admit_plan_delta": False})).encode()
    blob = fx.git(["hash-object", "-w", "--stdin"], input_text=forged.decode()).stdout.strip()
    pin = fx.git(["rev-parse", f"{tip}:pin.json"]).stdout.strip()
    tree = fx.git(
        ["mktree"],
        input_text=f"100644 blob {blob}\tmanifest.json\n100644 blob {pin}\tpin.json\n",
    ).stdout.strip()
    replacement = fx.git(
        ["commit-tree", tree, "-m", "replacement"],
        env_extra={
            "GIT_AUTHOR_NAME": "x",
            "GIT_AUTHOR_EMAIL": "x@example.com",
            "GIT_COMMITTER_NAME": "x",
            "GIT_COMMITTER_EMAIL": "x@example.com",
        },
    ).stdout.strip()
    fx.git(["replace", tip, replacement])
    shown = fx.show()
    line = fx.result(shown, "taskalisk.mission")
    report["replace_ref"] = {
        "status": shown["status"],
        "codes": [item.get("code") for item in shown["errors"] if isinstance(item, dict)],
        "digest": None if line is None else line.get("digest"),
        "waive": None if line is None else (line.get("manifest") or {}).get("authority", {}).get("waive_merge_gates"),
        "stderr_head": shown["stderr"][:400],
    }

    # Missing blob after pin is reported corrupt or unavailable, never shown.
    fx = Fixture("missing-blob")
    fx.pin(manifest())
    tip = fx.tip()
    blob = fx.git(["rev-parse", f"{tip}:manifest.json"]).stdout.strip()
    obj = fx.dir / "store.git" / "objects" / blob[:2] / blob[2:]
    if obj.exists():
        obj.unlink()
        shown = fx.show()
        report["missing_blob"] = summarize(shown, "taskalisk.mission")
        report["missing_blob"]["object_removed"] = True
    else:
        report["missing_blob"] = {"object_removed": False, "path": str(obj)}

    # Help without required flags succeeds and names the command.
    fx = Fixture("help")
    help_run = fx.run(["--help"])
    report["help"] = {
        "status": help_run["status"],
        "has_command": any(line.get("event") == "command" and line.get("name") == "mission" for line in help_run["lines"]),
        "schemas": [
            line.get("id")
            for line in help_run["lines"]
            if line.get("event") == "schema"
        ],
    }

    # Leading blank in a task reference is refused.
    fx = Fixture("task-blank")
    run = fx.pin(manifest(authorized_tasks=[" o/r#1"]))
    report["task_leading_blank"] = summarize(run, "taskalisk.mission_pin")

    # Authority true flags survive pin and show.
    fx = Fixture("authority-true")
    run = fx.pin(manifest(authority={"waive_merge_gates": True, "admit_plan_delta": True}))
    shown = fx.show()
    line = fx.result(shown, "taskalisk.mission")
    report["authority_true"] = {
        "pin": summarize(run, "taskalisk.mission_pin"),
        "shown_authority": None if line is None else line.get("manifest", {}).get("authority"),
    }

    # Show of an earlier digest after amend-back keeps both readable.
    fx = Fixture("amend-back")
    first_bytes = json.dumps(manifest(), indent=2).encode()
    fx.pin_bytes(first_bytes)
    first_digest = sha256(first_bytes)
    fx.pin(manifest(outcome="Second pin outcome."))
    back = fx.pin_bytes(first_bytes)
    shown_old = fx.show(["--digest", first_digest])
    shown_now = fx.show()
    report["amend_back"] = {
        "pin": summarize(back, "taskalisk.mission_pin"),
        "old": summarize(shown_old, "taskalisk.mission"),
        "now": summarize(shown_now, "taskalisk.mission"),
        "old_current": None if fx.result(shown_old, "taskalisk.mission") is None else fx.result(shown_old, "taskalisk.mission").get("current"),
        "now_digest": None if fx.result(shown_now, "taskalisk.mission") is None else fx.result(shown_now, "taskalisk.mission").get("digest"),
        "first_digest": first_digest,
    }

    # GIT_DIR in the caller environment must not redirect the store.
    fx = Fixture("git-dir-env")
    other = fx.dir / "other.git"
    subprocess.run(["git", "init", "-q", "--bare", str(other)], check=True)
    data = json.dumps(manifest(), indent=2).encode()
    path = fx.dir / "cwd" / "manifest.json"
    path.write_bytes(data)
    run = fx.run(
        [
            "pin",
            "--file",
            str(path),
            "--approve",
            sha256(data),
            "--store",
            str(fx.dir / "store.git"),
            "--scope",
            "o/r",
            "--trust-owner",
            "owner-alice",
        ],
        extra_env={"GIT_DIR": str(other)},
    )
    other_tip = subprocess.run(
        ["git", "--git-dir", str(other), "rev-parse", "--verify", "-q", "refs/taskalisk/missions/W1"],
        capture_output=True,
        text=True,
    )
    report["git_dir_env"] = {
        "pin": summarize(run, "taskalisk.mission_pin"),
        "store_tip": fx.tip(),
        "other_has_ref": other_tip.returncode == 0,
    }

    OUT.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in report}, indent=2)[:12000])


if __name__ == "__main__":
    main()
