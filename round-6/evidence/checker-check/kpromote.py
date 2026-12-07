"""Independent check of P-17 / R-15 (W-R-1a): extend the third asserted phrase with ' without waiting.'
in a scratch copy's test, run golden and the three survivor edits, restore both files.
Usage: python3.13 -I kpromote.py COPY OUTDIR"""
import json, os, pathlib, subprocess, sys
copy, out = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=False)
skill = copy / "skills/taskalisk-execute/SKILL.md"; test = copy / "tests/test_taskalisk_execute_skill.py"
s0, t0 = skill.read_bytes(), test.read_bytes()
OLDP = '"If you are resumed while your wait is still open, repost the handoff and exit"]'
NEWP = '"If you are resumed while your wait is still open, repost the handoff and exit without waiting."]'
assert t0.decode().count(OLDP) == 1
CMD = [sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill", "tests.test_build_skill_release"]
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
OLD = "repost the handoff and exit without waiting."
M = {"golden-extended": None,
     "k6p-waits": "repost the handoff and exit after waiting for it to close.",
     "k6p-polls": "repost the handoff and exit, or re-query check status until it closes.",
     "k6p-drop-without-waiting": "repost the handoff and exit."}
res = {}
try:
    test.write_text(t0.decode().replace(OLDP, NEWP), encoding="utf-8")
    for name, new in M.items():
        txt = s0.decode()
        if new is not None:
            assert txt.count(OLD) == 1
            skill.write_text(txt.replace(OLD, new), encoding="utf-8")
        r = subprocess.run(CMD, cwd=copy, env=env, capture_output=True, text=True)
        skill.write_bytes(s0)
        (out / f"{name}.out").write_text(r.stderr + r.stdout)
        res[name] = {"exit": r.returncode, "tail": (r.stderr + r.stdout).strip().splitlines()[-1]}
finally:
    skill.write_bytes(s0); test.write_bytes(t0)
res["restored"] = skill.read_bytes() == s0 and test.read_bytes() == t0
(out / "results.json").write_text(json.dumps(res, indent=1) + "\n")
print(json.dumps(res, indent=1))
