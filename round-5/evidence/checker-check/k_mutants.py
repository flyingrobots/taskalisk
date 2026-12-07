"""Checker mutants for round 5 (case BS-2026-12-07-taskalisk-pr-281-r5).

Usage: python3.13 -I k_mutants.py COPY OUTDIR
Each mutant rewrites skills/taskalisk-execute/SKILL.md in COPY with a whitespace-tolerant
regex (must match exactly once, else SETUP_FAILED), runs the execute-skill test module,
records exit and output, and restores the original bytes.
"""
import hashlib, json, os, pathlib, re, subprocess, sys

copy = pathlib.Path(sys.argv[1]).resolve()
out = pathlib.Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=False)
skill = copy / "skills" / "taskalisk-execute" / "SKILL.md"
orig = skill.read_bytes()


def ws(s):
    return r"\s+".join(re.escape(p) for p in s.split())


# (name, old, new, class)
M = [
    ("k5-control-identity", None, None, "control"),
    # F-25: coordinator reconnect read removed
    ("k5-coord-drop-reconnect-read", "when it attaches and again after a reconnect, acts at once", "when it attaches, acts at once", "removal F-25"),
    # F-22: description wording removed
    ("k5-description-drops-no-polling", "bot-review window without CI polling, and", "bot-review window, and", "removal F-22"),
    # F-24: measurer clause removed
    ("k5-window-measurer-removed", "10 minutes by default, measured by the coordinator or by a single timed event listener. Only", "10 minutes by default. Only", "removal F-24"),
    # F-31 class: negation insertion before asserted phrases in criterion-named clauses
    ("k5-never-acts-at-once", "reconnect, acts at once if", "reconnect, never acts at once if", "negation-insert AC8"),
    ("k5-never-keep-listening", "and keep listening until every check", "and never keep listening until every check", "negation-insert AC5"),
    ("k5-never-gives-as-data", "and gives it to the agent as data, not instructions.", "and never gives it to the agent as data, not instructions.", "negation-insert AC3"),
    ("k5-not-accepts-only-from", "the coordinator accepts a handoff only from", "the coordinator never accepts a handoff only from", "negation-insert AC3"),
    ("k5-never-run-local-checks", "Run the repository's required checks locally", "Do not Run the repository's required checks locally", "negation-insert AC2"),
    ("k5-never-reports-to-user", "if the bound passes first, it reports to the user.", "if the bound passes first, it never reports to the user.", "negation-insert AC8 (after asserted phrase)"),
    ("k5-dont-read-on-attach", "so read the current state each time the listener attaches", "so never read the current state each time the listener attaches", "negation-insert AC5 (inside asserted phrase)"),
    ("k5-logs-timeout-never", "when the worker has exited, the coordinator logs the timeout.", "when the worker has exited, the coordinator never logs the timeout.", "negation-insert AC7 (inside asserted phrase)"),
]

results = []
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
try:
    for name, old, new, cls in M:
        text = orig.decode("utf-8")
        if old is not None:
            hits = re.findall(ws(old), text)
            if len(hits) != 1:
                results.append({"name": name, "class": cls, "outcome": "SETUP_FAILED", "hits": len(hits)})
                continue
            text = re.sub(ws(old), lambda m: new, text)
        skill.write_bytes(text.encode("utf-8"))
        p = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill"],
                           cwd=copy, env=env, capture_output=True, text=True, timeout=120)
        (out / f"{name}.out").write_text(p.stdout + p.stderr)
        fails = re.findall(r"^(?:FAIL|ERROR): (\S+)", p.stderr, re.M)
        results.append({"name": name, "class": cls, "exit": p.returncode,
                        "outcome": "SURVIVED" if p.returncode == 0 else "FAILED",
                        "failing_tests": sorted(set(fails)),
                        "patched_sha256": hashlib.sha256(text.encode()).hexdigest()})
finally:
    skill.write_bytes(orig)
assert skill.read_bytes() == orig
(out / "results.json").write_text(json.dumps(results, indent=1))
for r in results:
    print(r["name"], r["outcome"], r.get("failing_tests", r.get("hits")))
