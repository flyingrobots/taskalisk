"""Recheck part 2: R-8-adapted mutants. Usage: python3 -I recheck2.py CASE_DIR"""
import hashlib, importlib.util, json, pathlib, re, subprocess, sys
case = pathlib.Path(sys.argv[1]).resolve()
work = case / "evidence/checker/work/head"
out = case / "evidence/checker/runs-recheck"
skill = work / "skills/taskalisk-execute/SKILL.md"; test = work / "tests/test_taskalisk_execute_skill.py"
S0, T0 = skill.read_bytes(), test.read_bytes()
src = (case / "evidence/checker/scripts/recheck.py").read_text()
# reuse the edit functions and constants only (no run section)
ns = {"re": re, "subprocess": subprocess, "sys": sys, "work": work, "out": out}
exec(src[src.index("def section_text"):src.index("mutants = [")].replace('(runs / f"{name}.out")', '(out / f"{name}.out")'), ns)
s8 = ns["apply_r8_skill"](S0.decode()); t8 = ns["apply_r8_test"](ns["apply_r10"](T0.decode()))
muts = {
 "r8-any-review-ends-window": ("Only the bot's\nreview ends the window: read", "Any review ends the window, although read"),
 "r8-bot-review-not-bound-to-head": ("if the bot has already reviewed the\ncurrent head, the window", "if the bot has already reviewed, the window"),
 "r8-coord-not-bound-to-head": ("has already happened on that head,", "has already happened,"),
 "r8-coord-unbounded": (", and bounds its wait:\nif the bound passes first, it reports to the user.", "."),
}
res = {}
try:
    test.write_text(t8)
    for name, (old, new) in muts.items():
        assert s8.count(old) == 1, name
        skill.write_text(s8.replace(old, new))
        res[name] = ns["run"](name)
finally:
    skill.write_bytes(S0); test.write_bytes(T0)
    res["restored"] = skill.read_bytes() == S0 and test.read_bytes() == T0
    (out / "results2.json").write_text(json.dumps(res, indent=1))
    print(json.dumps(res, indent=1))
