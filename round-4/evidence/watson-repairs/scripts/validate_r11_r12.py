"""Watson recall: validate R-11 plus proposed R-12 test wording against Moriarty's mutants.
Usage: python3 -I validate_r11_r12.py SUBJECT_REPO MUTANT_DIR OUT_DIR
Exports the head with git archive into OUT_DIR/copy, edits only the test file there, then for each
mutant patch (sha256 checked against its JSON record) applies it to a fresh export and runs the test module."""
import hashlib, json, pathlib, shutil, subprocess, sys
repo, mdir, out = (pathlib.Path(a).resolve() for a in sys.argv[1:4])
HEAD = "27306877592020ebdc86192bd63ab1ec4390c414"
R11_OLD = '"reads the checks and reviews for the handoff\'s head SHA when it attaches",'
R11_NEW = '"reads the checks and reviews for the handoff\'s head SHA when it attaches and again after a reconnect",'
R12 = '''
    def test_rules_keep_their_polarity(self):
        # Anchor each rule on the word that gives it its direction, so an in-place inversion fails
        # (Baker Street F-26/F-27 on flyingrobots/taskalisk#281).
        s = section(text(), "Review and merge gate")
        for phrase in ["no `gh pr checks --watch`, no `gh run watch`, and no loops that re-query check status",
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
ANCHOR = "\n    def test_merge_gate_and_decision_issues(self):"
def export(dst):
    if dst.exists(): raise SystemExit(f"refusing existing {dst}")
    dst.mkdir(parents=True)
    a = subprocess.run(["git", "-C", str(repo), "archive", HEAD], capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", str(dst)], input=a, check=True)
    t = dst / "tests/test_taskalisk_execute_skill.py"; s = t.read_text()
    assert s.count(R11_OLD) == 1 and s.count(ANCHOR) == 1
    t.write_text(s.replace(R11_OLD, R11_NEW).replace(ANCHOR, R12 + ANCHOR))
def run(d, mods, name):
    p = subprocess.run([sys.executable, "-m", "unittest", "-v"] + mods, cwd=d, capture_output=True, text=True, timeout=300,
                       env={"PATH": "/usr/bin:/bin", "PYTHONDONTWRITEBYTECODE": "1"})
    (out / f"{name}.out").write_text(p.stdout + p.stderr)
    lines = (p.stdout + p.stderr).splitlines()
    return {"exit": p.returncode, "last": lines[-1] if lines else "", "fails": [l[:200] for l in lines if l.startswith("FAIL:") or l.startswith("AssertionError")]}
res = {}
g = out / "golden"; export(g)
res["golden"] = run(g, ["tests.test_taskalisk_execute_skill", "tests.test_build_skill_release"], "golden")
for rec in sorted(mdir.glob("*.json")):
    m = json.loads(rec.read_text()); patch = mdir / pathlib.Path(m["patch"]["path"]).name
    assert hashlib.sha256(patch.read_bytes()).hexdigest() == m["patch"]["sha256"], m["name"]
    d = out / ("m-" + m["name"]); export(d)
    ap = subprocess.run(["git", "apply", "--unsafe-paths", "--directory=", str(patch)], cwd=d, capture_output=True, text=True)
    if ap.returncode:
        ap = subprocess.run(["patch", "-p1", "-i", str(patch)], cwd=d, capture_output=True, text=True)
    if ap.returncode: res[m["name"]] = {"outcome": "BLOCKED", "reason": ap.stderr[:300]}; continue
    r = run(d, ["tests.test_taskalisk_execute_skill"], "m-" + m["name"])
    r["outcome"] = "FAILED" if r["exit"] else "PASSED"; r["expected_red"] = m["expected_red"]; res[m["name"]] = r
(out / "results.json").write_text(json.dumps(res, indent=1)); print(json.dumps({k: (v.get("outcome") or v["last"], v.get("fails", [])[:2]) for k, v in res.items()}, indent=1))
