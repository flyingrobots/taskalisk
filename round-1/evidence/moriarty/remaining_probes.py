#!/usr/bin/env python3.13
"""Remaining offline published-scope probes for baker-street-pr-579-r1.

Imports helpers from probe_harness.py. Writes only under the Moriarty
evidence directory and temporary fixture directories.
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import probe_harness as harness  # noqa: E402

RESULTS = harness.EVIDENCE / "remaining-probe-results.json"
SETTINGS = (
    '[[agent]]\nname = "fixture-agent"\nargv = ["never-start-this-agent"]\n'
    '[seatbelt]\nbroker_socket = "/operator/seatbelt/control.sock"\n'
    'tools = ["/operator/bin/agent"]\n'
    '[github_broker]\nclient_id = "Iv1.fixture"\n'
    'key = "/operator/github/app.pem"\ninstallation = 1\n'
    'curl = "/operator/bin/curl"\ngh = "/operator/bin/gh"\n'
)


def write_operator(fx: harness.Fixture) -> Path:
    operator = fx.dir / "operator"
    operator.mkdir()
    (operator / "settings.toml").write_text(SETTINGS, encoding="utf-8")
    return operator


def ignored_reported(run: dict) -> bool:
    receipt = harness.receipt_text(run).lower()
    return "ignored" in receipt and "scope.toml" in receipt


def preview_ok(run: dict) -> bool:
    return any(
        line.get("_schema", {}).get("id") == "taskalisk.body_preview"
        for line in harness.json_lines(run["stdout"])
    )


def listed_issues(run: dict) -> bool:
    return "issues?state=open" in run["log"]


def main() -> int:
    if not harness.BIN.is_file():
        print("missing binary", harness.BIN, file=sys.stderr)
        return 2
    harness.PROBES.mkdir(parents=True, exist_ok=True)
    results: list[dict] = []

    # Preview must not treat a checkout copy as authority, and R-012 asks the
    # run to report an ignored working-tree copy.
    fx = harness.Fixture(harness.base_state())
    fx.write_checkout_scope('version = 1\nrepositories = ["evil/repo"]\nowners = []\n')
    run = fx.run(["execute", "--preview-body", f"{harness.FOREIGN}#2"], cwd=fx.repo)
    admitted = run["exit"] == 0 and preview_ok(run)
    ignored = ignored_reported(run)
    harness.record(
        results,
        "execute-preview-working-tree-not-authority",
        "Execute preview parses a checkout .taskalisk/scope.toml as authority.",
        "published other/lib#2 still previews; evil/repo is not needed for that admission",
        "NOT_REPRODUCED" if admitted else "CONFIRMED_FINDING",
        f"exit={run['exit']} preview={admitted} ignored_reported={ignored} codes={harness.error_codes(run)}",
        run,
        {"ignored_reported": ignored, "preview_ok": admitted},
    )
    harness.record(
        results,
        "execute-preview-reports-ignored-working-tree",
        "Execute preview ignores a checkout copy without reporting that it was ignored (R-012).",
        "receipt or error text names the ignored working-tree scope.toml",
        "CONFIRMED_FINDING" if admitted and not ignored else ("NOT_REPRODUCED" if ignored else "INCONCLUSIVE"),
        f"exit={run['exit']} preview={admitted} ignored_reported={ignored}",
        run,
        {"ignored_reported": ignored},
    )
    fx.cleanup()

    # Plan --repo OWNER/NAME uses cwd. From inside the checkout, R-012 should
    # report the copy; authority must remain the published file.
    fx = harness.Fixture(harness.base_state())
    fx.write_checkout_scope('version = 1\nrepositories = ["evil/repo"]\nowners = []\n')
    run = fx.run(["plan", "--repo", harness.HOME], cwd=fx.repo)
    ok = (
        run["exit"] == 0
        and harness.admitted(run, harness.FOREIGN)
        and not harness.admitted(run, "evil/repo")
        and ignored_reported(run)
    )
    harness.record(
        results,
        "plan-named-repo-from-checkout-reports-ignore",
        "plan --repo OWNER/NAME from the checkout treats the working-tree copy as authority or omits the ignore report.",
        "published other/lib admitted; evil/repo not admitted; receipt reports ignore",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} foreign={harness.admitted(run, harness.FOREIGN)} evil={harness.admitted(run, 'evil/repo')} ignored={ignored_reported(run)}",
        run,
    )
    fx.cleanup()

    # Named-repo plan from a different cwd, with the copy only in the unused
    # fixture clone. Authority must still ignore evil/repo.
    fx = harness.Fixture(harness.base_state())
    fx.write_checkout_scope('version = 1\nrepositories = ["evil/repo"]\nowners = []\n')
    run = fx.run(["plan", "--repo", harness.HOME], cwd=fx.work)
    authority_ok = harness.admitted(run, harness.FOREIGN) and not harness.admitted(run, "evil/repo")
    harness.record(
        results,
        "plan-named-repo-cwd-is-not-the-fixture-clone",
        "plan --repo OWNER/NAME parses a checkout copy that is not in the process working directory.",
        "published other/lib remains admitted; evil/repo is not admitted",
        "NOT_REPRODUCED" if run["exit"] == 0 and authority_ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} foreign={harness.admitted(run, harness.FOREIGN)} evil={harness.admitted(run, 'evil/repo')} ignored={ignored_reported(run)} cwd_copy_present={(fx.work / '.taskalisk/scope.toml').exists()}",
        run,
        {"ignored_reported": ignored_reported(run), "cwd_had_copy": (fx.work / ".taskalisk/scope.toml").exists()},
    )
    fx.cleanup()

    # Missing published file, checkout copy, and a foreign reference.
    fx = harness.Fixture(harness.base_state(scope=None))
    fx.write_checkout_scope(harness.SCOPE)
    run = fx.plan()
    ok = run["exit"] == 2 and not harness.admitted(run, harness.FOREIGN) and not listed_issues_foreign(run)
    harness.record(
        results,
        "missing-published-checkout-copy-does-not-admit-foreign-reference",
        "A checkout copy admits a foreign reference when the default branch has no published file.",
        "exit 2; other/lib not admitted; foreign issue not listed",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} admitted={harness.admitted(run, harness.FOREIGN)} codes={harness.error_codes(run)} foreign_listed={listed_issues_foreign(run)}",
        run,
    )
    fx.cleanup()

    # C1 remains after published admission.
    state = harness.base_state()
    state["issues"][f"{harness.FOREIGN}#2"]["association"] = "NONE"
    state["issues"][f"{harness.FOREIGN}#2"]["author"] = "stranger"
    fx = harness.Fixture(state)
    run = fx.plan()
    findings = [
        line
        for line in harness.json_lines(run["stdout"])
        if line.get("code") == "issue.untrusted" and line.get("subject") == f"{harness.FOREIGN}#2"
    ]
    opaque = any(
        line.get("id") == f"{harness.FOREIGN}#2" and line.get("untrusted") is True
        for line in harness.json_lines(run["stdout"])
    )
    ok = run["exit"] == 0 and findings and opaque
    harness.record(
        results,
        "untrusted-author-in-admitted-repository-is-not-a-node",
        "Admitting a published repository skips C1 for an untrusted author.",
        "plan succeeds; other/lib#2 is issue.untrusted and opaque",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} untrusted_finding={bool(findings)} opaque={opaque}",
        run,
    )
    fx.cleanup()

    # Doctor still rejects plan-style --trust-repo on a live diagnosis.
    fx = harness.Fixture(harness.base_state())
    run = fx.run(["doctor", "--repo", harness.HOME, "--trust-repo", harness.FOREIGN], cwd=fx.repo)
    harness.record(
        results,
        "doctor-still-rejects-plan-style-trust-repo",
        "Live doctor accepts --trust-repo as a read-scope widening flag.",
        "usage failure; published scope is not the question",
        "NOT_REPRODUCED" if run["exit"] == 3 else "INCONCLUSIVE",
        f"exit={run['exit']} codes={harness.error_codes(run)} stderr={run['stderr'][:200]}",
        run,
    )
    fx.cleanup()

    # Out-of-scope remedy names the published file and CLI flags.
    fx = harness.Fixture(harness.base_state(scope=None))
    run = fx.plan()
    remedy = ""
    for line in harness.json_lines(run["stderr"]):
        if line.get("code") == "frontmatter.invalid":
            remedy = str(line.get("remedy") or "")
    ok = run["exit"] == 2 and ".taskalisk/scope.toml" in remedy and "--trust-repo" in remedy
    harness.record(
        results,
        "out-of-scope-remedy-names-published-file-and-flags",
        "An out-of-scope finding omits the published-file or CLI grant remedy (R-010).",
        "frontmatter.invalid remedy names .taskalisk/scope.toml and --trust-repo",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} remedy={remedy!r} codes={harness.error_codes(run)}",
        run,
        {"remedy": remedy},
    )
    fx.cleanup()

    # Execute dry-run wiring: valid published file, operator settings outside
    # the checkout. The run may later fail on main/sandbox checks; the oracle
    # is that published trees were read and the foreign issue was listed.
    fx = harness.Fixture(harness.base_state())
    write_operator(fx)
    run = fx.run(
        ["execute", "--dry-run", "--repo", ".", "--config-dir", "../operator"],
        cwd=fx.repo,
    )
    loaded = "/git/trees/" in run["log"]
    foreign_read = "other/lib" in run["log"] or "repos/other/lib" in run["log"]
    harness.record(
        results,
        "execute-dry-run-loads-published-scope",
        "Execute preflight still uses a home-owner-only scope.",
        "gh log includes git trees and a read of the published foreign repository",
        "NOT_REPRODUCED" if loaded and foreign_read else ("CONFIRMED_FINDING" if not loaded else "INCONCLUSIVE"),
        f"exit={run['exit']} trees={loaded} foreign_read={foreign_read} codes={harness.error_codes(run)}",
        run,
    )
    fx.cleanup()

    fx = harness.Fixture(harness.base_state(scope="version = 2\nrepositories = []\nowners = []\n"))
    write_operator(fx)
    run = fx.run(
        ["execute", "--dry-run", "--repo", ".", "--config-dir", "../operator"],
        cwd=fx.repo,
    )
    codes = harness.error_codes(run)
    closed = run["exit"] != 0 and not listed_issues(run)
    harness.record(
        results,
        "execute-dry-run-invalid-published-file",
        "Execute dry-run treats an invalid published file as a successful home-owner plan.",
        "non-zero exit and no issue listing",
        "NOT_REPRODUCED" if closed else "CONFIRMED_FINDING",
        f"exit={run['exit']} codes={codes} listed={listed_issues(run)}",
        run,
        {"codes": codes},
    )
    fx.cleanup()

    fx = harness.Fixture(harness.base_state())
    write_operator(fx)
    fx.write_checkout_scope('version = 1\nrepositories = ["evil/repo"]\nowners = []\n')
    run = fx.run(
        ["execute", "--dry-run", "--repo", ".", "--config-dir", "../operator"],
        cwd=fx.repo,
    )
    ignored = ignored_reported(run)
    evil = "evil/repo" in run["log"]
    harness.record(
        results,
        "execute-dry-run-ignores-and-reports-working-tree",
        "Execute dry-run parses a checkout copy or omits the R-012 ignore report.",
        "receipt reports ignore; evil/repo is not fetched",
        "NOT_REPRODUCED" if ignored and not evil else "CONFIRMED_FINDING",
        f"exit={run['exit']} ignored={ignored} evil_in_log={evil} codes={harness.error_codes(run)}",
        run,
    )
    fx.cleanup()

    # Working-tree symlink copy: existence is enough to report ignore; the
    # symlink must not become authority.
    fx = harness.Fixture(harness.base_state())
    target = fx.repo / "elsewhere.toml"
    target.write_text('version = 1\nrepositories = ["evil/repo"]\nowners = []\n', encoding="utf-8")
    (fx.repo / ".taskalisk").mkdir()
    os.symlink(target, fx.repo / ".taskalisk" / "scope.toml")
    run = fx.plan()
    ok = (
        run["exit"] == 0
        and harness.admitted(run, harness.FOREIGN)
        and not harness.admitted(run, "evil/repo")
        and ignored_reported(run)
    )
    harness.record(
        results,
        "working-tree-symlink-copy-is-ignored",
        "A working-tree symlink at .taskalisk/scope.toml is followed as authority.",
        "published other/lib admitted; evil/repo not admitted; ignore reported",
        "NOT_REPRODUCED" if ok else "CONFIRMED_FINDING",
        f"exit={run['exit']} foreign={harness.admitted(run, harness.FOREIGN)} evil={harness.admitted(run, 'evil/repo')} ignored={ignored_reported(run)}",
        run,
    )
    fx.cleanup()

    # Operator settings cannot grant a repositories key (R-013 not shipped).
    fx = harness.Fixture(harness.base_state(scope=None))
    write_operator(fx)
    settings = fx.dir / "operator" / "settings.toml"
    settings.write_text(SETTINGS + 'repositories = ["other/lib"]\n', encoding="utf-8")
    run = fx.run(
        ["execute", "--dry-run", "--repo", ".", "--config-dir", "../operator"],
        cwd=fx.repo,
    )
    granted = "other/lib" in run["log"]
    harness.record(
        results,
        "operator-settings-repositories-key-does-not-grant-scope",
        "Operator settings grant a published-style repositories list (R-013 shipped).",
        "foreign repository is not read from an operator repositories key",
        "NOT_REPRODUCED" if not granted else "CONFIRMED_FINDING",
        f"exit={run['exit']} granted={granted} codes={harness.error_codes(run)}",
        run,
    )
    fx.cleanup()

    RESULTS.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(results, indent=2))
    return 0


def listed_issues_foreign(run: dict) -> bool:
    return "repos/other/lib/issues" in run["log"] or "owner0=other" in run["log"]


if __name__ == "__main__":
    raise SystemExit(main())
