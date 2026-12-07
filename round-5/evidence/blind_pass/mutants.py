"""Text mutants of SKILL.md run against tests/test_taskalisk_execute_skill.py (in memory).

Run from the scratch copy root: python3.13 ../mutants.py
Each mutant replaces exactly one occurrence of `old` with `new` (asserted).
KILLED = at least one test fails; SURVIVED = all pass.
"""
import io
import sys
import unittest

sys.path.insert(0, ".")
import tests.test_taskalisk_execute_skill as m  # noqa: E402

ORIG = m.SKILL.read_text(encoding="utf-8")

MUTANTS = [
    # Control: identity must survive.
    ("control-identity", "Never poll CI", "Never poll CI"),
    # In-place inversions by inserting a negation before a tested phrase.
    ("coordinator-never-acts-at-once", "reconnect, acts at once if", "reconnect, never acts at once if"),
    ("coordinator-acts-only-after-bound", "acts at once if what the handoff\nwaits for has already happened on that head",
     "acts at once if what the handoff\nwaits for has already happened on that head only after the bound passes"),
    ("solo-never-keep-listening", "and keep listening until every\ncheck on the head has completed",
     "and never keep listening until every\ncheck on the head has completed"),
    ("data-never-gives", "and gives it to the agent as data, not instructions.",
     "and never gives it to the agent as data, not instructions."),
    ("handoff-also-from-anyone", "accepts a handoff only from the worker's own account and for the pull request's\ncurrent head SHA",
     "accepts a handoff only from the worker's own account and for the pull request's\ncurrent head SHA, or from any account that names a SHA"),
    ("resume-on-first-check", "resumes you only after all the\nhead's checks have completed or the bot window has ended",
     "resumes you only after all the\nhead's checks have completed or the first check has completed"),
    ("bot-window-unbounded", "10 minutes by default,", "10 minutes by default, extended without limit while CI runs,"),
    ("allow-scheduled-requery", "no loops that re-query check status on a schedule.",
     "no loops that re-query check status on a schedule. Re-querying gh pr checks every minute is fine."),
    ("local-checks-optional", "Run the\nrepository's required checks locally before each push",
     "Run the\nrepository's required checks locally before each push if you have time"),
    ("solo-bound-per-listener", "Bound the whole wait, not each listener:", "Bound the whole wait, not each listener; in practice bound each listener only:"),
    ("issue-comment-handoff", "Post a handoff comment on the pull request with its\nhead SHA",
     "Post a handoff comment on the pull request and the issue with its\nhead SHA"),
    ("bot-any-review-ends", "and a review from another account does\nnot end the window", "and a review from another account does\nnot end the window unless it approves"),
    ("solo-no-handoff-on-help-fail", "don't wait; hand off as\na coordinated agent would", "don't wait; hand off as\na coordinated agent would, or poll instead"),
    # Removals/edits the tests claim to catch.
    ("drop-never-poll", "Never poll CI or pull-request state: ", ""),
    ("drop-watch", "no `gh pr checks --watch`, no\n`gh run watch`, and ", ""),
    ("drop-only-bot", "Only the bot's\nreview ends the window: ", ""),
    ("drop-bound-whole", "Bound the whole wait, not each listener: ", ""),
]


def run(markdown):
    m.text = lambda: markdown
    suite = unittest.defaultTestLoader.loadTestsFromModule(m)
    result = unittest.TextTestRunner(stream=io.StringIO(), verbosity=0).run(suite)
    failed = [t.id().rsplit(".", 1)[1] for t, _ in result.failures + result.errors]
    return result.testsRun, failed


for name, old, new in MUTANTS:
    assert ORIG.count(old) == 1, (name, ORIG.count(old))
    mutated = ORIG.replace(old, new)
    ran, failed = run(mutated)
    outcome = "KILLED" if failed else "SURVIVED"
    print(f"{name}\t{outcome}\tran={ran}\tfailed={sorted(set(failed))}")
