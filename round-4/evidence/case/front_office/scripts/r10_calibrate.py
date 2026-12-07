"""R-10 mutation calibration at the round-4 head. Usage: python3 -I r10_calibrate.py COPY_DIR OUT_DIR
Applies each mutant as an exact single-occurrence replacement to COPY_DIR/skills/taskalisk-execute/SKILL.md,
runs the execute-skill tests, restores the file, and records the outcome."""
import json, os, pathlib, subprocess, sys
copy = pathlib.Path(sys.argv[1]).resolve(); out = pathlib.Path(sys.argv[2]).resolve()
skill = copy / "skills/taskalisk-execute/SKILL.md"; S0 = skill.read_bytes(); s = S0.decode()
muts = {
 "baseline": None,
 "handoff-drops-head-sha": ("with its\nhead SHA, what you are waiting for", "with what you are waiting for"),
 "handoff-drops-wait-and-next-step": ("head SHA, what you are waiting for and the next step, then report", "head SHA, then report"),
 "attach-ignores-state": ("so read\nthe current state each time the listener attaches", "so note\neach time the listener attaches"),
 "stop-after-first-event": ("and keep listening until every\ncheck on the head has completed", "and stop listening after that first read, even if not every\ncheck on the head has completed"),
 "any-review-ends-window": ("Only the bot's\nreview ends the window: read", "Any review ends the window, although read"),
}
res = {}
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
try:
    for name, edit in muts.items():
        t = s
        if edit:
            assert s.count(edit[0]) == 1, name
            t = s.replace(edit[0], edit[1])
        skill.write_text(t)
        p = subprocess.run([sys.executable, "-m", "unittest", "-v", "tests.test_taskalisk_execute_skill"], cwd=copy, capture_output=True, text=True, env=env, timeout=120)
        (out / f"{name}.out").write_text(p.stdout + p.stderr)
        fails = sorted({l.split()[1] for l in (p.stdout + p.stderr).splitlines() if l.startswith("FAIL: ")})
        res[name] = {"exit": p.returncode, "failing_tests": fails}
finally:
    skill.write_bytes(S0); res["restored"] = skill.read_bytes() == S0
(out / "results.json").write_text(json.dumps(res, indent=1)); print(json.dumps(res, indent=1))
