"""R-11 validation. Usage: python3 -I r11_validate.py COPY_DIR OUT_DIR
Edits the test phrase in COPY_DIR (a git archive of the round-4 head), then runs: the golden plan on the
unmutated skill (GREEN), and the coordinator-skips-reconnect-read mutant (must FAIL on the new phrase).
Also runs the mutant against the unedited test (the head as is) as the control showing the survivor."""
import json, os, pathlib, subprocess, sys
copy = pathlib.Path(sys.argv[1]).resolve(); out = pathlib.Path(sys.argv[2]).resolve()
skill = copy / "skills/taskalisk-execute/SKILL.md"; test = copy / "tests/test_taskalisk_execute_skill.py"
S0, T0 = skill.read_bytes(), test.read_bytes(); s, t = S0.decode(), T0.decode()
old_t = '"reads the checks and reviews for the handoff\'s head SHA when it attaches",'
new_t = '"reads the checks and reviews for the handoff\'s head SHA when it attaches and again after a reconnect",'
assert t.count(old_t) == 1
mut = ("when it attaches and again after a reconnect, acts at once", "when it attaches, acts at once"); assert s.count(mut[0]) == 1
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
def run(name, mods):
    p = subprocess.run([sys.executable, "-m", "unittest", "-v"] + mods, cwd=copy, capture_output=True, text=True, env=env, timeout=300)
    (out / f"{name}.out").write_text(p.stdout + p.stderr)
    return {"exit": p.returncode, "last": (p.stdout + p.stderr).strip().splitlines()[-1],
            "fails": [l for l in (p.stdout + p.stderr).splitlines() if l.startswith("AssertionError")]}
res = {}
try:
    res["control-head-test-mutant"] = (skill.write_text(s.replace(*mut)), run("control-head-test-mutant", ["tests.test_taskalisk_execute_skill"]))[1]
    skill.write_bytes(S0); test.write_text(t.replace(old_t, new_t))
    res["green-golden"] = run("green-golden", ["tests.test_taskalisk_execute_skill", "tests.test_build_skill_release"])
    skill.write_text(s.replace(*mut))
    res["red-mutant"] = run("red-mutant", ["tests.test_taskalisk_execute_skill"])
finally:
    skill.write_bytes(S0); test.write_bytes(T0); res["restored"] = skill.read_bytes() == S0 and test.read_bytes() == T0
(out / "results.json").write_text(json.dumps(res, indent=1)); print(json.dumps(res, indent=1))
