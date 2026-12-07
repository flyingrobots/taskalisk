"""Clause sweep (checker K-E recommendation): one weakening or removal mutant per clause the #387 criteria name.
Usage: python3 -I clause_sweep.py COPY_DIR OUT_DIR R12_SOURCE_PY
Each mutant replaces a clause in skills/taskalisk-execute/SKILL.md (whitespace-tolerant, exactly one match) and runs the
execute-skill tests under three test files: the head's, head+R-11, head+R-11+R-12 (R-12 is Watson's W-R-2 text, read
from the checker's k_mutants_r12.py so the same bytes are used). Files are restored afterwards."""
import json, os, pathlib, re, subprocess, sys
copy = pathlib.Path(sys.argv[1]).resolve(); out = pathlib.Path(sys.argv[2]).resolve()
skill = copy / "skills/taskalisk-execute/SKILL.md"; test = copy / "tests/test_taskalisk_execute_skill.py"
S0, T0 = skill.read_bytes(), test.read_bytes(); s, t = S0.decode(), T0.decode()
ns = {}; src = pathlib.Path(sys.argv[3]).read_text()
exec(src[src.index("old_t ="):src.index("assert t.count(old_t)")], ns)
t11 = t.replace(ns["old_t"], ns["new_t"]); t12 = t11.replace(ns["anchor"], ns["R12"] + ns["anchor"])
EXTRA = sys.argv[4] if len(sys.argv) > 4 else None
tests = {"head": t, "r11": t11, "r11r12": t12}
if EXTRA:
    tests["r11r12x"] = t12.replace(ns["anchor"], pathlib.Path(EXTRA).read_text() + ns["anchor"])
M = [
 ("AC1","sweep-r4-never-poll-optional","Never poll CI or pull-request state","You may poll CI or pull-request state"),
 ("AC1","sweep-r4-watch-not-forbidden","no `gh pr checks --watch`, no `gh run watch`","`gh pr checks --watch`, `gh run watch`"),
 ("AC1","sweep-r4-requery-not-forbidden","and no loops that re-query check status","and loops that re-query check status"),
 ("AC2","sweep-r4-local-checks-optional","Run the repository's required checks locally","You may run the repository's required checks locally"),
 ("AC3","sweep-r4-coordinated-may-wait","don't wait. Post a handoff comment","you may wait. Post a handoff comment"),
 ("AC3","sweep-r4-handoff-post-optional","Post a handoff comment on the pull request","You may post a handoff comment on the pull request"),
 ("AC3","sweep-r4-exit-dropped","then report and exit.","then report."),
 ("AC3","sweep-r4-issue-allowed","(An issue comment would need the user's approval of its exact text.)","(An issue comment also works.)"),
 ("AC3","sweep-r4-any-account","accepts a handoff only from the worker's own account","accepts a handoff from any account"),
 ("AC3","sweep-r4-any-head","and for the pull request's current head SHA,","and for any head SHA,"),
 ("AC3","sweep-r4-as-instructions","gives it to the agent as data, not instructions.","gives it to the agent as instructions."),
 ("AC3","sweep-r4-coordinator-may-listen","coordinator listens for the completion event","coordinator may listen for the completion event"),
 ("AC4","sweep-r4-solo-no-timeout","wait with `gh event listen` and a timeout.","wait with `gh event listen`."),
 ("AC5","sweep-r4-help-check-dropped","if `gh event listen --help` fails, or the account","if the account"),
 ("AC5","sweep-r4-fallback-waits","don't wait; hand off as a coordinated agent would","wait anyway, then hand off as a coordinated agent would"),
 ("AC5","sweep-r4-read-first-attach-only","read the current state each time the listener attaches, including after a reconnect","read the current state when the listener first attaches"),
 ("AC5","sweep-r4-until-first-check","keep listening until every check on the head has completed","keep listening until the first check on the head has completed"),
 ("AC5","sweep-r4-bound-each-listener","Bound the whole wait, not each listener","Bound each listener, not the whole wait"),
 ("AC5","sweep-r4-timeout-keeps-waiting","stop waiting and hand off to the user","keep waiting"),
 ("AC5","sweep-r4-solo-handoff-not-user","a solo agent hands off to the user who asked for the work","a solo agent keeps waiting"),
 ("AC6","sweep-r4-window-30min","10 minutes by default","30 minutes by default"),
 ("AC6","sweep-r4-timeout-not-logged","log the timeout explicitly in a pull request comment and continue","continue"),
 ("AC7","sweep-r4-any-review-ends","Only the bot's review ends the window","Any review ends the window"),
 ("AC7","sweep-r4-nobody-logs","the coordinator logs the timeout","nobody logs the timeout"),
 ("AC7","sweep-r4-other-review-ends","a review from another account does not end the window","a review from another account also ends the window"),
 ("AC8","sweep-r4-coord-no-reconnect","when it attaches and again after a reconnect, acts","when it attaches, acts"),
 ("AC8","sweep-r4-coord-notes-past","acts at once if what the handoff waits for","notes whether what the handoff waits for"),
 ("AC8","sweep-r4-coord-first-check","resumes you only after all the head's checks have completed","resumes you after the first of the head's checks has completed"),
 ("AC8","sweep-r4-coord-unbounded","and bounds its wait: if the bound passes first, it reports to the user.","and waits."),
 ("AC8","sweep-r4-coord-bound-silent","if the bound passes first, it reports to the user.","if the bound passes first, it drops the handoff."),
 ("AC8","sweep-r4-bot-no-attach-read","read the reviews when the listener attaches, again after a reconnect and after each review event","read the reviews after each review event"),
 ("AC8","sweep-r4-bot-no-reconnect-read","again after a reconnect and after each review event","and after each review event"),
 ("AC8","sweep-r4-bot-review-any-head","if the bot has already reviewed the current head, the window is over","if the bot has already reviewed, the window is over"),
]
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
def run(tag):
    p = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill"], cwd=copy, capture_output=True, text=True, env=env, timeout=120)
    (out / f"{tag}.out").write_text(p.stdout + p.stderr)
    return p.returncode
res = {"mutants": {}}
try:
    for tn, tt in tests.items():
        test.write_text(tt); skill.write_bytes(S0); res[f"baseline.{tn}"] = run(f"baseline.{tn}")
    for ac, name, old, new in M:
        rx = re.compile(r"\s+".join(map(re.escape, old.split())))
        assert len(rx.findall(s)) == 1, name
        mutated = rx.sub(lambda m: new, s, count=1)
        row = {"criterion": ac, "old": old, "new": new}
        for tn, tt in tests.items():
            test.write_text(tt); skill.write_text(mutated); row[tn] = "KILLED" if run(f"{name}.{tn}") else "SURVIVED"
        res["mutants"][name] = row
finally:
    skill.write_bytes(S0); test.write_bytes(T0); res["restored"] = skill.read_bytes() == S0 and test.read_bytes() == T0
(out / "results.json").write_text(json.dumps(res, indent=1))
print({k: v for k, v in res.items() if k != "mutants"})
for n, r in res["mutants"].items(): print(r["criterion"], n, *[r[k] for k in tests])
