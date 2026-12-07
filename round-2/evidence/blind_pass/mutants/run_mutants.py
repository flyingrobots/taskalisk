"""Apply one text mutant at a time to a fair copy's skill, run the skill test, restore. Usage: run_mutants.py FAIR_COPY OUTDIR"""
import pathlib, subprocess, sys, json, hashlib
copy, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
skill = copy / "skills/taskalisk-execute/SKILL.md"
orig = skill.read_bytes()
MUTANTS = [
 ("contradicting-watch-instruction-survives", "to pass the first time.\n",
  "to pass the first time. While you wait, run `gh pr checks --watch` until it exits.\n", "SURVIVE expected: phrase checks cannot see an added contradiction"),
 ("per-listener-timeout-restart-survives", "coordinated agent would.\n\nAfter undrafting",
  "coordinated agent would. If a listener times out, start a new one with a fresh timeout.\n\nAfter undrafting", "SURVIVE expected: contradicts whole-wait bound"),
 ("drop-whole-wait-bound", "head has completed. Bound the whole wait, not each listener: if the timeout\npasses before every check suite has completed, stop waiting and hand off as a\ncoordinated agent would.",
  "head has completed.", "RED expected: whole-wait bound missing"),
 ("handoff-on-issue", "Post a handoff comment on the pull request", "Post a handoff comment on the issue", "RED expected: handoff on issue"),
 ("read-state-first-attach-only", "the current state each time the listener attaches, including after a reconnect",
  "the current state once, when the listener first attaches", "RED expected: reconnect read missing"),
 ("bot-window-unbounded", "a bounded window, 10 minutes by default,", "a window until it arrives,", "RED expected: 10 minutes missing"),
]
results = []
for name, old, new, expect in MUTANTS:
    t = orig.decode()
    assert t.count(old) == 1, (name, t.count(old))
    patched = t.replace(old, new).encode()
    skill.write_bytes(patched)
    try:
        p = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill"], cwd=copy, capture_output=True, text=True, timeout=120)
    finally:
        skill.write_bytes(orig)
    (out / f"{name}.out").write_text(p.stdout + p.stderr)
    fails = [l for l in (p.stdout + p.stderr).splitlines() if l.startswith(("FAIL:", "ERROR:"))]
    results.append({"name": name, "patched_skill_sha256": hashlib.sha256(patched).hexdigest(), "expect": expect, "exit": p.returncode, "failing_tests": fails})
assert skill.read_bytes() == orig
(out / "results.json").write_text(json.dumps(results, indent=1))
print(json.dumps(results, indent=1))
