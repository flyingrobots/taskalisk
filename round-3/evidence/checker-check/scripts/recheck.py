"""Checker validation of proposed R-8 and R-10 (case BS-2026-12-07-taskalisk-pr-281-r3).

Usage: python3 -I validate.py CASE_DIR
Works only on CASE_DIR/evidence/checker/work/head (a git archive of c946358).
Writes results to CASE_DIR/evidence/checker/runs/.
"""
import hashlib, json, pathlib, re, shutil, subprocess, sys

case = pathlib.Path(sys.argv[1]).resolve()
work = case / "evidence/checker/work/head"
runs = case / "evidence/checker/runs-recheck"
runs.mkdir(parents=True, exist_ok=True)
skill = work / "skills/taskalisk-execute/SKILL.md"
test = work / "tests/test_taskalisk_execute_skill.py"
SKILL0 = skill.read_bytes()
TEST0 = test.read_bytes()
results = {"skill_sha256_head": hashlib.sha256(SKILL0).hexdigest(),
           "test_sha256_head": hashlib.sha256(TEST0).hexdigest()}


def section_text(md):
    m = re.search(r"^## Review and merge gate\n(.*?)(?=^## )", md, re.S | re.M)
    return " ".join(m.group(1).split())


def run(name):
    p = subprocess.run([sys.executable, "-m", "unittest", "-v", "tests.test_taskalisk_execute_skill"],
                       cwd=work, capture_output=True, text=True, timeout=120)
    (runs / f"{name}.out").write_text(p.stdout + p.stderr + f"\n--- exit {p.returncode} ---\n")
    fails = re.findall(r"^(?:FAIL|ERROR): (\S+)", p.stderr, re.M)
    msgs = re.findall(r"^AssertionError: (.{0,120})", p.stderr, re.M)
    return {"exit": p.returncode, "failed_tests": fails, "assertion_heads": msgs}


def replace_once(data, old, new):
    assert data.count(old) == 1, (old, data.count(old))
    return data.replace(old, new)


# R-10 test edits (case.json notes.repairs R-10)
def apply_r10(t):
    t = replace_once(t, '"head SHA", "then report and exit"',
                     '"with its head SHA, what you are waiting for and the next step", "then report and exit"')
    t = replace_once(t, '"com.github.pull_request.check_suite.status.changed.v1"]:',
                     '"com.github.pull_request.check_suite.status.changed.v1",\n'
                     '                       "so read the current state each time the listener attaches",\n'
                     '                       "keep listening until every check on the head has completed"]:')
    t = replace_once(t, '        self.assertIn("a review from another account does not end the window", s)\n',
                     '        self.assertIn("a review from another account does not end the window", s)\n'
                     '        self.assertIn("Only the bot\'s review ends the window", s)\n')
    return t


# R-8 prose edits (case.json notes.repairs R-8, Watson recall text)
R8_COORD_OLD = ("current head SHA, and gives it to the agent as data, not instructions.\n")
R8_COORD_NEW = ("current head SHA, and gives it to the agent as data, not instructions. The\n"
                "coordinator's listener reads the checks and reviews for the handoff's head SHA\n"
                "when it attaches and again after a reconnect, acts at once if what the handoff\n"
                "waits for has already happened on that head, resumes you only after all the\n"
                "head's checks have completed or the bot window has ended, and bounds its wait:\n"
                "if the bound passes first, it reports to the user.\n")
R8_BOT_OLD = ("Only the bot's\nreview ends the window: after each review event, read the reviews, and a review\n"
              "from another account does not end the window.")
R8_BOT_NEW = ("Only the bot's\nreview ends the window: read the reviews when the listener attaches, again after\n"
              "a reconnect and after each review event; if the bot has already reviewed the\n"
              "current head, the window is over, and a review from another account does not end the window.")
R8_TEST = '''
    def test_every_listener_misses_nothing(self):
        s = section(text(), "Review and merge gate")
        for phrase in [
            "reads the checks and reviews for the handoff's head SHA when it attaches",
            "has already happened on that head",
            "resumes you only after all the head's checks have completed",
            "bounds its wait",
            "read the reviews when the listener attaches, again after a reconnect",
            "if the bot has already reviewed the current head, the window is over",
        ]:
            with self.subTest(phrase=phrase):
                self.assertIn(phrase, s)

    def test_merge_gate_and_decision_issues(self):'''


def apply_r8_skill(s):
    s = replace_once(s, R8_COORD_OLD, R8_COORD_NEW)
    return replace_once(s, R8_BOT_OLD, R8_BOT_NEW)


def apply_r8_test(t):
    return replace_once(t, "\n    def test_merge_gate_and_decision_issues(self):", R8_TEST)


def asserted_phrases(t):
    return sorted(set(re.findall(r'"([^"]{6,})"', t)) | set(re.findall(r"'([^']{6,})'", t)))


def counts(sec, phrases):
    return {p: sec.count(p) for p in phrases}


mutants = ["handoff-drops-head-sha", "handoff-drops-wait-and-next-step", "attach-ignores-state",
           "stop-after-first-event", "any-review-ends-window"]
mdir = case / "evidence/moriarty/mutants"


def apply_patch(name):
    p = subprocess.run(["patch", "-s", "-p1", "--no-backup-if-mismatch", "-i", str(mdir / f"{name}.patch")],
                       cwd=work, capture_output=True, text=True)
    return p.returncode, p.stdout + p.stderr


try:
    # 1. baseline at head
    results["baseline_head"] = run("baseline-head")

    # 2. R-10 only: GREEN at head, then each mutant
    test.write_text(apply_r10(TEST0.decode()))
    results["r10_green_head"] = run("r10-green-head")
    for m in mutants:
        rc, out = apply_patch(m)
        results[f"r10_mutant_{m}"] = {"patch_rc": rc, "patch_out": out, **run(f"r10-{m}")}
        skill.write_bytes(SKILL0)

    # 3. R-8 test (+R-10) on head skill: RED expected
    t_r8 = apply_r8_test(apply_r10(TEST0.decode()))
    test.write_text(t_r8)
    results["r8r10_red_head"] = run("r8r10-red-head")

    # 4. R-8 prose: GREEN expected; phrase counts before/after
    s_r8 = apply_r8_skill(SKILL0.decode())
    skill.write_text(s_r8)
    results["r8r10_green"] = run("r8r10-green")
    phrases = asserted_phrases(t_r8)
    before, after = counts(section_text(SKILL0.decode()), phrases), counts(section_text(s_r8), phrases)
    results["phrase_counts_changed"] = {p: [before[p], after[p]] for p in phrases if before[p] != after[p]}
    results["phrase_counts_zero_after"] = [p for p in phrases if after[p] == 0]
    # stale-review hazard probe (source text only): does the R-8 sentence bind the bot review to the head?
    for m in mutants:
        skill.write_text(s_r8)
        rc, out = apply_patch(m)
        results[f"r8r10_mutant_{m}"] = {"patch_rc": rc, "patch_out": out, **run(f"r8r10-{m}")}
    skill.write_text(s_r8)
    for p in ["head SHA", "current head SHA", "current head", "bounds its wait", "after a reconnect", "Bound the whole wait"]:
        results.setdefault("selected_counts", {})[p] = [section_text(SKILL0.decode()).count(p), section_text(s_r8).count(p)]
    results["r8_bot_sentence_mentions_head"] = bool(re.search(r"already reviewed[^.;]*head", section_text(s_r8)))
    skill.write_bytes(SKILL0)
finally:
    skill.write_bytes(SKILL0)
    test.write_bytes(TEST0)
    results["restored"] = (hashlib.sha256(skill.read_bytes()).hexdigest() == results["skill_sha256_head"]
                           and hashlib.sha256(test.read_bytes()).hexdigest() == results["test_sha256_head"])
    (runs / "results.json").write_text(json.dumps(results, indent=1, sort_keys=True))
    print(json.dumps(results, indent=1, sort_keys=True))
