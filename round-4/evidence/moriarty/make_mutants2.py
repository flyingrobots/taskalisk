"""Second batch: corrected issue-copy mutant and pure-removal mutants. Same method as make_mutants.py."""
import hashlib, json, pathlib, subprocess, sys
M = pathlib.Path(sys.argv[1]); COPY = M / "copy"; SK = COPY / "skills/taskalisk-execute/SKILL.md"
HEAD = "27306877592020ebdc86192bd63ab1ec4390c414"
orig = SK.read_bytes(); t = orig.decode()
MUT = [
 ("handoff-also-on-issue", "then report and exit. (An\nissue comment would need the user's approval of its exact text.)", "then report and exit. Post the same handoff comment on the issue too.",
  "the handoff is never posted on the issue (#387 acceptance 3); corrected successor of the faulty handoff-copied-to-issue"),
 ("solo-no-stop-when-over", ", and stop there if the wait is\nalready over", "",
  "removal: the solo agent stops when the state read at attach shows the wait is over (#387 acceptance 5, 'misses nothing')"),
 ("solo-no-read-after-event", "so after each\nevent read the checks once, with `gh pr checks`, and keep", "so keep",
  "removal: after each check-suite event the solo agent reads the checks (#387 acceptance 5)"),
 ("solo-no-subscription-fallback", ", or the\naccount has no access to event subscriptions (they work only for pull requests\non github.com, and each account has a limited number)", "",
  "removal: the solo agent hands off when subscriptions are unavailable"),
 ("coordinator-no-ledger-restart", ", or starts a fresh\nagent from its ledger", "",
  "removal: the coordinator can start a fresh agent from its ledger"),
]
recs = json.loads((M / "mutants.json").read_text())
for name, old, new, red in MUT:
    assert t.count(old) == 1, name
    SK.write_text(t.replace(old, new), encoding="utf-8")
    diff = subprocess.run(["git", "-C", str(COPY), "diff", "--", "skills/taskalisk-execute/SKILL.md"], capture_output=True, check=True).stdout
    SK.write_bytes(orig)
    (M / "mutants" / f"{name}.patch").write_bytes(diff)
    rec = {"name": name, "base_head": HEAD, "patch": {"path": f"{name}.patch", "sha256": hashlib.sha256(diff).hexdigest()},
           "command": ["python3", "-m", "unittest", "-v", "tests.test_taskalisk_execute_skill"], "expected_red": red}
    (M / "mutants" / f"{name}.json").write_text(json.dumps(rec, indent=2) + "\n"); recs.append(rec)
for r in recs: r["patch"]["path"] = "mutants/" + r["name"] + ".patch"
(M / "mutants.json").write_text(json.dumps(recs, indent=2) + "\n")
assert SK.read_bytes() == orig
