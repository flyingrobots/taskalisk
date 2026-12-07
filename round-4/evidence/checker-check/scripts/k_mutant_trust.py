"""One more checker mutant (AC3 acceptance rule replaced by a statement): head tests, then R-11+R-12 tests.
Usage: python3 -I k_mutant_trust.py COPY_DIR OUT_DIR. Reuses k_mutants_r12.R12 text by import-free copy."""
import json, os, pathlib, subprocess, sys, runpy
copy = pathlib.Path(sys.argv[1]).resolve(); out = pathlib.Path(sys.argv[2]).resolve()
skill = copy / "skills/taskalisk-execute/SKILL.md"; test = copy / "tests/test_taskalisk_execute_skill.py"
S0, T0 = skill.read_bytes(), test.read_bytes(); s, t = S0.decode(), T0.decode()
src = (pathlib.Path(__file__).parent / "k_mutants_r12.py").read_text()
R12 = src.split("R12 = '''", 1)[1].split("'''", 1)[0]
old_t = '"reads the checks and reviews for the handoff\'s head SHA when it attaches",'
new_t = '"reads the checks and reviews for the handoff\'s head SHA when it attaches and again after a reconnect",'
anchor = "    def test_merge_gate_and_decision_issues(self):"
t_new = t.replace(old_t, new_t).replace(anchor, R12 + anchor)
a, b = "the coordinator\naccepts a handoff only from", "the coordinator\nusually sees a handoff only from"
assert s.count(a) == 1
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1"); res = {}
try:
    skill.write_text(s.replace(a, b))
    for label, tt in (("head", t), ("r11r12", t_new)):
        test.write_text(tt)
        p = subprocess.run([sys.executable, "-m", "unittest", "-v", "tests.test_taskalisk_execute_skill"], cwd=copy, capture_output=True, text=True, env=env, timeout=120)
        o = p.stdout + p.stderr; (out / f"coordinator-sees-handoff.{label}.out").write_text(o)
        res[label] = {"exit": p.returncode, "assertions": [l[:160] for l in o.splitlines() if l.startswith("AssertionError")]}
finally:
    skill.write_bytes(S0); test.write_bytes(T0); res["restored"] = skill.read_bytes() == S0 and test.read_bytes() == T0
(out / "coordinator-sees-handoff.json").write_text(json.dumps(res, indent=1)); print(json.dumps(res, indent=1))
