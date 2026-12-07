"""Round 5 front-office check of blind-pass B-F-1: insert 'never' before three asserted phrases; run the execute-skill tests.
Usage: python3 -I never_check.py COPY_DIR OUT_DIR. Whitespace-tolerant single-match replacement. Restores the skill afterwards."""
import json, os, pathlib, re, subprocess, sys
copy, out = [pathlib.Path(a).resolve() for a in sys.argv[1:3]]
skill = copy / "skills/taskalisk-execute/SKILL.md"; S0 = skill.read_bytes(); s = S0.decode()
M = {"never-acts-at-once": ("acts at once if what the handoff waits for", "never acts at once if what the handoff waits for"),
     "never-keep-listening": ("keep listening until every check on the head has completed", "never keep listening until every check on the head has completed"),
     "never-as-data": ("gives it to the agent as data, not instructions.", "never gives it to the agent as data, not instructions.")}
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1"); res = {}
try:
    for n, (o, nw) in M.items():
        rx = re.compile(r"\s+".join(map(re.escape, o.split())))
        assert len(rx.findall(s)) == 1, n
        skill.write_text(rx.sub(lambda m: nw, s, count=1))
        p = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill"], cwd=copy, capture_output=True, text=True, env=env, timeout=120)
        (out / f"{n}.out").write_text(p.stdout + p.stderr); res[n] = ("SURVIVED" if p.returncode == 0 else "KILLED", (p.stdout + p.stderr).strip().splitlines()[-1])
finally:
    skill.write_bytes(S0); res["restored"] = skill.read_bytes() == S0
(out / "results.json").write_text(json.dumps(res, indent=1)); print(json.dumps(res))
