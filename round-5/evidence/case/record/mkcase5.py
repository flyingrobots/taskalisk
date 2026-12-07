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
hdr["evidence_locations"] = dict(json.load(open("header.checker.json"))["evidence_locations"], checker="evidence/checker/ (DECISION_CHECK.md and runs; DECISION_RECHECK.md if any)",
    merge_gate_reads="evidence/front_office/pr-state-read1.json, pr-state-read2.json, pr-threads-read1.json, pr-threads-read2.json, coderabbit-ac6adea.json; times in retrieved-at.txt")
hdr["authorized_actions"] = ("Front office: inspect; run the repository's Python tests and mutated scratch copies; read the PR's state, checks, threads and reviews; "
    "write case records under the scratchpad; update the existing case comment and file reports and evidence to baker-street/pr-281 with file_report.py. "
    "Not authorized: pushing to the PR branch, repairs, other comments, replying to or resolving threads, approving, merging, editing issues, a formal GitHub review. "
    "Never bypass hooks, never force-push, never delete receipts or evidence.")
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
F["F-25"]["round5"] = "Repaired at ac6adea (R-11 integrated); verified by replay at the head and by the checker's own mutant."
F["F-26"]["round5"] = "Repaired at ac6adea (R-12 integrated) against R-12's recorded acceptance; verified by the 55-mutant replay at the head. Inserted negations: F-31."
F["F-24"]["decision_relevance"] = "Repaired at ac6adea by R-12: the phrase is asserted (test L145, L167); the window-measurer-removed mutant fails (checker k5). No active obligation."
F["F-22"]["decision_relevance"] = "Repaired at ac6adea by R-12: 'without CI polling' is asserted in the description (test L149); the description-drops-no-polling mutant fails (checker k5). No active obligation."
F["F-30"]["round5"] = ("Corroborated by CodeRabbit's review of ac6adea (REPORTED; unresolved thread on SKILL.md L135-L136, evidence/front_office/coderabbit-ac6adea.json): "
    "'Bot-only handoffs can resume before the bot reviews', proposing that the resume condition follow the handoff's wait reason. Same mechanism and same repair "
    "as R-13 (round 4, Watson W-R-3). CodeRabbit says the handoff 'repeats without ending'; the case's reading stands that the cycle is bounded by the bot window, "
    "which the coordinator measures and which is anchored to undrafting (SKILL.md L155-L156), and the coordinator's wait is bounded (L136-L137). CodeRabbit also asks what a restarted worker does while its wait is still open; recorded as an extension of R-13. The clause is unchanged since round 4. Stays LOW, HYPOTHESIS for agent behaviour, FOLLOW_UP (RU-18).")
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
  "decision_relevance": ("Line with F-26 (E-13): an edit counts as removal when it removes or replaces asserted words. Round 4's 'Run' to 'Never run' mutant "
      "was caught only because the asserted word 'Run' (capitalised) changed to 'run'; an inserted negation that keeps every asserted word, such as 'Do not Run the' "
      "(checker k5) or 'never acts at once', is the addition class, so F-26's examples must not be read as covering negation. "
      "Fails the adverse-consequence rule for a required repair: no acceptance criterion is violated (#387's Test plan names removal, and an inserted "
      "negation leaves every asserted word in place, which round 4's E-13 line assigns to F-13); no named audience is shown to take a wrong action that the issue's "
      "disclosed limit does not already warn of; no integrity, security or compatibility loss at the head. FOLLOW_UP; does not withhold READY."),
  "prevalence": "N/A (latent until an edit)", "origin": "INTRODUCED", "intentionality": "NO",
  "disclosure": "Limit DISCLOSED to maintainers in #387 Known failure modes; the comment's overstatement UNDISCLOSED",
  "repair": "R-14", "round5": ("Raised this round by the fresh blind pass; reproduced by the front office (fo-never) and the checker (k5): three of three survive, "
      "and the checker's 'Do not Run the' survives as well."),
  "history": ("The overclaiming comment is the Agency's own text: round 4's Watson wrote it in the R-12 proposal (case4 evidence/watson/WATSON_REPAIRS.md L125), "
      "and R-12's new_claims field recorded 'None', which missed this claim; three round-4 checker passes did not catch it (E-18). The author installed the file byte for byte."),
}
findings = [F[k] for k in sorted(F, key=lambda x: int(x[2:]))]
notes = copy.deepcopy(prior["notes"])
for r in notes["repairs"]:
    if r["id"] == "R-13":
        r["round5_extension"] = "CodeRabbit (ac6adea thread): also state what a restarted worker does while its wait is still open, e.g. repost its handoff without a new wait."
    if r["id"] in ("R-11", "R-12"):
        r["validation"] = ("VALIDATED and INTEGRATED at ac6adea: the test file at the head is byte-identical to the proposal; all 55 mutants fail at the actual head; "
            "golden 46 OK (3.9.6, 3.13); discover 186 OK. " + r.get("validation", ""))
notes["repairs"].append({"id": "R-14", "findings": ["F-31"], "type": "TEST", "scope": "FOLLOW_UP", "disposition": "FOLLOW_UP", "validation": "PROPOSED",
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
  "checker": ("Decision check: FRESH_AGENT (evidence/checker/DECISION_CHECK.md): recommendation revise then issue; decision READY holds for the Baker Street "
      "component; required record fixes applied as worded (E-18, E-19, R-14 renumbering, stale fields, header). Recheck of the post-check additions (RU-18, F-30 note): "
      "same context, SEQUENTIAL_SELF_CHECK (evidence/checker/DECISION_RECHECK.md): revise then issue; decision statement scoped to the Baker Street component with the gate failure stated, and the branch-protection read saved; applied as worded."),
  "decision_statement": ("READY (Baker Street component, gate item 1, at ac6adea). Repository merge gate NOT met at 12:52:09Z: 1 unresolved CodeRabbit thread "
      "(SKILL.md L135-L136; F-30/R-13) and its CHANGES_REQUESTED review of ac6adea stand. Resolve it by a fix with a test or by an answer the reviewer accepts, "
      "then re-read the gate (CI, threads, review requests) before merging. Valid only for the recorded artifacts, environment, and examined scope."),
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
  {"id": "RU-18", "subject": "Merge-gate facts and CodeRabbit's review of ac6adea", "ruling": ("Read at head ac6adea on 2026-12-07 at 12:38:49Z and 12:52:09Z "
      "(pr-state-read1..2, pr-threads-read1..2, coderabbit-ac6adea.json). At the second read: ten checks COMPLETED SUCCESS (Changelog, Offline tests 3.9 and 3.13, "
      "Vendored writer provenance, Rust workspace, Rust native runner macOS, Rust planning bounds, Mermaid and Graphviz golden diagrams, CodeRabbit) and one "
      "superseded Changelog run CANCELLED beside a SUCCESS run; 0 open review requests; 4 review threads, 1 unresolved: CodeRabbit's on SKILL.md L135-L136 "
      "(12:43:35Z), with a CHANGES_REQUESTED review of ac6adea; reviewDecision CHANGES_REQUESTED; mergeStateStatus BLOCKED; main has no branch protection (HTTP 404, branch-protection-main.txt). "
      "The thread's substance is F-30, a LOW FOLLOW_UP that predates it; it raises no new mechanism, so the Agency's decision is unchanged. The repository gate "
      "is not met while that thread is unresolved: AGENTS.md resolves a thread by a fix with a test or by an answer the reviewer accepts. That is the author's "
      "or merging agent's step; this case is not authorized to reply to or resolve threads.")},
  {"id": "RU-17", "subject": "Blind-pass findings", "ruling": ("B-F-1 registered as F-31 (LOW, CONFIRMED, FOLLOW_UP) under the adverse-consequence rule; "
      "B-F-2 corroborates F-16 (same mechanism, no new ID); B-F-3 corroborates F-20. No finding requires a repair; existing follow-ups stay batched.")},
]
ERR = [
  {"id": "E-18", "timestamp": "2026-12-07T13:00:00Z", "original": "Round 4, R-12 new_claims: 'None: every phrase is copied from the head text (baseline green).'",
   "correction": "R-12 also added a factual claim in a test comment: 'so an in-place inversion fails as well as a removal'. That claim is refuted for inserted negations (F-31).",
   "reason": "Round-5 blind pass B-F-1 and checker K5; records require new claims in repair text to be checked.", "evidence": "evidence/blind_pass/BLIND_PASS.md; evidence/checker/DECISION_CHECK.md",
   "affected_decisions": "None: F-31 is FOLLOW_UP; round 4's decision stands as issued."},
  {"id": "E-19", "timestamp": "2026-12-07T13:00:00Z", "original": "Round-5 first edition: F-31's repair numbered R-13 (duplicating round 4's R-13); stale round5 notes on F-25, F-26; F-24 decision_relevance; header copied from the blind pass; notes.checker from round 4.",
   "correction": "F-31's repair is R-14; fields updated as listed by the checker.", "reason": "Decision check (record consistency).", "evidence": "evidence/checker/DECISION_CHECK.md",
   "affected_decisions": "None"},
]
rulings.sort(key=lambda r: int(r["id"][3:]))
probe = copy.deepcopy(prior["probe_triage"]) + [
  {"id": "P-14", "origin": "Round-5 replay of 55 mutants at ac6adea (replay/), fo-never and the blind pass's mutants.py", "disposition": "ARCHIVE",
   "rationale": "The maintained tests are in the PR; the replays are regression evidence. The three negation-insertion mutants inform R-14 (FOLLOW_UP)."}]
cov = copy.deepcopy(prior["coverage_matrix"])
for r in cov:
    r["round5"] = "Skill text unchanged; the blind pass re-examined it (BLIND_PASS.md coverage matrix). Outcome unchanged."
    if r["row"] == "Polling or retry loops":
        r["round5"] += " CodeRabbit's ac6adea thread corroborates F-30."
    if r["row"] == "Repository conventions":
        r["outcome"] = ("Golden green at ac6adea (46 tests, 3.9.6 and 3.13; discover 186). F-25 and F-26 repaired at ac6adea: 55/55 replayed mutants fail "
            "(evidence/front_office/replay/results.json). Inserted negations survive (F-31, FOLLOW_UP); F-27 FOLLOW_UP.")
        r["round5"] = "Regression sensitivity re-examined: replay, fo-never, blind-pass mutants, checker k5."
case = {"header": hdr, "findings": findings, "errata": copy.deepcopy(prior["errata"]) + ERR, "rulings": rulings, "path_to_ready": [],
        "followups": [], "probe_triage": probe, "coverage_matrix": cov, "decision": "READY", "notes": notes}
json.dump(case, open("case.json", "w"), indent=1, ensure_ascii=False); print("ok", len(findings))
