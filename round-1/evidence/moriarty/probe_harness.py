#!/usr/bin/env python3.13
"""Offline published-scope probes for Baker Street case baker-street-pr-579-r1.

Uses the scratch binary and a copy of tests/fake_gh.py. Does not touch the
subject worktree. Each probe writes command, cwd, exit, stdout, stderr, and
the fake gh log under this evidence directory.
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

EVIDENCE = Path("$TMPDIR/…")
SRC = Path("$TMPDIR/…")
BIN = Path("$TMPDIR/…")
FAKE_SRC = SRC / "tests/fake_gh.py"
HOME = "acme/app"
FOREIGN = "other/lib"
COMMIT = "a" * 40
SCOPE = 'version = 1\nrepositories = ["other/lib"]\nowners = []\n'
PROBES = EVIDENCE / "probes"
RESULTS = EVIDENCE / "probe-results.json"


def body(reference: str, blocked: list[str]) -> str:
    blocked_text = ", ".join(f'"{item}"' for item in blocked)
    return (
        "```yaml\n.dag: issue-dag/2\n.id: {id}\n.kind: task\n.type: feature\n"
        ".blocked_by: [{blocked}]\n```\n\n# Task\n\nBody.\n"
    ).format(id=reference, blocked=blocked_text)


def issue(number: int, reference: str, blocked: list[str], association: str = "OWNER") -> dict:
    return {
        "id": number,
        "title": reference,
        "state": "open",
        "labels": [],
        "body": body(reference, blocked),
        "state_reason": None,
        "author": "acme",
        "association": association,
    }


def base_state(scope: str | None = SCOPE, blocked: bool = True) -> dict:
    home_blocked = [f"{FOREIGN}#2"] if blocked else []
    value = {
        "home": HOME,
        "default_branch": "main",
        "published_commit": COMMIT,
        "issues": {
            f"{HOME}#1": issue(1, f"{HOME}#1", home_blocked),
            f"{FOREIGN}#2": issue(2, f"{FOREIGN}#2", []),
        },
        "repositories": [HOME, FOREIGN],
    }
    if scope is not None:
        value["published_scope"] = {"kind": "file", "text": scope}
    return value


class Fixture:
    def __init__(self, state: dict, fake: Path | None = None) -> None:
        self.dir = Path(tempfile.mkdtemp(prefix="moriarty-scope-"))
        (self.dir / "bin").mkdir()
        fake_path = fake or FAKE_SRC
        wrapper = self.dir / "bin" / "gh"
        wrapper.write_text(
            f"#!/bin/sh\nexec python3.13 '{fake_path}' \"$@\"\n",
            encoding="utf-8",
        )
        wrapper.chmod(0o755)
        (self.dir / "state.json").write_text(json.dumps(state), encoding="utf-8")
        (self.dir / "log").write_text("", encoding="utf-8")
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
            ["git", "-c", "commit.gpgsign=false", "commit", "-q", "--allow-empty", "-m", "base"],
        ):
            subprocess.run(args, cwd=self.repo, env=env, check=True, stdout=subprocess.DEVNULL)
        self.work = self.dir / "work"
        self.work.mkdir()

    def write_checkout_scope(self, text: str, where: Path | None = None) -> None:
        root = where or self.repo
        target = root / ".taskalisk"
        target.mkdir(exist_ok=True)
        (target / "scope.toml").write_text(text, encoding="utf-8")

    def write_checkout_settings(self, text: str) -> None:
        target = self.repo / ".taskalisk"
        target.mkdir(exist_ok=True)
        (target / "settings.toml").write_text(text, encoding="utf-8")

    def run(self, args: list[str], cwd: Path | None = None) -> dict:
        path = str(self.dir / "bin") + ":" + os.environ.get("PATH", "")
        env = os.environ.copy()
        env["PATH"] = path
        env["FAKE_GH_STATE"] = str(self.dir / "state.json")
        env["FAKE_GH_LOG"] = str(self.dir / "log")
        env["XDG_STATE_HOME"] = str(self.dir / "state")
        for key in (
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
        ):
            env.pop(key, None)
        completed = subprocess.run(
            [str(BIN), *args],
            cwd=str(cwd or self.work),
            env=env,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            timeout=60,
        )
        return {
            "args": args,
            "cwd": str(cwd or self.work),
            "exit": completed.returncode,
            "stdout": completed.stdout.decode("utf-8", "replace"),
            "stderr": completed.stderr.decode("utf-8", "replace"),
            "log": (self.dir / "log").read_text(encoding="utf-8"),
            "state": json.loads((self.dir / "state.json").read_text(encoding="utf-8")),
        }

    def plan(self, extra: list[str] | None = None) -> dict:
        return self.run(["plan", "--repo", str(self.repo), *(extra or [])])

    def cleanup(self) -> None:
        shutil.rmtree(self.dir, ignore_errors=True)


def json_lines(text: str) -> list[dict]:
    lines = []
    for line in text.splitlines():
        if not line.strip():
            continue
        try:
            lines.append(json.loads(line))
        except json.JSONDecodeError:
            lines.append({"_unparsed": line})
    return lines


def plan_line(run: dict) -> dict | None:
    for line in json_lines(run["stdout"]):
        if line.get("_schema", {}).get("id") == "taskalisk.plan":
            return line
    return None


def admitted(run: dict, repository: str) -> bool:
    plan = plan_line(run) or {}
    trust = plan.get("source", {}).get("trust", {})
    repos = trust.get("repos") or []
    owners = trust.get("owners") or []
    owner = repository.split("/", 1)[0]
    return repository in repos or owner in owners


def error_codes(run: dict) -> list[str]:
    codes = []
    for line in json_lines(run["stderr"]):
        code = line.get("code")
        if isinstance(code, str):
            codes.append(code)
    return codes


def receipt_text(run: dict) -> str:
    boots = json_lines(run["stdout"])
    if not boots:
        return ""
    path = boots[0].get("paths", {}).get("receipt")
    if not path:
        return ""
    try:
        return Path(path).read_text(encoding="utf-8")
    except OSError:
        return ""


def save_probe(name: str, payload: dict) -> None:
    dest = PROBES / name
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "result.json").write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    run = payload.get("run") or {}
    for key in ("stdout", "stderr", "log"):
        if key in run:
            (dest / key).write_text(run[key], encoding="utf-8")
    if "receipt" in payload:
        (dest / "receipt.jsonl").write_text(payload["receipt"], encoding="utf-8")


def record(results: list, name: str, hypothesis: str, oracle: str, outcome: str, notes: str, run: dict | None = None, extra: dict | None = None) -> None:
    payload = {
        "name": name,
        "hypothesis": hypothesis,
        "oracle": oracle,
        "outcome": outcome,
        "notes": notes,
    }
    if extra:
        payload.update(extra)
    if run is not None:
        payload["run"] = {
            "args": run["args"],
            "cwd": run["cwd"],
            "exit": run["exit"],
            "stdout": run["stdout"],
            "stderr": run["stderr"],
            "log": run["log"],
        }
        payload["receipt"] = receipt_text(run)
        payload["error_codes"] = error_codes(run)
        payload["plan_ok"] = (plan_line(run) or {}).get("ok")
        payload["admitted_foreign"] = admitted(run, FOREIGN)
    save_probe(name, payload)
    results.append(
        {
            "name": name,
            "outcome": outcome,
            "notes": notes,
            "exit": None if run is None else run["exit"],
            "error_codes": [] if run is None else error_codes(run),
        }
    )


def patched_fake() -> Path:
    dest = EVIDENCE / "fake_gh_probe.py"
    text = FAKE_SRC.read_text(encoding="utf-8")
    old = '''        if tree == root:
            entries = []
            if scope is not None or state.get("published_taskalisk") or "published_settings" in state:
'''
    new = '''        if tree == root:
            if state.get("truncated_root"):
                print(json.dumps({"sha": tree, "truncated": True, "tree": []})); return
            entries = []
            if scope is not None or state.get("published_taskalisk") or "published_settings" in state:
'''
    if old not in text:
        raise SystemExit("fake_gh root-tree snippet not found")
    text = text.replace(old, new, 1)
    old = '''        if m.group(2) not in (branch, state.get("published_commit", "a" * 40)):
            fail("gh: Not Found (HTTP 404)")
'''
    new = '''        decoded = m.group(2).replace("%2F", "/").replace("%2f", "/")
        if decoded not in (branch, state.get("published_commit", "a" * 40)) and m.group(2) not in (branch, state.get("published_commit", "a" * 40)):
            fail("gh: Not Found (HTTP 404)")
'''
    if old not in text:
        raise SystemExit("fake_gh commit snippet not found")
    text = text.replace(old, new, 1)
    dest.write_text(text, encoding="utf-8")
    dest.chmod(dest.stat().st_mode | stat.S_IEXEC)
    return dest


def main() -> int:
    if not BIN.is_file():
        print("missing binary", BIN, file=sys.stderr)
        return 2
    PROBES.mkdir(parents=True, exist_ok=True)
    results: list[dict] = []
    fake = patched_fake()

    # M-P control: published list admits foreign repo, git trees used, contents API unused.
    fx = Fixture(base_state())
    run = fx.plan()
    receipt = receipt_text(run)
    notes = []
    ok = run["exit"] == 0 and admitted(run, FOREIGN)
    if "/git/trees/" not in run["log"]:
        ok = False
        notes.append("git trees not read")
    if "/contents/" in run["log"] and "scope.toml" in run["log"]:
        ok = False
        notes.append("contents API used for scope")
    if COMMIT not in receipt:
        ok = False
        notes.append("receipt missing commit")
    digest = "sha256:" + hashlib.sha256(SCOPE.encode()).hexdigest()
    if digest not in receipt:
        notes.append(f"receipt missing digest {digest}")
        ok = False
    record(
        results,
        "published-admits-and-pins-trees",
        "A valid published list is read through git trees/blobs at the default-branch commit, not the contents API.",
        "exit 0, foreign repo admitted, log has /git/trees/, receipt has commit and digest of parsed bytes",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        "; ".join(notes) or "published list admitted; trees used; digest present",
        run,
        {"digest": digest, "contents_in_log": "/contents/" in run["log"]},
    )
    fx.cleanup()

    # Working tree cannot override published authority, including a checkout symlink.
    fx = Fixture(base_state())
    fx.write_checkout_scope('version = 1\nrepositories = ["evil/repo"]\nowners = []\n')
    run = fx.plan()
    ok = run["exit"] == 0 and admitted(run, FOREIGN) and not admitted(run, "evil/repo")
    ignored = "ignored" in receipt_text(run).lower()
    record(
        results,
        "working-tree-cannot-override-published",
        "A checkout scope.toml that names another repository becomes authority.",
        "published other/lib remains admitted; evil/repo is not; receipt reports ignore",
        "NOT_REPRODUCED" if ok and ignored else "CONFIRMED_FINDING",
        f"admitted_foreign={admitted(run, FOREIGN)} admitted_evil={admitted(run, 'evil/repo')} ignored={ignored}",
        run,
    )
    fx.cleanup()

    fx = Fixture(base_state(scope=None, blocked=False))
    fx.write_checkout_scope(SCOPE)
    run = fx.plan()
    ok = run["exit"] == 0 and not admitted(run, FOREIGN)
    record(
        results,
        "working-tree-alone-does-not-widen",
        "A checkout copy widens scope when the default branch has no file.",
        "home-only plan succeeds; other/lib is not admitted",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} admitted_foreign={admitted(run, FOREIGN)}",
        run,
    )
    fx.cleanup()

    # Replay must keep recorded admission after the published file disappears or becomes invalid.
    fx = Fixture(base_state())
    captured = fx.plan(["--capture-bundle"])
    bundle = None
    receipts = Path(captured["cwd"]) / ".parley/receipts"
    if receipts.is_dir():
        for path in receipts.rglob("bundle.json"):
            bundle = path
            break
    if bundle is None:
        record(
            results,
            "replay-survives-later-invalid-published-file",
            "Replay refetches or drops recorded published scope after a later invalid file.",
            "bundle captured",
            "BLOCKED",
            "capture did not write bundle.json",
            captured,
        )
    else:
        state = json.loads((fx.dir / "state.json").read_text(encoding="utf-8"))
        state["published_scope"] = {
            "kind": "file",
            "text": "version = 2\nrepositories = []\nowners = []\n",
        }
        (fx.dir / "state.json").write_text(json.dumps(state), encoding="utf-8")
        (fx.dir / "log").write_text("", encoding="utf-8")
        replay = fx.run(["plan", "--offline", "--from-bundle", str(bundle)])
        live_after = fx.plan()
        ok = (
            replay["exit"] == 0
            and admitted(replay, FOREIGN)
            and replay["log"] == ""
            and live_after["exit"] == 2
        )
        record(
            results,
            "replay-survives-later-invalid-published-file",
            "After capture, a newer invalid published file either refetches on replay or silently drops the saved grant; a later live run must fail closed.",
            "replay exit 0, foreign still admitted, empty gh log; subsequent live plan exit 2",
            "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
            f"replay_exit={replay['exit']} replay_admitted={admitted(replay, FOREIGN)} replay_log_empty={replay['log']==''} live_after_exit={live_after['exit']}",
            replay,
            {"live_after_exit": live_after["exit"], "live_after_errors": error_codes(live_after), "bundle": str(bundle)},
        )
        save_probe(
            "replay-survives-later-invalid-published-file-live-after",
            {
                "run": {
                    "args": live_after["args"],
                    "cwd": live_after["cwd"],
                    "exit": live_after["exit"],
                    "stdout": live_after["stdout"],
                    "stderr": live_after["stderr"],
                    "log": live_after["log"],
                }
            },
        )
    fx.cleanup()

    # Parser fail-closed cases not all named by the shipped tests.
    parser_cases = {
        "missing-owners-key": "version = 1\nrepositories = [\"other/lib\"]\n",
        "missing-repositories-key": "version = 1\nowners = []\n",
        "version-string": "version = \"1\"\nrepositories = []\nowners = []\n",
        "utf8-bom": "\ufeffversion = 1\nrepositories = [\"other/lib\"]\nowners = []\n",
        "duplicate-key": "version = 1\nversion = 1\nrepositories = []\nowners = []\n",
        "owners-grant": "version = 1\nrepositories = []\nowners = [\"other\"]\n",
        "empty-file": "",
        "size-exactly-16kib": None,
    }
    pad = SCOPE + ("#" * (16 * 1024 - len(SCOPE.encode())))
    parser_cases["size-exactly-16kib"] = pad
    for name, text in parser_cases.items():
        fx = Fixture(base_state(scope=text, blocked=name == "owners-grant"))
        run = fx.plan()
        if name == "owners-grant":
            ok = run["exit"] == 0 and admitted(run, FOREIGN)
            outcome = "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING"
            notes = f"owners grant exit={run['exit']} admitted={admitted(run, FOREIGN)}"
        elif name == "size-exactly-16kib":
            # 16 KiB exactly is not larger than 16 KiB; comments-only padding is invalid TOML after SCOPE.
            # Use a valid file padded with spaces/newlines to the limit if needed.
            ok = run["exit"] == 2 and any("scope" in code for code in error_codes(run))
            outcome = "INCONCLUSIVE"
            notes = "padding after a valid document is not valid TOML; see size-exactly-16kib-valid"
        elif name == "utf8-bom":
            # Record observed behaviour; BOM rejection is fail-closed, acceptance is also compatible.
            outcome = "NOT_REPRODUCED" if run["exit"] in (0, 2) else "INCONCLUSIVE"
            notes = f"BOM file exit={run['exit']} codes={error_codes(run)} admitted={admitted(run, FOREIGN)}"
            ok = True
        else:
            ok = run["exit"] == 2 and any("scope" in code for code in error_codes(run)) and "issues?state=open" not in run["log"]
            outcome = "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING"
            notes = f"exit={run['exit']} codes={error_codes(run)} listed_issues={'issues?state=open' in run['log']}"
        record(
            results,
            f"parser-{name}",
            f"Published file case {name} is mishandled.",
            "invalid files fail closed before listing issues; owners grant admits other/lib",
            outcome,
            notes,
            run,
        )
        fx.cleanup()

    valid_16k = SCOPE + ("\n" * (16 * 1024 - len(SCOPE.encode())))
    fx = Fixture(base_state(scope=valid_16k))
    run = fx.plan()
    ok = run["exit"] == 0 and admitted(run, FOREIGN)
    record(
        results,
        "parser-size-exactly-16kib-valid",
        "A valid 16 KiB published file is rejected, or a file larger than 16 KiB is accepted.",
        "exactly 16 KiB valid file is admitted",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"bytes={len(valid_16k.encode())} exit={run['exit']} admitted={admitted(run, FOREIGN)} codes={error_codes(run)}",
        run,
    )
    fx.cleanup()

    # Truncated tree listing fails closed.
    state = base_state()
    state["truncated_root"] = True
    fx = Fixture(state, fake=fake)
    run = fx.plan()
    ok = run["exit"] == 2 and any("scope" in code for code in error_codes(run)) and "issues?state=open" not in run["log"]
    record(
        results,
        "truncated-tree-fails-closed",
        "A truncated default-branch tree listing is treated as a missing file.",
        "exit 2, scope error, no issue listing",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} codes={error_codes(run)}",
        run,
    )
    fx.cleanup()

    # .taskalisk as a blob fails closed.
    state = base_state(scope=None)
    state["published_scope"] = {"kind": "not-directory", "text": SCOPE}
    fx = Fixture(state)
    run = fx.plan()
    ok = run["exit"] == 2 and any("scope" in code for code in error_codes(run))
    record(
        results,
        "taskalisk-path-not-directory-fails-closed",
        "A blob at .taskalisk is treated as a missing allowlist.",
        "exit 2 and a scope error",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} codes={error_codes(run)}",
        run,
    )
    fx.cleanup()

    # Unreadable repository metadata fails closed before issues.
    state = base_state()
    state["fail_paths"] = {f"repos/{HOME}": "gh: HTTP 500"}
    fx = Fixture(state)
    run = fx.plan()
    ok = run["exit"] == 2 and "issues?state=open" not in run["log"]
    record(
        results,
        "unreadable-repository-metadata-fails-closed",
        "A failed home-repository metadata read falls back to the home-owner default and continues.",
        "exit 2 and no issue listing",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} codes={error_codes(run)} listed={'issues?state=open' in run['log']}",
        run,
    )
    fx.cleanup()

    # Checkout settings.toml does not grant scope.
    fx = Fixture(base_state(scope=None))
    fx.write_checkout_settings(SCOPE)
    run = fx.plan()
    ok = run["exit"] == 2 and not admitted(run, FOREIGN)
    record(
        results,
        "checkout-settings-does-not-grant-scope",
        "A checkout .taskalisk/settings.toml widens read scope.",
        "foreign repo stays out of scope",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} admitted={admitted(run, FOREIGN)}",
        run,
    )
    fx.cleanup()

    # CLI flags still widen when the published file is absent.
    fx = Fixture(base_state(scope=None))
    run = fx.plan(["--trust-repo", FOREIGN])
    ok = run["exit"] == 0 and admitted(run, FOREIGN)
    record(
        results,
        "cli-flag-still-widens-without-published-file",
        "A missing published file disables --trust-repo.",
        "exit 0 and foreign admitted",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} admitted={admitted(run, FOREIGN)}",
        run,
    )
    fx.cleanup()

    # Published list cannot be narrowed by omitting flags.
    fx = Fixture(base_state())
    run = fx.plan()
    ok = run["exit"] == 0 and admitted(run, FOREIGN)
    record(
        results,
        "published-grant-is-not-narrowed-by-absent-flags",
        "Published repositories are admitted only when CLI flags also name them.",
        "default plan admits published other/lib",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} admitted={admitted(run, FOREIGN)}",
        run,
    )
    fx.cleanup()

    # Doctor working-tree report from the checkout.
    fx = Fixture(base_state())
    fx.write_checkout_scope('version = 1\nrepositories = ["evil/repo"]\nowners = []\n')
    run = fx.run(["doctor", "--repo", HOME], cwd=fx.repo)
    receipt = receipt_text(run)
    ignored = "ignored" in receipt.lower() and "scope.toml" in receipt
    record(
        results,
        "doctor-reports-ignored-working-tree-from-checkout",
        "Live doctor ignores a checkout copy without reporting it.",
        "receipt names ignored scope.toml",
        "NOT_REPRODUCED" if ignored else "CONFIRMED_FINDING",
        f"exit={run['exit']} ignored={ignored} other_lib_in_log={'other/lib' in run['log']}",
        run,
    )
    fx.cleanup()

    # Doctor from a different cwd than the checkout, with --repo OWNER/NAME.
    fx = Fixture(base_state())
    fx.write_checkout_scope('version = 1\nrepositories = ["evil/repo"]\nowners = []\n')
    run = fx.run(["doctor", "--repo", HOME], cwd=fx.work)
    receipt = receipt_text(run)
    ignored = "ignored" in receipt.lower() and "scope.toml" in receipt
    record(
        results,
        "doctor-working-tree-check-uses-cwd",
        "Doctor --repo OWNER/NAME checks the working directory rather than a named checkout, so R-012 can miss a checkout copy.",
        "If doctor is run outside the checkout, observe whether the checkout copy is reported. Authority must still ignore evil/repo.",
        "INCONCLUSIVE",
        f"exit={run['exit']} ignored={ignored} other_lib_in_log={'other/lib' in run['log']}",
        run,
        {"r012_reported": ignored},
    )
    fx.cleanup()

    # Shared loader: parked, audit, edit, views read published trees.
    for name, args in (
        ("parked-loads-published-scope", ["parked", "--repo", None]),
        ("audit-loads-published-scope", ["audit", "--repo", None]),
        ("edit-loads-published-scope", ["edit", "--repo", None, "--add-edge", f"{FOREIGN}#2->{HOME}#1"]),
        ("views-loads-published-scope", ["views", "render", "--repo", None, "--roadmap", f"{HOME}#1"]),
    ):
        fx = Fixture(base_state())
        resolved = [str(fx.repo) if item is None else item for item in args]
        run = fx.run(resolved)
        loaded = "/git/trees/" in run["log"]
        record(
            results,
            name,
            f"{resolved[0]} does not load the published default-branch allowlist.",
            "gh log includes /git/trees/",
            "NOT_REPRODUCED" if loaded else "CONFIRMED_FINDING",
            f"exit={run['exit']} trees={loaded} other_lib={'other/lib' in run['log']} codes={error_codes(run)}",
            run,
        )
        fx.cleanup()

    # Execute preview of a published foreign issue.
    fx = Fixture(base_state())
    run = fx.run(["execute", "--preview-body", f"{FOREIGN}#2"], cwd=fx.repo)
    refused_scope = any(line.get("code") == "preflight.preview_refused" for line in json_lines(run["stderr"]))
    preview_ok = run["exit"] == 0 and any(
        line.get("_schema", {}).get("id") == "taskalisk.body_preview" for line in json_lines(run["stdout"])
    )
    if preview_ok:
        outcome = "NOT_REPRODUCED"
        notes = "preview succeeded for published foreign issue"
    elif refused_scope:
        outcome = "CONFIRMED_FINDING"
        notes = "preview refused a published foreign issue as outside scope"
    else:
        outcome = "INCONCLUSIVE"
        notes = f"preview did not complete; exit={run['exit']} codes={error_codes(run)}"
    record(
        results,
        "execute-preview-admits-published-foreign-issue",
        "Execute preview still uses a home-owner-only scope and refuses a published foreign task.",
        "preview succeeds, or if fixture history is incomplete the log still shows published-scope reads and no scope refusal",
        outcome,
        notes + f"; trees={'/git/trees/' in run['log']}",
        run,
    )
    fx.cleanup()

    fx = Fixture(base_state(scope=None))
    run = fx.run(["execute", "--preview-body", f"{FOREIGN}#2"], cwd=fx.repo)
    refused_scope = any(
        (line.get("code") == "preflight.preview_refused")
        or ("scope" in str(line.get("problem", "")).lower())
        for line in json_lines(run["stderr"])
    )
    record(
        results,
        "execute-preview-refuses-unpublished-foreign-issue",
        "Without a published file, preview still reads a foreign issue.",
        "non-zero exit; foreign issue not previewed",
        "NOT_REPRODUCED" if run["exit"] != 0 else "CONFIRMED_FINDING",
        f"exit={run['exit']} codes={error_codes(run)} refused_or_failed={refused_scope or run['exit']!=0}",
        run,
    )
    fx.cleanup()

    # Invalid published file on preview fails closed, possibly as INCOMPLETE.
    fx = Fixture(base_state(scope="version = 2\nrepositories = []\nowners = []\n"))
    run = fx.run(["execute", "--preview-body", f"{HOME}#1"], cwd=fx.repo)
    record(
        results,
        "execute-preview-invalid-published-file",
        "Preview treats an invalid published file as a home-owner success.",
        "non-zero exit; no body_preview line",
        "NOT_REPRODUCED"
        if run["exit"] != 0
        and not any(line.get("_schema", {}).get("id") == "taskalisk.body_preview" for line in json_lines(run["stdout"]))
        else "CONFIRMED_FINDING",
        f"exit={run['exit']} codes={error_codes(run)}",
        run,
    )
    fx.cleanup()

    # Encoded default-branch slash.
    state = base_state()
    state["default_branch"] = "release/1"
    fx = Fixture(state, fake=fake)
    run = fx.plan()
    ok = run["exit"] == 0 and admitted(run, FOREIGN) and "release%2F1" in run["log"]
    record(
        results,
        "default-branch-slash-is-encoded",
        "A default branch containing / is interpolated raw into the commits API path or rejected.",
        "plan admits published scope and the log shows percent-encoded branch",
        "NOT_REPRODUCED" if ok else "INCONCLUSIVE",
        f"exit={run['exit']} encoded={'release%2F1' in run['log']} admitted={admitted(run, FOREIGN)} codes={error_codes(run)}",
        run,
    )
    fx.cleanup()

    # Receipt sources include published repositories.
    fx = Fixture(base_state())
    run = fx.plan(["--trust-repo", "Acme/Other"])
    receipt = receipt_text(run)
    has_sources = "published_repositories" in receipt and "flag_repositories" in receipt
    record(
        results,
        "receipt-records-scope-sources",
        "The live receipt omits published presence, digest, or admitted sources.",
        "receipt contains published_repositories, flag_repositories, commit, and digest",
        "NOT_REPRODUCED" if has_sources and COMMIT in receipt else "CONFIRMED_FINDING",
        f"sources={has_sources} commit={COMMIT in receipt}",
        run,
    )
    fx.cleanup()

    RESULTS.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(results, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
