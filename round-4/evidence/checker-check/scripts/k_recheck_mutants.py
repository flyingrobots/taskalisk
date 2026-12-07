"""Recheck mutants against the proposed test file (already applied in COPY_DIR). Whitespace-tolerant exact single match.
Usage: python3 -I k_recheck_mutants.py COPY_DIR OUT_DIR. Restores SKILL.md."""
import json, os, pathlib, re, subprocess, sys
copy = pathlib.Path(sys.argv[1]).resolve(); out = pathlib.Path(sys.argv[2]).resolve()
skill = copy / "skills/taskalisk-execute/SKILL.md"; S0 = skill.read_bytes(); s = S0.decode()
M = [
 ("AC3", "recheck-r4-trust-and-to-or", "only from the worker's own account and for the pull request's", "only from the worker's own account or for the pull request's"),
 ("AC3", "recheck-r4-worker-listens", "The coordinator listens for the completion event", "The worker listens for the completion event"),
 ("AC5", "recheck-r4-timeout-handoff-to-coordinator", "stop waiting and hand off to the user.", "stop waiting and hand off to the coordinator."),
 ("AC6", "recheck-r4-window-at-least", "10 minutes by default", "at least 10 minutes"),
 ("AC7", "recheck-r4-coordinator-logs-always", "when the worker has exited, the coordinator logs the timeout", "even while the worker runs, the coordinator logs the timeout"),
]
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1"); res = {}
try:
    skill.write_bytes(S0)
    p = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill"], cwd=copy, capture_output=True, text=True, env=env, timeout=120)
    (out / "recheck-baseline.out").write_text(p.stdout + p.stderr); res["baseline"] = p.returncode
    for ac, name, old, new in M:
        rx = re.compile(r"\s+".join(map(re.escape, old.split())))
        assert len(rx.findall(s)) == 1, name
        skill.write_text(rx.sub(lambda m: new, s, count=1))
        p = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill"], cwd=copy, capture_output=True, text=True, env=env, timeout=120)
        o = p.stdout + p.stderr; (out / f"{name}.out").write_text(o)
        res[name] = {"criterion": ac, "old": old, "new": new, "outcome": "SURVIVED" if p.returncode == 0 else "FAILED",
                     "assertions": [l[:140] for l in o.splitlines() if l.startswith("AssertionError")]}
finally:
    skill.write_bytes(S0); res["restored"] = skill.read_bytes() == S0
(out / "recheck-mutants.json").write_text(json.dumps(res, indent=1)); print(json.dumps(res, indent=1))
