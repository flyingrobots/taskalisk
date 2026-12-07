"""Watson recall: R-15 minimal variant (test-only). Extend the asserted phrase to end '...and exit without waiting.'
Usage: python3 -I validate_r15_min.py COPY_DIR OUT_DIR. Restores both files."""
import json, os, pathlib, subprocess, sys
copy, out = [pathlib.Path(a).resolve() for a in sys.argv[1:3]]; out.mkdir(exist_ok=True)
sk = copy / "skills/taskalisk-execute/SKILL.md"; ts = copy / "tests/test_taskalisk_execute_skill.py"
S0, T0 = sk.read_bytes(), ts.read_bytes(); env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
OLD_T = '"If you are resumed while your wait is still open, repost the handoff and exit"]:'
NEW_T = '"If you are resumed while your wait is still open, repost the handoff and exit without waiting."]:'
OLD = "repost the handoff and exit without waiting."
M = {"golden-min": None, "fo-resumed-worker-waits": "repost the handoff and exit after waiting for it to close.",
     "fo-resumed-worker-polls": "repost the handoff and exit, or re-query check status until it closes.",
     "fo-drop-without-waiting": "repost the handoff and exit."}
res = {}
try:
    s, t = S0.decode(), T0.decode(); assert t.count(OLD_T) == 1 and s.count(OLD) == 1
    ts.write_text(t.replace(OLD_T, NEW_T))
    for n, nw in M.items():
        sk.write_text(s if nw is None else s.replace(OLD, nw))
        p = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill", "tests.test_build_skill_release"], cwd=copy, capture_output=True, text=True, env=env, timeout=300)
        o = p.stdout + p.stderr; (out / f"{n}.out").write_text(o); res[n] = ("FAILED" if p.returncode else "PASSED", o.strip().splitlines()[-1])
finally:
    sk.write_bytes(S0); ts.write_bytes(T0)
res["restored"] = sk.read_bytes() == S0 and ts.read_bytes() == T0
(out / "results.json").write_text(json.dumps(res, indent=1)); print(json.dumps(res))
