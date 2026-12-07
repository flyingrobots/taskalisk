"""Checker mutants, round 6. Usage: python3.13 -I kmutants.py COPY OUTDIR

Each mutant is one exact text replacement in COPY/skills/taskalisk-execute/SKILL.md
(spaces in `old` match any whitespace run, because the skill wraps lines). The golden
plan runs in COPY; the original bytes are restored after every mutant and checked.
expected: KILL (suite must fail) or SURVIVE (suite expected to pass; disclosed or recorded class).
"""
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys

MUTANTS = [
    # criterion 9 / F-30 / F-32
    ("k6-drop-repost-sentence", "If you are resumed while your wait is still open, repost the handoff and exit without waiting.", "", "KILL"),
    ("k6-repost-replaced-by-wait", "repost the handoff and exit without waiting.", "keep waiting until it closes.", "KILL"),
    ("k6-exit-replaced-by-wait", "repost the handoff and exit without waiting.", "repost the handoff and wait for it to close.", "KILL"),
    ("k6-without-to-after-waiting", "exit without waiting.", "exit after waiting for it to close.", "SURVIVE"),
    ("k6-drop-without-waiting", "exit without waiting.", "exit.", "SURVIVE"),
    ("k6-drop-only", "resumes you only after all", "resumes you after all", "KILL"),
    ("k6-ci-branch-any-check", "all the head's checks have completed, for a wait on CI", "any of the head's checks has completed, for a wait on CI", "KILL"),
    ("k6-bot-branch-drop-window", "or the bot window has ended, for a wait on the review bot", ", for a wait on the review bot", "KILL"),
    ("k6-still-open-to-closed", "while your wait is still open", "after your wait has closed", "KILL"),
    # F-25
    ("k6-coord-drop-reconnect", "when it attaches and again after a reconnect, acts at once", "when it attaches, acts at once", "KILL"),
    # F-26 (in-place substitutions named in its mechanism)
    ("k6-trust-and-to-or", "own account and for the pull request's current head SHA", "own account or for the pull request's current head SHA", "KILL"),
    ("k6-worker-listens", "The coordinator listens for the completion event", "The worker listens for the completion event", "KILL"),
    ("k6-solo-timeout-to-coordinator", "stop waiting and hand off to the user.", "stop waiting and hand off to the coordinator.", "KILL"),
    ("k6-window-at-least", "10 minutes by default", "at least 10 minutes", "KILL"),
    ("k6-handoff-optional", "Post a handoff comment on the pull request", "You may post a handoff comment on the pull request", "KILL"),
    # F-31 (comment accuracy): an edit to the anchored words fails; a prefixed negation passes
    ("k6-acts-later", "acts at once if what the handoff", "acts later if what the handoff", "KILL"),
    ("k6-negated-acts-at-once", "acts at once if what the handoff", "never acts at once if what the handoff", "SURVIVE"),
]

CMD = [sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill", "tests.test_build_skill_release"]


def main():
    copy, out = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2]).resolve()
    out.mkdir(parents=True, exist_ok=False)
    skill = copy / "skills" / "taskalisk-execute" / "SKILL.md"
    original = skill.read_bytes()
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    results = {"skill_sha256": hashlib.sha256(original).hexdigest(), "python": sys.version.split()[0], "mutants": {}}
    base = subprocess.run(CMD, cwd=copy, env=env, capture_output=True, text=True)
    (out / "baseline.out").write_text(base.stderr + base.stdout)
    results["baseline_exit"] = base.returncode
    try:
        for name, old, new, expected in MUTANTS:
            text = original.decode("utf-8")
            pattern = r"\s+".join(re.escape(w) for w in old.split(" "))
            matches = re.findall(pattern, text)
            if len(matches) != 1:
                results["mutants"][name] = {"outcome": "BLOCKED", "reason": f"{len(matches)} matches"}
                continue
            skill.write_text(re.sub(pattern, lambda _m: new, text), encoding="utf-8")
            run = subprocess.run(CMD, cwd=copy, env=env, capture_output=True, text=True)
            skill.write_bytes(original)
            log = run.stderr + run.stdout
            (out / f"{name}.out").write_text(log)
            failing = sorted(set(re.findall(r"^(?:FAIL|ERROR): (\w+)", log, re.M)))
            outcome = "FAILED" if run.returncode else "PASSED"
            results["mutants"][name] = {
                "old": old, "new": new, "expected": expected, "exit": run.returncode, "outcome": outcome,
                "failing_tests": failing,
                "as_expected": (outcome == "FAILED") == (expected == "KILL"),
                "patch_sha256": hashlib.sha256(json.dumps([old, new]).encode()).hexdigest(),
            }
    finally:
        skill.write_bytes(original)
    results["restored"] = skill.read_bytes() == original
    (out / "results.json").write_text(json.dumps(results, indent=1) + "\n")
    print(json.dumps({k: (v["outcome"], v.get("failing_tests"), v.get("as_expected")) for k, v in results["mutants"].items()}, indent=1))
    print("baseline_exit", results["baseline_exit"], "restored", results["restored"])


if __name__ == "__main__":
    main()
