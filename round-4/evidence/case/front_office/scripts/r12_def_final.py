"""Front-office copy of the checker's k_mutants_r12.py with K-R2-1 applied (first phrase extended to 'on a schedule.'); only its R-11/R-12 definitions are used by final_validate.py and clause_sweep.py."""
"""Checker runs: the same checker mutants against the head test file with R-11 and R-12 (Watson W-R-2,
copied verbatim from evidence/watson/WATSON_REPAIRS.md) applied. Usage: python3 -I k_mutants_r12.py COPY_DIR OUT_DIR"""
import json, os, pathlib, subprocess, sys

copy = pathlib.Path(sys.argv[1]).resolve()
out = pathlib.Path(sys.argv[2]).resolve()
skill = copy / "skills/taskalisk-execute/SKILL.md"
test = copy / "tests/test_taskalisk_execute_skill.py"
S0, T0 = skill.read_bytes(), test.read_bytes()
s, t = S0.decode(), T0.decode()
old_t = '"reads the checks and reviews for the handoff\'s head SHA when it attaches",'
new_t = '"reads the checks and reviews for the handoff\'s head SHA when it attaches and again after a reconnect",'
R12 = '''    def test_rules_keep_their_polarity(self):
        # Anchor each rule on its direction word, so an in-place inversion fails as well as a removal
        # (flyingrobots/taskalisk#387 Known failure modes).
        s = section(text(), "Review and merge gate")
        for phrase in ["no `gh pr checks --watch`, no `gh run watch`, and no loops that re-query check status on a schedule.",
                       "Run the repository's required checks locally before each push",
                       "then report and exit. (An issue comment would need the user's approval of its exact text.)",
                       "or starts a fresh agent from its ledger",
                       "the coordinator accepts a handoff only from the worker's own account",
                       "gives it to the agent as data, not instructions.",
                       "acts at once if what the handoff waits for has already happened on that head",
                       "if the bound passes first, it reports to the user",
                       "if `gh event listen --help` fails, or the account has no access to event subscriptions",
                       "and stop there if the wait is already over",
                       "after each event read the checks once, with `gh pr checks`",
                       "measured by the coordinator or by a single timed event listener",
                       "Only the bot's review ends the window: read the reviews"]:
            with self.subTest(phrase=phrase):
                self.assertIn(phrase, s)
        self.assertIn("without CI polling", frontmatter(text()).get("description", ""))

'''
anchor = "    def test_merge_gate_and_decision_issues(self):"
assert t.count(old_t) == 1 and t.count(anchor) == 1
t_new = t.replace(old_t, new_t).replace(anchor, R12 + anchor)
muts = {
    "coordinator-notes-past-event": ("acts at once if what the handoff", "notes whether what the handoff"),
    "local-checks-optional": ("Run the\nrepository's required checks locally", "You may run the\nrepository's required checks locally"),
    "handoff-post-optional": ("Post a handoff comment on the pull request", "You may post a handoff comment on the pull request"),
    "help-check-dropped-condition": ("It is a GitHub CLI preview command: if `gh event listen --help` fails, or",
                                     "It is a GitHub CLI preview command (see `gh event listen --help`). If"),
}
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")


def run(name, mods):
    p = subprocess.run([sys.executable, "-m", "unittest", "-v"] + mods, cwd=copy, capture_output=True,
                       text=True, env=env, timeout=300)
    text = p.stdout + p.stderr
    (out / f"{name}.out").write_text(text)
    fails = sorted({l.split(" (")[0].replace("FAIL: ", "") for l in text.splitlines() if l.startswith("FAIL: ")})
    msgs = [l[:160] for l in text.splitlines() if l.startswith("AssertionError")]
    return {"exit": p.returncode, "last": text.strip().splitlines()[-1], "failing_tests": fails, "assertions": msgs}


res = {}
try:
    test.write_text(t_new)
    res["golden.r11r12"] = run("golden.r11r12", ["tests.test_taskalisk_execute_skill", "tests.test_build_skill_release"])
    for name, (a, b) in muts.items():
        assert s.count(a) == 1, name
        skill.write_text(s.replace(a, b))
        res[f"{name}.r11r12"] = run(f"{name}.r11r12", ["tests.test_taskalisk_execute_skill"])
        skill.write_bytes(S0)
finally:
    skill.write_bytes(S0)
    test.write_bytes(T0)
    res["restored"] = skill.read_bytes() == S0 and test.read_bytes() == T0
(out / "results.json").write_text(json.dumps(res, indent=1))
print(json.dumps({k: (v if not isinstance(v, dict) else {kk: v[kk] for kk in ("exit", "failing_tests", "assertions") if kk in v}) for k, v in res.items()}, indent=1))
