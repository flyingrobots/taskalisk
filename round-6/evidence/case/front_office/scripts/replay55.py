"""Round 5: replay round 4's 55 mutants against the actual head ac6adea.
Usage: python3 -I replay55.py COPY_DIR OUT_DIR CASE4_EVIDENCE_DIR
COPY_DIR is a git-archive extraction of the head with a scratch `git init` commit (the tests call git rev-parse HEAD).
Sources: the 33 clause-sweep mutants (front_office/scripts/clause_sweep.py list M), Moriarty's 16 patches
(moriarty/mutants/*.patch, git apply), the 5 recheck mutants and the 1 schedule mutant (old/new replacements).
Each mutant edits only skills/taskalisk-execute/SKILL.md; the test file is the head's. Files restored afterwards."""
import ast, json, os, pathlib, re, subprocess, sys
copy, out, ev = [pathlib.Path(a).resolve() for a in sys.argv[1:4]]
skill = copy / "skills/taskalisk-execute/SKILL.md"; S0 = skill.read_bytes(); s = S0.decode()
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
def run(tag, mods=("tests.test_taskalisk_execute_skill",)):
    p = subprocess.run([sys.executable, "-m", "unittest", *mods], cwd=copy, capture_output=True, text=True, env=env, timeout=300)
    (out / f"{tag}.out").write_text(p.stdout + p.stderr); return p.returncode, (p.stdout + p.stderr).strip().splitlines()[-1]
src = (ev / "front_office/scripts/clause_sweep.py").read_text()
M = ast.literal_eval(src[src.index("M = [") + 4: src.index("]\nenv =") + 1])
repl = [(n, o, nw) for _, n, o, nw in M]
rc = json.loads((ev / "front_office/final-validation-4/recheck-mutants/recheck-mutants.json").read_text())
repl += [(k, v["old"], v["new"]) for k, v in rc.items() if isinstance(v, dict)]
sm = json.loads((ev / "front_office/final-validation-4/schedule-mutant/recheck2-mutant.json").read_text())
repl.append(("recheck2-r4-requery-rate-limited", sm["old"], sm["new"]))
res = {"mutants": {}}
try:
    res["golden"] = run("golden", ("tests.test_taskalisk_execute_skill", "tests.test_build_skill_release"))
    for name, old, new in repl:
        rx = re.compile(r"\s+".join(map(re.escape, old.split())))
        if len(rx.findall(s)) != 1: res["mutants"][name] = ("NO_UNIQUE_MATCH", ""); continue
        skill.write_text(rx.sub(lambda m: new, s, count=1))
        code, last = run(name); res["mutants"][name] = ("KILLED" if code else "SURVIVED", last)
        skill.write_bytes(S0)
    for p in sorted((ev / "moriarty/mutants").glob("*.patch")):
        skill.write_bytes(S0)
        a = subprocess.run(["git", "apply", str(p)], cwd=copy, capture_output=True, text=True)
        if a.returncode: res["mutants"]["moriarty-" + p.stem] = ("APPLY_FAILED", a.stderr.strip()); continue
        code, last = run("moriarty-" + p.stem); res["mutants"]["moriarty-" + p.stem] = ("KILLED" if code else "SURVIVED", last)
finally:
    skill.write_bytes(S0); res["restored"] = skill.read_bytes() == S0
res["count"] = len(res["mutants"]); res["killed"] = sum(v[0] == "KILLED" for v in res["mutants"].values())
(out / "results.json").write_text(json.dumps(res, indent=1)); print(json.dumps({k: v for k, v in res.items() if k != "mutants"}))
for n, v in res["mutants"].items():
    if v[0] != "KILLED": print(n, v)
