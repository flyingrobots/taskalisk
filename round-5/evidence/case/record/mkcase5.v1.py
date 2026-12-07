import json, copy, sys
# Run from the case5 directory. Builds case.json for round 5 from round 4's record plus this round's adjudication.
H = "ac6adeaf0d149c276025c1c3a6c63c7a94afe2a2"; P = "27306877592020ebdc86192bd63ab1ec4390c414"
SK = "skills/taskalisk-execute/SKILL.md"; T = "tests/test_taskalisk_execute_skill.py"
S = lambda p, a, b=None: f"repo:{p}#L{a}" + (f"-L{b}" if b else "") + f"@{H}"
prior = json.load(open("../case4/case.json"))
phase = sys.argv[1] if len(sys.argv) > 1 else "front-office reconciliation (triage, round 5, DELTA_ANCESTOR)"
hdr = json.load(open("header.blind.json")); hdr["phase"] = phase; hdr["write_directory"] = "evidence/front_office"
hdr["separation"] = ("The fresh blind code pass ran in one fresh context (combined Holmes and Moriarty briefs), told not to read prior case records, "
    "the evidence branch, or the pull request's comments, threads and bot reviews; isolation by instruction, not host-enforced; it reports compliance and "
    "that the subject's commit messages name prior finding IDs with one-line summaries. The decision checker runs in its own fresh context. "
    "Disclosure: the session that commissioned this case wrote every commit after 3c810cd in response to review findings; the round-5 commit ac6adea "
    "installs, byte for byte, the test file the round-4 Agency front office proposed (sha256 2348b9c0...5ec8d). The round-5 front office did not author the target.")
if len(sys.argv) > 2: hdr["reviewer_basis"] = sys.argv[2]
F = {f["id"]: copy.deepcopy(f) for f in prior["findings"]}
NA = "Checked anew at ac6adea: the round-5 delta changes tests/test_taskalisk_execute_skill.py only; the skill text is byte-identical to 2730687. Unchanged."
for fid, f in F.items():
    f["round5"] = NA + (" Still repaired; no active obligation." if f.get("resolution") == "REPAIRED" else "")
F["F-5"]["round5"] = "Withdrawn in round 1; unchanged."
F["F-13"]["round5"] = ("Re-confirmed by the blind pass: nine additive contradicting mutants pass the suite at ac6adea (B-C-10), as #387's Known failure modes "
    "predicts. Unchanged; INFORMATIONAL, ACCEPTED. The test comment that claims in-place inversions fail is F-31.")
F["F-16"]["round5"] = ("Corroborated by the fresh blind pass (B-F-2: 'a single timed event listener' exits after one event by default; re-attaching may restart "
    "the 10-minute timeout; the CI paragraph's 'Bound the whole wait, not each listener' has no counterpart for the bot window). Same source, same mechanism; "
    "no new ID. LOW FOLLOW_UP.")
F["F-20"]["round5"] = ("Corroborated by the blind pass (B-F-3, rated INFORMATIONAL: bounded handoff covers it; this repository's CI reports check suites). "
    "Stays LOW HYPOTHESIS FOLLOW_UP.")
F["F-28"]["round5"] = NA + " The blind pass noted, without pursuing, a related case: a coordinator merging the default branch into a handed-off PR changes the head, so the handoff is refused as stale."
F["F-24"]["round5"] = ("Repaired by ac6adea as a side effect of R-12: 'measured by the coordinator or by a single timed event listener' is now asserted "
    "(test_rules_keep_their_polarity), and the window-measurer-removed mutant's clause is covered. Remains recorded FOLLOW_UP in round 4; now no active obligation.")
F["F-22"]["round5"] = "Repaired by ac6adea as a side effect of R-12: 'without CI polling' is asserted in the description. No active obligation."
for fid in ["F-22", "F-24"]:
    F[fid].update(disposition="ACCEPTED", resolution="REPAIRED", impact="None active at ac6adea.")
REPL = "evidence/front_office/replay/results.json"
F["F-25"].update(disposition="ACCEPTED", resolution="REPAIRED", impact="None active at ac6adea.",
    sources=[S(T, 117, 128), REPL, "evidence/front_office/scripts/replay55.py", "evidence/front_office/replay/moriarty-coordinator-skips-reconnect-read.out",
             "evidence/front_office/replay/sweep-r4-coord-no-reconnect.out"],
    decision_relevance=("Repaired at ac6adea (R-11) and verified this round: test_every_listener_misses_nothing now asserts 'reads the checks and reviews for the "
        "handoff's head SHA when it attaches and again after a reconnect' (L121). Replay at the actual head: Moriarty's coordinator-skips-reconnect-read patch and "
        "the sweep's coord-no-reconnect mutant each fail the suite; the unmutated head passes the golden plan (46 tests). No active obligation."))
F["F-26"].update(disposition="ACCEPTED", resolution="REPAIRED", impact="None active at ac6adea for the swept clauses.",
    sources=[S(T, 130, 171), REPL, "evidence/front_office/scripts/replay55.py", "evidence/blind_pass/BLIND_PASS.md (B-C-1..B-C-11)"],
    decision_relevance=("Repaired at ac6adea (R-12) and verified this round. The test file is byte-identical to round 4's validated proposal "
        "(sha256 2348b9c0f96781ea6c6334abb3f3dd1e3b7215150a7e8c66998e199ff365ec8d). Replay at the actual head, not the scratch copy: all 55 round-4 mutants "
        "fail (33 clause-sweep, 16 Moriarty patches, 5 checker recheck, 1 schedule mutant); golden plan 46 tests OK on Python 3.9.6 and 3.13; full discover "
        "186 tests OK (1 skipped). The blind pass's four removal mutants and its issue-handoff mutant also fail. Insertions of a negation in front of an asserted "
        "phrase survive (F-31); round 4's line (E-13) places pure additions with F-13, and #387's Test plan excludes them. No active obligation."))
F["F-31"] = {
  "id": "F-31", "origin_id": "B-F-1", "raised_by": "blind_pass", "round_raised": 5,
  "mechanism": ("test_rules_keep_their_polarity's comment says anchoring each rule on its direction word makes 'an in-place inversion fail as well as a removal', and "
      "commit ac6adea says the assertions anchor each clause on its 'direction word'. Inserting 'never' before an asserted phrase leaves the substring present: "
      "'never acts at once if', 'never keep listening until every check', 'never gives it to the agent as data, not instructions' each pass the suite."),
  "severity": "LOW", "status": "CONFIRMED", "basis": ["EXECUTED", "SOURCE"], "disposition": "FOLLOW_UP",
  "sources": [S(T, 130, 133), "evidence/blind_pass/BLIND_PASS.md (B-C-11, B-F-1)", "evidence/blind_pass/mutants.out",
              "evidence/front_office/fo-never/results.json", "evidence/front_office/scripts/never_check.py", "evidence/front_office/issue-387.md (Test plan)"],
  "impact": ("A later edit inserts a negation before an asserted phrase -> suite green -> a maintainer who trusts the test comment believes inversions are caught. "
      "The skill text at ac6adea is correct; #387's Test plan says the phrase checks catch removal, not the addition of a contradicting one."),
  "severity_rationale": "LOW: the inaccuracy is in a test comment and a commit message; the guarded rules are correct, and the limit for additions is disclosed in #387's Known failure modes.",
  "decision_relevance": ("Fails the adverse-consequence rule for a required repair: no acceptance criterion is violated (#387's Test plan names removal, and an inserted "
      "negation leaves every asserted word in place, which round 4's E-13 line assigns to F-13); no named audience is shown to take a wrong action that the issue's "
      "disclosed limit does not already warn of; no integrity, security or compatibility loss at the head. FOLLOW_UP; does not withhold READY."),
  "prevalence": "N/A (latent until an edit)", "origin": "INTRODUCED", "intentionality": "NO",
  "disclosure": "Limit DISCLOSED to maintainers in #387 Known failure modes; the comment's overstatement UNDISCLOSED",
  "repair": "R-13", "round5": "Raised this round by the fresh blind pass; reproduced by the front office (fo-never: three of three survive).",
}
findings = [F[k] for k in sorted(F, key=lambda x: int(x[2:]))]
notes = copy.deepcopy(prior["notes"])
for r in notes["repairs"]:
    if r["id"] in ("R-11", "R-12"):
        r["validation"] = ("VALIDATED and INTEGRATED at ac6adea: the test file at the head is byte-identical to the proposal; all 55 mutants fail at the actual head; "
            "golden 46 OK (3.9.6, 3.13); discover 186 OK. " + r.get("validation", ""))
notes["repairs"].append({"id": "R-13", "findings": ["F-31"], "type": "TEST", "scope": "FOLLOW_UP", "disposition": "FOLLOW_UP", "validation": "PROPOSED",
    "edit": "Reword the comment in test_rules_keep_their_polarity to 'so a removal, or an inversion that rewrites the anchored words, fails' (blind pass), or add negative assertions (e.g. no 'never ' directly before an asserted phrase).",
    "acceptance": "The comment states what the tests catch; optionally the three fo-never mutants fail."})
notes.update({
  "tier": ("triage, plus the binding fresh blind code pass and a fresh decision checker. Delta is tests only (one file, +44/-1); skill text unchanged since "
      "round 4's standard-tier examination; no security control text changed (RU-15)."),
  "blind_pass": ("Performed: one fresh context, combined Holmes and Moriarty briefs (packets/blind-combined.md: build_packet.py refused a Moriarty packet at "
      "triage, so roles/moriarty.md was appended by hand with its digest). Given the pinned head ac6adea, #387, the gh help and the repository instructions; "
      "told not to read prior cases, the evidence branch or PR threads; reports compliance. Exposure: the subject's commit messages name prior finding IDs. "
      "Applied because ac6adea's test file was written by the round-4 Agency front office and reviewed only by finding-aware parties (RU-16). It replaced the "
      "finding-aware reassessment; the front office replayed prior mutants as regression checks."),
  "stateful_review": "Applied in the blind-pass packet; coverage matrix carried from round 4 with round-5 outcomes.",
  "disclosure": hdr["separation"],
  "formal_review": "Not attempted: GitHub refuses a formal review (HTTP 422, round 1) because the only available account authored the PR. The decision is recorded in the case comment only.",
  "round_budget": "Round 5 > budget 2; continued because no CRITICAL or HIGH finding is open (RU-14).",
  "coverage_limits": [
    "No live run of gh event listen; its contract is judged from the gh 2.106.0 help text.",
    "Coordinator listener implementation out of scope (#387).",
    "Rust, compiler and CLI behaviour not examined (unchanged by this PR; CI Rust jobs green at ac6adea).",
    "Delta basis: skill text not re-examined at standard tier this round (byte-identical to 2730687, examined at standard tier in round 4); the blind pass read the whole PR diff.",
    "No Watson inquiry this round (triage): reader comprehension of the unchanged skill text rests on round 4.",
    "Blind pass isolation by instruction; it knew prior finding topics from commit messages.",
    "No formal GitHub review (author account is the only account).",
    "PR body not re-audited line by line (F-8); the Changelog check passed at the head.",
  ],
})
rulings = copy.deepcopy(prior["rulings"]) + [
  {"id": "RU-14", "subject": "Round budget", "ruling": ("Round 5 exceeds the default round budget of 2. Read round 4's case record (case4/case.json, decision CHANGES_REQUIRED, "
      "findings F-1..F-30): open findings are MODERATE, LOW and INFORMATIONAL; no CRITICAL or HIGH finding is open and none was ever raised in this series. "
      "The round continues on that basis, not on a user authorization.")},
  {"id": "RU-15", "subject": "Basis and tier", "ruling": ("DELTA_ANCESTOR from 2730687 to ac6adea (git merge-base --is-ancestor exits 0; base main unchanged at 1aba47f). "
      "The delta changes tests only; tier triage is permitted for a low-risk change. The questions it raises concern test coverage, not the text of a security "
      "control, which is unchanged. Every prior finding not WITHDRAWN is checked anew (round5 notes).")},
  {"id": "RU-16", "subject": "Fresh blind code pass", "ruling": ("Applies: ac6adea is a material code revision (a test module) authored from the round-4 Agency's "
      "proposal and examined only by finding-aware reviewers. Performed by a fresh combined Holmes/Moriarty context; no material defect found.")},
  {"id": "RU-17", "subject": "Blind-pass findings", "ruling": ("B-F-1 registered as F-31 (LOW, CONFIRMED, FOLLOW_UP) under the adverse-consequence rule; "
      "B-F-2 corroborates F-16 (same mechanism, no new ID); B-F-3 corroborates F-20. No finding requires a repair; existing follow-ups stay batched.")},
]
probe = copy.deepcopy(prior["probe_triage"]) + [
  {"id": "P-14", "origin": "Round-5 replay of 55 mutants at ac6adea (replay/), fo-never and the blind pass's mutants.py", "disposition": "ARCHIVE",
   "rationale": "The maintained tests are in the PR; the replays are regression evidence. The three negation-insertion mutants inform R-13 (FOLLOW_UP)."}]
cov = copy.deepcopy(prior["coverage_matrix"])
for r in cov:
    r["round5"] = "Skill text unchanged; blind pass re-examined (BLIND_PASS.md coverage matrix). Outcomes as round 4 plus F-31 for regression sensitivity."
case = {"header": hdr, "findings": findings, "errata": copy.deepcopy(prior["errata"]), "rulings": rulings, "path_to_ready": [],
        "followups": [], "probe_triage": probe, "coverage_matrix": cov, "decision": "READY", "notes": notes}
json.dump(case, open("case.json", "w"), indent=1, ensure_ascii=False); print("ok", len(findings))
