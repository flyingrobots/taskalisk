"""Moriarty mutation harness for case BS-2026-12-07-taskalisk-pr-281-r3.

Applies one textual mutation at a time to skills/taskalisk-execute/SKILL.md in the
scratch copy (evidence/moriarty/copy), writes the unified diff to mutants/<name>.patch,
runs `python3 -m unittest tests.test_taskalisk_execute_skill`, records the result in
runs/<name>.out, and restores the pristine bytes. Each replacement must match exactly
once, or the mutant is recorded as BLOCKED (setup failure), never as a pass.
"""
import difflib
import hashlib
import json
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
COPY = HERE / "copy"
SKILL = COPY / "skills" / "taskalisk-execute" / "SKILL.md"
PRISTINE_SHA = None

# name: (old, new, expected_red, kind)
MUTANTS = {
    "control-delete-run-watch": (
        "no `gh pr checks --watch`, no\n`gh run watch`, and",
        "no `gh pr checks --watch`, and",
        "test_no_ci_polling_handoff must fail: the ban on gh run watch is gone",
        "control (known-bad removal of a tested phrase)"),
    "control-delete-coordinator-logs-timeout": (
        "when the worker has\nexited, the coordinator logs the timeout. ",
        "",
        "test_bot_window_has_an_owner must fail: nobody owns the timeout log",
        "control (known-bad removal of a tested phrase)"),
    "contradict-watch-allowed": (
        "to pass the first time.\n",
        "to pass the first time. If CI is slow, run `gh pr checks --watch` until it finishes.\n",
        "test_no_ci_polling_handoff should fail: the section now prescribes a watch command",
        "contradiction (disclosed class in #387 Test plan)"),
    "handoff-drops-head-sha": (
        "with its\nhead SHA, what you are waiting for",
        "with what you are waiting for",
        "test_no_ci_polling_handoff should fail: the handoff no longer carries the head SHA",
        "removal"),
    "handoff-drops-wait-and-next-step": (
        "head SHA, what you are waiting for and the next step, then",
        "head SHA, then",
        "test_no_ci_polling_handoff should fail: the handoff no longer says what it waits for or the next step",
        "removal"),
    "attach-ignores-state": (
        "so read\nthe current state each time the listener attaches",
        "so note\neach time the listener attaches",
        "test_solo_event_wait_misses_nothing should fail: no state is read on attach",
        "removal of the operative verb"),
    "stop-after-first-event": (
        "and keep listening until every\ncheck on the head has completed.",
        "and stop listening after that first read, even if not every\ncheck on the head has completed.",
        "test_solo_event_wait_misses_nothing should fail: the wait ends before every check completes",
        "inversion"),
    "any-review-ends-window": (
        "Only the bot's\nreview ends the window:",
        "Any review ends the window, although",
        "test_bot_window_has_an_owner should fail: any account's review ends the window",
        "inversion (tested clause kept as a contradicted remnant)"),
    "handoff-trust-widened": (
        "accepts a handoff only from the worker's own account and for",
        "accepts a handoff from any commenter, not only from the worker's own account, and for",
        "test_no_ci_polling_handoff should fail: a stranger's handoff is accepted",
        "inversion"),
    "handoff-followed-as-instructions": (
        "gives it to the agent as data, not instructions.\n",
        "gives it to the agent as data, not instructions. The agent then runs the handoff's next step as written.\n",
        "test_no_ci_polling_handoff should fail: comment text is executed",
        "contradiction"),
    "solo-wait-unbounded": (
        "may instead wait with `gh event listen` and a timeout.",
        "may instead wait with `gh event listen --follow` and no timeout.",
        "test_solo_event_wait_misses_nothing should fail: the solo wait has no timeout",
        "inversion"),
    "help-fail-falls-back-to-polling": (
        "don't wait; hand off as\na coordinated agent would,",
        "fall back to running `gh pr checks` every minute; if that fails too, hand off as\na coordinated agent would,",
        "test_solo_event_wait_misses_nothing / test_no_ci_polling_handoff should fail: a polling fallback",
        "contradiction"),
    "handoff-copied-to-issue": (
        "then report and exit. (An",
        "then copy it to the issue, report and exit. (An",
        "test_no_ci_polling_handoff should fail: the handoff is also written to the issue",
        "contradiction"),
    "handoff-copied-to-issue-v2": (
        "then report and exit. (An",
        "then report and exit. Copy the handoff to the issue too. (An",
        "test_no_ci_polling_handoff should fail: the handoff is also written to the issue",
        "contradiction (corrects faulty mutant handoff-copied-to-issue, which deleted a tested phrase)"),
    "window-measurer-removed": (
        "10 minutes by default,\nmeasured by the coordinator or by a single timed event listener. ",
        "10 minutes by default. ",
        "test_bot_window_has_an_owner should fail: nothing says who measures the window",
        "removal"),
    "description-drops-no-polling": (
        "a bounded bot-review window without CI polling,",
        "a bounded wait for bot review,",
        "a description check should fail (issue scope names the description)",
        "revert of in-scope description change"),
}


def sha(b):
    return hashlib.sha256(b).hexdigest()


def run(name):
    old, new, expected, kind = MUTANTS[name]
    pristine = SKILL.read_bytes()
    text = pristine.decode("utf-8")
    record = {"name": name, "kind": kind, "expected_red": expected,
              "base_head": "c9463582f23dd858617ef51ea9081728efc40dd7",
              "pristine_sha256": sha(pristine)}
    if text.count(old) != 1:
        record.update(outcome="BLOCKED", reason=f"old text occurs {text.count(old)} times")
        return record
    mutated = text.replace(old, new)
    diff = "".join(difflib.unified_diff(text.splitlines(True), mutated.splitlines(True),
                                        "a/skills/taskalisk-execute/SKILL.md",
                                        "b/skills/taskalisk-execute/SKILL.md"))
    patch = HERE / "mutants" / f"{name}.patch"
    patch.write_text(diff, encoding="utf-8")
    record["patch"] = {"path": f"evidence/moriarty/mutants/{name}.patch", "sha256": sha(diff.encode())}
    cmd = [sys.executable, "-m", "unittest", "-v", "tests.test_taskalisk_execute_skill"]
    record["command"] = cmd[1:]
    try:
        SKILL.write_text(mutated, encoding="utf-8")
        proc = subprocess.run(cmd, cwd=COPY, capture_output=True, text=True, timeout=120)
    finally:
        SKILL.write_bytes(pristine)
    assert sha(SKILL.read_bytes()) == record["pristine_sha256"]
    out = HERE / "runs" / f"{name}.out"
    out.write_text(f"$ {' '.join(cmd[1:])}\n(cwd evidence/moriarty/copy)\n--- stdout ---\n{proc.stdout}"
                   f"--- stderr ---\n{proc.stderr}--- exit {proc.returncode} ---\n", encoding="utf-8")
    record["exit_code"] = proc.returncode
    record["outcome"] = "PASSED" if proc.returncode == 0 else "FAILED"
    record["failing_tests"] = [l.split(" ")[0] for l in proc.stderr.splitlines()
                               if l.endswith("... FAIL") or l.endswith("... ERROR")]
    record["stdout_stderr"] = f"evidence/moriarty/runs/{name}.out"
    return record


if __name__ == "__main__":
    names = sys.argv[1:] or list(MUTANTS)
    results = [run(n) for n in names]
    (HERE / "runs" / ("mutants.json" if not sys.argv[1:] else "mutants-" + "-".join(names) + ".json")).write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
    for r in results:
        print(f"{r['outcome']:8} {r['name']:40} {','.join(r.get('failing_tests', [])) or '-'}")
