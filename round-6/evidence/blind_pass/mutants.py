"""Blind-pass mutation trials on the scratch copy of 614ed9f.

Each mutant replaces one exact span of skills/taskalisk-execute/SKILL.md (whitespace-normalised
lines are kept as in the file), runs tests.test_taskalisk_execute_skill, records the result, and
restores the original bytes. Run from anywhere: python3.13 -I mutants.py
"""
import hashlib
import json
import os
import pathlib
import subprocess

HERE = pathlib.Path(__file__).resolve().parent
COPY = HERE / "copy"
SKILL = COPY / "skills" / "taskalisk-execute" / "SKILL.md"
OUT = HERE / "mutants"

MUTANTS = [
    # name, old, new, expected_red (or None when the mutant is expected to survive by design)
    ("resume-on-any-completion",
     "resumes you only after all the\nhead's checks have completed, for a wait on CI, or after the bot has reviewed\nthat head or the bot window has ended, for a wait on the review bot, and bounds",
     "resumes you only after all the\nhead's checks have completed or the bot window has ended, and bounds",
     "test_resume_matches_what_the_handoff_waits_for fails"),
    ("swap-resume-wait-kinds",
     "for a wait on CI, or after the bot has reviewed\nthat head or the bot window has ended, for a wait on the review bot",
     "for a wait on the review bot, or after the bot has reviewed\nthat head or the bot window has ended, for a wait on CI",
     "test_resume_matches_what_the_handoff_waits_for fails"),
    ("drop-repost-rule",
     " If you are resumed\nwhile your wait is still open, repost the handoff and exit without waiting.",
     "",
     "test_resume_matches_what_the_handoff_waits_for fails"),
    ("resumed-worker-waits",
     "repost the handoff and exit without waiting.",
     "repost the handoff and exit after waiting for it to close.",
     "a resumed worker told to wait should fail some test"),
    ("resumed-worker-polls",
     "repost the handoff and exit without waiting.",
     "repost the handoff and exit, or re-query check status until it closes.",
     "a resumed worker told to poll should fail some test"),
    ("bot-wait-on-any-head",
     "after the bot has reviewed\nthat head",
     "after the bot has reviewed\nany head",
     "test_resume_matches_what_the_handoff_waits_for fails"),
    ("bot-wait-drops-window-end",
     "or after the bot has reviewed\nthat head or the bot window has ended, for a wait on the review bot",
     "or after the bot has reviewed\nthat head, for a wait on the review bot",
     "test_resume_matches_what_the_handoff_waits_for fails"),
    ("ci-wait-on-first-check",
     "resumes you only after all the\nhead's checks have completed, for a wait on CI,",
     "resumes you only after the first of the\nhead's checks has completed, for a wait on CI,",
     "test_resume_matches_what_the_handoff_waits_for or test_every_listener_misses_nothing fails"),
    ("resume-negated-prefix",
     "If you are resumed\nwhile your wait is still open, repost the handoff and exit without waiting.",
     "Never do this: If you are resumed\nwhile your wait is still open, repost the handoff and exit without waiting.",
     None),
]


def run():
    original = SKILL.read_bytes()
    OUT.mkdir(exist_ok=True)
    results = []
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    try:
        for name, old, new, expected in MUTANTS:
            text = original.decode("utf-8")
            count = text.count(old)
            if count != 1:
                results.append({"name": name, "outcome": "BLOCKED", "reason": f"old span occurs {count} times"})
                continue
            mutated = text.replace(old, new)
            patch_sha = hashlib.sha256(json.dumps([old, new]).encode()).hexdigest()
            SKILL.write_text(mutated, encoding="utf-8")
            proc = subprocess.run(["python3.13", "-m", "unittest", "tests.test_taskalisk_execute_skill"],
                                  cwd=COPY, env=env, capture_output=True, text=True, timeout=120)
            (OUT / f"{name}.out").write_text(proc.stdout + proc.stderr, encoding="utf-8")
            failing = sorted({line.split()[1] for line in (proc.stdout + proc.stderr).splitlines()
                              if line.startswith(("FAIL:", "ERROR:"))})
            results.append({"name": name, "patch_sha256": patch_sha, "exit": proc.returncode,
                            "outcome": "PASSED" if proc.returncode == 0 else "FAILED",
                            "failing_tests": failing, "expected_red": expected})
            SKILL.write_bytes(original)
    finally:
        SKILL.write_bytes(original)
    assert SKILL.read_bytes() == original
    (HERE / "mutants.json").write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
    for r in results:
        print(json.dumps(r))


if __name__ == "__main__":
    run()
