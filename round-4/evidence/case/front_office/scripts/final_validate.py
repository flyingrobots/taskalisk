"""Validate the combined required repair (R-11 + revised R-12) at the round-4 head.
Usage: python3 -I final_validate.py COPY_DIR OUT_DIR K_MUTANTS_R12_PY EXTRA_METHOD_TXT MORIARTY_PATCH_DIR
Writes the proposed test file and its diff, runs the golden plan, then applies each of Moriarty's patches to the skill
(git apply in the scratch copy) and requires a failure. Restores all files."""
import json, os, pathlib, subprocess, sys
copy, out, kpy, extra, pdir = [pathlib.Path(a).resolve() for a in sys.argv[1:6]]
skill = copy / "skills/taskalisk-execute/SKILL.md"; test = copy / "tests/test_taskalisk_execute_skill.py"
S0, T0 = skill.read_bytes(), test.read_bytes(); t = T0.decode()
ns = {}; src = kpy.read_text(); exec(src[src.index("old_t ="):src.index("assert t.count(old_t)")], ns)
final = t.replace(ns["old_t"], ns["new_t"]).replace(ns["anchor"], ns["R12"] + extra.read_text() + ns["anchor"])
(out / "test_taskalisk_execute_skill.proposed.py").write_text(final)
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
def run(tag, mods):
    p = subprocess.run([sys.executable, "-m", "unittest"] + mods, cwd=copy, capture_output=True, text=True, env=env, timeout=300)
    (out / f"{tag}.out").write_text(p.stdout + p.stderr); return p.returncode, (p.stdout + p.stderr).strip().splitlines()[-1]
res = {}
try:
    test.write_text(final)
    d = subprocess.run(["git", "diff", "--", "tests/test_taskalisk_execute_skill.py"], cwd=copy, capture_output=True, text=True)
    (out / "proposed-test.diff").write_text(d.stdout)
    res["golden"] = run("golden", ["tests.test_taskalisk_execute_skill", "tests.test_build_skill_release"])
    for p in sorted(pdir.glob("*.patch")):
        skill.write_bytes(S0)
        a = subprocess.run(["git", "apply", str(p)], cwd=copy, capture_output=True, text=True)
        if a.returncode: res[p.stem] = ("APPLY_FAILED", a.stderr.strip()); continue
        code, last = run(f"moriarty-{p.stem}", ["tests.test_taskalisk_execute_skill"])
        res[p.stem] = ("KILLED" if code else "SURVIVED", last)
finally:
    skill.write_bytes(S0); test.write_bytes(T0); res["restored"] = skill.read_bytes() == S0 and test.read_bytes() == T0
(out / "results.json").write_text(json.dumps(res, indent=1)); print(json.dumps(res, indent=1))
