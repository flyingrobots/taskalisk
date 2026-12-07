"""Round 6 front office: reproduce blind-pass survivors and calibrate two proposed follow-up assertions.
Usage: python3 -I fo_mutants.py COPY_DIR OUT_DIR. Edits only SKILL.md in COPY_DIR; restores it."""
import json, os, pathlib, subprocess, sys
copy, out = [pathlib.Path(a).resolve() for a in sys.argv[1:3]]
sk = copy / "skills/taskalisk-execute/SKILL.md"; S0 = sk.read_bytes(); s = S0.decode()
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
OLD = "repost the handoff and exit without waiting."
M = {"fo-resumed-worker-waits": (OLD, "repost the handoff and exit after waiting for it to close."),
     "fo-resumed-worker-polls": (OLD, "repost the handoff and exit, or re-query check status until it closes."),
     "fo-drop-without-waiting": (OLD, "repost the handoff and exit.")}
res = {}
try:
    for n, (o, nw) in M.items():
        assert s.count(o) == 1, n
        sk.write_text(s.replace(o, nw))
        p = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill"], cwd=copy, capture_output=True, text=True, env=env, timeout=300)
        (out / f"{n}.out").write_text(p.stdout + p.stderr); res[n] = ("FAILED" if p.returncode else "PASSED", (p.stdout + p.stderr).strip().splitlines()[-1])
        sk.write_bytes(S0)
finally:
    sk.write_bytes(S0)
res["restored"] = sk.read_bytes() == S0
(out / "results.json").write_text(json.dumps(res, indent=1)); print(json.dumps(res, indent=1))
