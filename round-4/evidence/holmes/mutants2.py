"""Mutation calibration for tests/test_taskalisk_execute_skill.py in the fair copy.

Each mutant replaces one exact span of skills/taskalisk-execute/SKILL.md (which must occur once),
runs the skill test module, records the outcome, and restores the original bytes.
Usage: python3 -I mutants.py COPY_DIR OUT_JSON
"""
import json
import os
import pathlib
import subprocess
import sys

COPY = pathlib.Path(sys.argv[1])
OUT = pathlib.Path(sys.argv[2])
SKILL = COPY / "skills" / "taskalisk-execute" / "SKILL.md"

# name -> (old, new, expectation): "KILL" means the suite should fail, "SURVIVE" means a known blind spot.
MUTANTS = {
    "solo-no-stop-if-over": (", and stop there if the wait is\nalready over.", ".", "?"),
    "solo-no-gh-pr-checks-read": ("so after each\nevent read the checks once, with `gh pr checks`, and keep", "so keep", "?"),
    "coordinator-no-bot-window-end": (" or the bot window has ended", "", "?"),
    "solo-timeout-hands-off-nowhere": ("stop waiting and hand off\nto the user.", "stop waiting and hand off\nto nobody; keep listening.", "?"),
    "bot-window-no-review-event-read": (" and after each review event;", ";", "?"),
    "drop-issue-comment-reason": (" (An\nissue comment would need the user's approval of its exact text.)", "", "?"),
    "solo-no-access-clause": (", or the\naccount has no access to event subscriptions (they work only for pull requests\non github.com, and each account has a limited number)", "", "?"),
}
OLD_MUTANTS = {
    # Removal of round-4 clauses: each should be killed.
    "coordinator-listener-no-attach-read": (
        "coordinator's listener reads the checks and reviews for the handoff's head SHA\nwhen it attaches and again after a reconnect, ",
        "coordinator's listener ", "KILL"),
    "coordinator-listener-no-reconnect-read": (
        "when it attaches and again after a reconnect, acts", "when it attaches, acts", "KILL"),
    "coordinator-no-act-at-once": (
        "acts at once if what the handoff\nwaits for has already happened on that head, ", "", "KILL"),
    "coordinator-unbounded": (
        ", and bounds its wait:\nif the bound passes first, it reports to the user.", ".", "KILL"),
    "coordinator-resumes-on-first-suite": (
        "resumes you only after all the\nhead's checks have completed", "resumes you after the first\ncheck suite completes", "KILL"),
    "bot-window-no-attach-read": (
        "read the reviews when the listener attaches, again\nafter a reconnect and after each review event",
        "after each review event, read the reviews", "KILL"),
    "bot-window-ignores-earlier-bot-review": (
        "if the bot has already reviewed\nthe current head, the window is over, and ", "", "KILL"),
    "handoff-missing-next-step": (
        "with its\nhead SHA, what you are waiting for and the next step", "with its\nhead SHA", "KILL"),
    # Subtle weakenings that keep the tested phrases: expected blind spots (stated limitation of #387).
    "coordinator-bound-reports-nobody": (
        "if the bound passes first, it reports to the user.", "if the bound passes first, it keeps waiting. It bounds its wait.", "SURVIVE?"),
    "coordinator-reconnect-only-once": (
        "when it attaches and again after a reconnect", "when it attaches and again after a reconnect (the first one only)", "SURVIVE?"),
    "contradicting-watch-added": (
        "Run the\nrepository's required checks locally before each push",
        "If in doubt, run `gh pr checks --watch` anyway. Run the\nrepository's required checks locally before each push", "SURVIVE?"),
    "prescribe-watch-instead": (
        "no `gh pr checks --watch`, no\n`gh run watch`", "use `gh pr checks --watch` or\n`gh run watch`", "SURVIVE?"),
    "trust-any-account": (
        "accepts a handoff only from the worker's own account and for",
        "accepts a handoff from any account (not only from the worker's own account) and for", "SURVIVE?"),
}


def run():
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    p = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill"],
                       cwd=COPY, capture_output=True, text=True, env=env, timeout=120)
    return p.returncode, p.stderr


original = SKILL.read_bytes()
results = {}
try:
    rc, _ = run()
    results["_control_unmutated"] = {"exit": rc}
    for name, (old, new, expect) in MUTANTS.items():
        src = original.decode("utf-8")
        count = src.count(old)
        if count != 1:
            results[name] = {"outcome": "BLOCKED", "reason": f"span occurs {count} times"}
            continue
        SKILL.write_text(src.replace(old, new), encoding="utf-8")
        rc, err = run()
        failing = [l for l in err.splitlines() if l.startswith(("FAIL:", "ERROR:"))]
        results[name] = {"expect": expect, "exit": rc, "outcome": "FAILED" if rc else "PASSED", "failing": failing}
        SKILL.write_bytes(original)
finally:
    SKILL.write_bytes(original)
    rc, _ = run()
    results["_control_restored"] = {"exit": rc}

OUT.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
print(json.dumps(results, indent=2))
