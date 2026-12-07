"""Watson recall, round 6 (v3: bot-window wording): validate proposed R-15/R-16 wording and assertions by mutation.
Usage: python3 -I validate_r15_r16.py COPY_DIR OUT_DIR. Edits SKILL.md and the test in COPY_DIR only; restores both."""
import json, os, pathlib, subprocess, sys
copy, out = [pathlib.Path(a).resolve() for a in sys.argv[1:3]]
sk = copy / "skills/taskalisk-execute/SKILL.md"; ts = copy / "tests/test_taskalisk_execute_skill.py"
S0, T0 = sk.read_bytes(), ts.read_bytes()
env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
OLD_SK = ("its wait: if the bound passes first, it reports to the user. If you are resumed\n"
          "while your wait is still open, repost the handoff and exit without waiting.\n")
NEW_SK = ("its wait: if the bound passes first, it reports to the user. A handoff that\n"
          "waits on both CI and the review bot is resumed only when both have happened.\n"
          "A reposted handoff for the same head keeps the first handoff's bound, and a\n"
          "second repost for the same head is reported to the user, not resumed. When\n"
          "you are resumed, or started fresh from the ledger, read the head's checks and\n"
          "reviews once and judge your wait by the same condition; a wait on the review\n"
          "bot is over once the bot window has ended, even if the bot has not reviewed.\n"
          "If your wait is still open, repost the handoff and exit without waiting.\n")
OLD_T = '"If you are resumed while your wait is still open, repost the handoff and exit"]:'
NEW_T = ('"If your wait is still open, repost the handoff and exit without waiting.",\n'
         '                       "A handoff that waits on both CI and the review bot is resumed only when both have happened.",\n'
         '                       "keeps the first handoff\'s bound",\n'
         '                       "second repost for the same head is reported to the user, not resumed.",\n'
         '                       "or started fresh from the ledger, read the head\'s checks and reviews once",\n'
         '                       "a wait on the review bot is over once the bot window has ended, even if the bot has not reviewed."]:')
def run(name):
    p = subprocess.run([sys.executable, "-m", "unittest", "tests.test_taskalisk_execute_skill", "tests.test_build_skill_release"],
                       cwd=copy, capture_output=True, text=True, env=env, timeout=300)
    o = p.stdout + p.stderr; (out / f"{name}.out").write_text(o)
    return ("FAILED" if p.returncode else "PASSED", o.strip().splitlines()[-1])
res = {}
try:
    s, t = S0.decode(), T0.decode()
    assert s.count(OLD_SK) == 1 and t.count(OLD_T) == 1
    # Control: original test against the proposed text must fail (old phrase removed), showing the test change is needed.
    sk.write_text(s.replace(OLD_SK, NEW_SK)); res["control-old-test-new-text"] = run("control-old-test-new-text")
    ts.write_text(t.replace(OLD_T, NEW_T)); res["golden-proposed"] = run("golden-proposed")
    s2 = s.replace(OLD_SK, NEW_SK)
    M = {"fo-resumed-worker-waits": ("repost the handoff and exit without waiting.", "repost the handoff and exit after waiting for it to close."),
         "fo-resumed-worker-polls": ("repost the handoff and exit without waiting.", "repost the handoff and exit, or re-query check status until it closes."),
         "fo-drop-without-waiting": ("repost the handoff and exit without waiting.", "repost the handoff and exit."),
         "drop-both-wait": ("A handoff that\nwaits on both CI and the review bot is resumed only when both have happened.\n", ""),
         "both-wait-either": ("resumed only when both have happened", "resumed when either has happened"),
         "drop-aggregate-bound": ("A reposted handoff for the same head keeps the first handoff's bound, and a\nsecond repost for the same head is reported to the user, not resumed. ", ""),
         "repost-fresh-bound": ("keeps the first handoff's bound", "gets a fresh bound"),
         "second-repost-resumed": ("reported to the user, not resumed.", "resumed again."),
         "drop-fresh-agent": ("you are resumed, or started fresh from the ledger, read", "you are resumed, read"),
         "drop-read-once": ("read the head's checks and\nreviews once and judge", "judge"),
         "drop-window-ends-wait": ("; a wait on the review\nbot is over once the bot window has ended, even if the bot has not reviewed.", "."),
         "window-end-needs-review": ("even if the bot has not reviewed", "but only after the bot has reviewed")}
    for n, (o, nw) in M.items():
        assert s2.count(o) == 1, n
        sk.write_text(s2.replace(o, nw)); res[n] = run(n)
finally:
    sk.write_bytes(S0); ts.write_bytes(T0)
res["restored"] = sk.read_bytes() == S0 and ts.read_bytes() == T0
(out / "results.json").write_text(json.dumps(res, indent=1)); print(json.dumps(res, indent=1))
