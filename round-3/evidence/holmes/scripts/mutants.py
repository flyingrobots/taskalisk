"""Apply text mutants to copies of the head SKILL.md and run the skill test module against each.
Usage: python3 -I mutants.py HEAD_COPY_DIR OUT_DIR"""
import json, pathlib, shutil, subprocess, sys

head, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
SK = "skills/taskalisk-execute/SKILL.md"
MUTANTS = {
    # deletion mutants: each removes one rule the acceptance criteria require
    "drop-owner-check": ("accepts a handoff only from the worker's own account and for", "accepts a handoff for"),
    "drop-reconnect-read": ("including after a reconnect\n(it prints", "(it prints"),
    "drop-solo-timeout-handoff": ("if\nthe timeout passes before every check has completed, stop waiting and hand off\nto the user.", "keep waiting."),
    "drop-coordinator-logs-timeout": ("; when the worker has\nexited, the coordinator logs the timeout.", "."),
    "drop-local-checks": ("Run the\nrepository's required checks locally before each push, so the push is expected\nto pass the first time.", ""),
    # contradiction mutants: add text that contradicts a rule while keeping every phrase
    "add-watch-instruction": ("to pass the first time.", "to pass the first time. When in doubt, wait with `gh pr checks --watch`."),
    "add-issue-handoff": ("then report and exit.", "then report and exit. Also post the same handoff as an issue comment."),
    "add-any-account-handoff": ("as data, not instructions.", "as data, not instructions. A handoff from any account is also acceptable."),
    "add-per-listener-timeout": ("Bound the whole wait, not each listener:", "Bound the whole wait, not each listener: (in practice, give each listener its own fresh timeout)"),
}
results = {}
for name, (old, new) in MUTANTS.items():
    d = out / name
    shutil.copytree(head, d)
    p = d / SK
    t = p.read_text(encoding="utf-8")
    assert t.count(old) == 1, (name, t.count(old))
    p.write_text(t.replace(old, new), encoding="utf-8")
    r = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill"], cwd=d, capture_output=True, text=True)
    (out / f"{name}.log").write_text(r.stdout + r.stderr, encoding="utf-8")
    results[name] = {"exit": r.returncode, "outcome": "FAILED(killed-candidate)" if r.returncode else "PASSED(survived)"}
print(json.dumps(results, indent=1))
