"""Final recheck mutant: AC1 clause qualifier. Usage: python3 -I k_recheck2_mutant.py COPY_DIR OUT_DIR. Restores SKILL.md."""
import json, os, pathlib, re, subprocess, sys
copy = pathlib.Path(sys.argv[1]).resolve(); out = pathlib.Path(sys.argv[2]).resolve()
skill = copy / "skills/taskalisk-execute/SKILL.md"; S0 = skill.read_bytes(); s = S0.decode()
old, new = "re-query check status on a schedule.", "re-query check status more often than once a minute."
rx = re.compile(r"\s+".join(map(re.escape, old.split()))); assert len(rx.findall(s)) == 1
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1"); res = {"criterion": "AC1", "old": old, "new": new}
try:
    skill.write_text(rx.sub(lambda m: new, s, count=1))
    p = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill"], cwd=copy, capture_output=True, text=True, env=env, timeout=120)
    o = p.stdout + p.stderr; (out / "recheck2-r4-requery-rate-limited.out").write_text(o)
    res.update(outcome="SURVIVED" if p.returncode == 0 else "FAILED", assertions=[l[:140] for l in o.splitlines() if l.startswith("AssertionError")])
finally:
    skill.write_bytes(S0); res["restored"] = skill.read_bytes() == S0
(out / "recheck2-mutant.json").write_text(json.dumps(res, indent=1)); print(json.dumps(res, indent=1))
