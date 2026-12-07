"""Checker mutation runs at head 2730687. Usage: python3 -I k_mutants.py COPY_DIR OUT_DIR
COPY_DIR is a git archive of the head (with a scratch git commit). Each mutant is an exact
single-occurrence replacement in skills/taskalisk-execute/SKILL.md. Each runs against the head test
file ("head") and against the test file with R-11's phrase ("r11"). Files are restored afterwards.
Also runs the golden plan with R-11 applied on the unmutated skill."""
import json, os, pathlib, subprocess, sys

copy = pathlib.Path(sys.argv[1]).resolve()
out = pathlib.Path(sys.argv[2]).resolve()
skill = copy / "skills/taskalisk-execute/SKILL.md"
test = copy / "tests/test_taskalisk_execute_skill.py"
S0, T0 = skill.read_bytes(), test.read_bytes()
s, t = S0.decode(), T0.decode()
old_t = '"reads the checks and reviews for the handoff\'s head SHA when it attaches",'
new_t = '"reads the checks and reviews for the handoff\'s head SHA when it attaches and again after a reconnect",'
assert t.count(old_t) == 1
t_r11 = t.replace(old_t, new_t)

# name: (old, new, class, criterion)
muts = {
    "baseline": None,
    # Reproductions of draft-case mutants
    "coordinator-skips-reconnect-read": ("when it attaches and again after a reconnect, acts at once",
                                         "when it attaches, acts at once", "removal", "AC8 reconnect read (F-25)"),
    "coordinator-ignores-past-event": ("acts at once if", "keeps waiting for a new event even if",
                                       "substituted contradiction", "AC8 act at once (F-26)"),
    # New: rule words replaced by no instruction (RU-4's own 'removal' class, like attach-ignores-state)
    "coordinator-notes-past-event": ("acts at once if what the handoff", "notes whether what the handoff",
                                     "removal (no-instruction replacement)", "AC8 act at once on what already happened"),
    "local-checks-optional": ("Run the\nrepository's required checks locally", "You may run the\nrepository's required checks locally",
                              "removal (instruction weakened to permission)", "AC2 tells agents to run checks locally"),
    "handoff-post-optional": ("Post a handoff comment on the pull request", "You may post a handoff comment on the pull request",
                              "removal (instruction weakened to permission)", "AC3 posts a handoff comment"),
    "help-check-dropped-condition": ("It is a GitHub CLI preview command: if `gh event listen --help` fails, or",
                                     "It is a GitHub CLI preview command (see `gh event listen --help`). If",
                                     "removal (help-failure condition dropped)", "AC5 checks --help works, hands off when not"),
}
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")


def run(name, mods):
    p = subprocess.run([sys.executable, "-m", "unittest", "-v"] + mods, cwd=copy, capture_output=True,
                       text=True, env=env, timeout=300)
    text = p.stdout + p.stderr
    (out / f"{name}.out").write_text(text)
    fails = sorted({l.split(" (")[0].replace("FAIL: ", "") for l in text.splitlines() if l.startswith("FAIL: ")})
    msgs = [l[:200] for l in text.splitlines() if l.startswith("AssertionError")]
    return {"exit": p.returncode, "last": text.strip().splitlines()[-1], "failing_tests": fails, "assertions": msgs}


res = {"python": sys.version.split()[0]}
try:
    for name, edit in muts.items():
        mutated = s
        if edit:
            assert s.count(edit[0]) == 1, name
            mutated = s.replace(edit[0], edit[1])
        skill.write_text(mutated)
        for label, tt in (("head", t), ("r11", t_r11)):
            test.write_text(tt)
            r = run(f"{name}.{label}", ["tests.test_taskalisk_execute_skill"])
            if edit:
                r.update({"class": edit[2], "criterion": edit[3], "edit": [edit[0], edit[1]]})
            res[f"{name}.{label}"] = r
    skill.write_bytes(S0)
    test.write_text(t_r11)
    res["golden.r11"] = run("golden.r11", ["tests.test_taskalisk_execute_skill", "tests.test_build_skill_release"])
finally:
    skill.write_bytes(S0)
    test.write_bytes(T0)
    res["restored"] = skill.read_bytes() == S0 and test.read_bytes() == T0
(out / "results.json").write_text(json.dumps(res, indent=1))
print(json.dumps({k: (v if not isinstance(v, dict) else {kk: v[kk] for kk in ("exit", "failing_tests") if kk in v}) for k, v in res.items()}, indent=1))
