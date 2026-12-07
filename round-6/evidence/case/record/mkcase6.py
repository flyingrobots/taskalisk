import json, copy, sys
# Run from the case6 directory. Builds case.json for round 6 from round 5's record plus this round's adjudication.
H = "614ed9fb7bd53f1e47adf187060e27913d923878"; P = "ac6adeaf0d149c276025c1c3a6c63c7a94afe2a2"
SK = "skills/taskalisk-execute/SKILL.md"; T = "tests/test_taskalisk_execute_skill.py"
S = lambda p, a, b=None: f"repo:{p}#L{a}" + (f"-L{b}" if b else "") + f"@{H}"
prior = json.load(open("../case5/case.json"))
ext = json.load(open("round6-extra.json")) if len(sys.argv) > 1 and sys.argv[1] == "--extra" else {}
hdr = json.load(open("header.json")); hdr["phase"] = "front-office reconciliation (focused, round 6, DELTA_ANCESTOR)"; hdr["write_directory"] = "evidence/front_office"
hdr["evidence_locations"] = dict(hdr["evidence_locations"],
    watson="evidence/watson/WATSON_FIRST.md (frozen, sha256 c1b62e60...a846c); WATSON_REPAIRS.md (recall)",
    blind_pass="evidence/blind_pass/BLIND_PASS.md, mutants.py, mutants.json, mutants/*.out, baseline.out",
    front_office="evidence/front_office/ (COMMANDS.md, golden and discover outputs, red-742e8ab.txt, replay/, fo-mutants/, GitHub reads)",
    checker="evidence/checker/ (DECISION_CHECK.md, DECISION_RECHECK.md, kmutants.py, kmut/, kpromote.py, kpromote/, golden-py39.txt, golden-py313.txt, red-742e8ab.txt)",
    merge_gate_reads="evidence/front_office/pr-state-read1.json, pr-state-read2.json, pr-threads-read1.json, pr-threads-read2.json, coderabbit-check-614ed9f.json; times in retrieved-at.txt")
F = {f["id"]: copy.deepcopy(f) for f in prior["findings"]}
NA = ("Checked anew at 614ed9f: the round-6 delta changes SKILL.md L136-L139 (the coordinator's resume condition and a new resumed-worker rule), adds one test "
      "and rewords one test comment; this finding's text and mechanism are untouched. Unchanged.")
for fid, f in F.items():
    f["round6"] = NA + (" Still repaired; no active obligation." if f.get("resolution") == "REPAIRED" else "")
F["F-5"]["round6"] = "Withdrawn in round 1; unchanged."
F["F-13"]["round6"] = ("Re-confirmed: the blind pass's resume-negated-prefix control survives, as the reworded test comment and #387's Known failure modes now both say. "
    "INFORMATIONAL, ACCEPTED. The resumed-worker survivors are F-32.")
for fid in ["F-25", "F-26"]:
    F[fid]["round6"] = ("Still repaired at 614ed9f. Replay of round 4's 55 mutants at the head: 50 apply and fail as before; 4 Moriarty patches whose context "
        "lines changed apply with `git apply -C1` and fail; coordinator-bound-unreported (context changed) was re-applied as the same text replacement "
        "and fails (evidence/front_office/replay/). 55 of 55 fail; golden 47 OK. No active obligation.")
F["F-28"]["round6"] = (NA + " The new repost rule does not address a head that moves away from the handoff's SHA; R-13's F-28 part remains a follow-up.")
F["F-29"]["round6"] = NA + " R-13's F-29 part remains a follow-up."
F["F-30"].update(disposition="ACCEPTED", resolution="REPAIRED", impact="None active at 614ed9f.",
    sources=[S(SK, 133, 139), S(T, 130, 139), "evidence/front_office/red-742e8ab.txt", "evidence/front_office/golden-python3.13.txt",
             "evidence/blind_pass/BLIND_PASS.md (H-C-11, M-A-1)", "evidence/front_office/pr-threads-read1.json"],
    decision_relevance=("Repaired at 614ed9f (R-13's F-30 part, with CodeRabbit's extension): the coordinator 'resumes you only after all the head's checks have "
        "completed, for a wait on CI, or after the bot has reviewed that head or the bot window has ended, for a wait on the review bot' (L135-L138), and 'If you "
        "are resumed while your wait is still open, repost the handoff and exit without waiting' (L138-L139). Diagnostic RED: the red commit 742e8ab fails the new "
        "test on its four assertions (assertion failures, not setup). GREEN at the head (47 tests, 3.9.6 and 3.13). The blind pass killed six condition and "
        "removal mutants of the new text. No active obligation; the repost rule's own gaps are F-32, F-33, F-36..F-38."))
F["F-30"]["round6"] = "Repaired by 614ed9f; verified (RED at 742e8ab, GREEN at head, six mutants killed)."
F["F-31"].update(disposition="ACCEPTED", resolution="REPAIRED", impact="None active at 614ed9f.",
    sources=[S(T, 141, 143), "evidence/blind_pass/BLIND_PASS.md (H-C-14, M-A-3)"],
    decision_relevance=("Repaired at 614ed9f (R-14, comment variant): the comment now reads 'Anchor each rule on its direction word, so a removal or an edit to "
        "those words fails. A negation added before an asserted phrase still passes', which matches the tests (the blind pass's negated-prefix control survives) "
        "and #387's Known failure modes. No active obligation."))
F["F-31"]["round6"] = "Repaired by 614ed9f (comment reworded); verified by the blind pass (H-C-14)."
CI9 = "criterion 9 (#387, added 2026-12-07T12:59:03Z)"
new = [
 {"id": "F-32", "origin_id": "H-F-1 (M-A-2)", "raised_by": "blind_pass", "round_raised": 6,
  "mechanism": ("test_resume_matches_what_the_handoff_waits_for asserts 'If you are resumed while your wait is still open, repost the handoff and exit', "
      "stopping before 'without waiting'. Edits after 'exit' survive the suite: 'exit after waiting for it to close', 'exit, or re-query check status until it "
      "closes', and dropping 'without waiting'."),
  "severity": "LOW", "status": "CONFIRMED", "basis": ["EXECUTED", "SOURCE"], "disposition": "FOLLOW_UP",
  "sources": [S(T, 136), S(SK, 138, 139), "evidence/blind_pass/mutants.json (resumed-worker-waits, resumed-worker-polls)",
              "evidence/front_office/fo-mutants/results.json", "evidence/front_office/scripts/fo_mutants.py", "evidence/front_office/issue-387.md (criterion 9, Test plan)"],
  "impact": ("A later edit adds a wait after 'exit' -> suite green -> a maintainer relying on the named test accepts it -> resumed workers wait. The skill text at "
      "614ed9f is correct, and the general 'Never poll CI' sentence (L120) would still contradict a polling edit."),
  "severity_rationale": "LOW: latent test gap; current text correct; a polling edit would contradict the asserted no-polling rule in the same section.",
  "decision_relevance": ("Every word of " + CI9 + "'s rule ('a worker resumed while its wait is still open reposts the handoff and exits') is asserted. The surviving "
      "edits keep those words and add a wait or a contradicting alternative after them: the addition class that #387's Test plan discloses (F-13), or words no "
      "criterion names (F-27 class). Under E-13's line (an edit that removes or replaces the operative words of a criterion-named rule is removal) they are not "
      "removals: 'repost' and 'exit' survive and are asserted. Fails the adverse-consequence rule for a required repair: no criterion violated, no audience shown "
      "to take a wrong action at this head, no integrity loss. FOLLOW_UP; does not withhold READY."),
  "prevalence": "N/A (latent until an edit)", "origin": "INTRODUCED", "intentionality": "NO", "disclosure": "UNDISCLOSED to maintainers",
  "repair": "R-15", "round6": "Raised by the blind pass; reproduced by the front office (fo-mutants: three of three pass the suite)."},
 {"id": "F-33", "origin_id": "M-F-1 (M-A-4); corroborated by W-O-1", "raised_by": "blind_pass", "round_raised": 6,
  "mechanism": ("Each handoff's coordinator wait is bounded (L137-L138), but nothing bounds the sequence resume -> repost -> resume: a reposted handoff is a new "
      "handoff with a fresh bound, and nothing limits the number of reposts. The solo path bounds 'the whole wait, not each listener' (L153); the coordinated "
      "path has no counterpart. A loop needs the coordinator's 'has happened' and the worker's 'still open' judgements of the same head to disagree persistently."),
  "severity": "MODERATE", "status": "HYPOTHESIS", "basis": ["SOURCE", "INFERENCE"], "disposition": "FOLLOW_UP",
  "sources": [S(SK, 133, 139), S(SK, 153), S(SK, 162, 164), "evidence/blind_pass/BLIND_PASS.md (M-A-4, M-F-1)", "evidence/watson/WATSON_FIRST.md (W-O-1)"],
  "impact": ("If triggered: coordinator and worker disagree persistently on whether the wait is over -> the coordinator keeps resuming or starting agents and the "
      "agent keeps reposting -> repeated agent starts, API reads and PR comments with no bound; maintainers and the user see repeated handoffs. The absence of an "
      "aggregate bound is CONFIRMED by source; the trigger is a HYPOTHESIS."),
  "severity_rationale": ("MODERATE on impact if triggered (unbounded repeated agent starts and comments: the consumption #387 exists to remove); not HIGH: no "
      "integrity, security or compatibility loss, and the merge gate is unaffected."),
  "decision_relevance": ("Criterion 8 asks that the listeners 'are bounded'; each coordinator wait is. Criterion 5's 'bounds the whole wait' is written for the solo "
      "wait only. No identified trigger at this head: both parties read the same head's checks and reviews, and the coordinator logs the bot window's timeout on the "
      "pull request (L162-L164), which a worker reading state sees. The round-5 head left a resumed worker with an open wait no instruction at all (F-30's "
      "handoff-and-resume cycle); round 6 narrows spurious resumes. Hypothesis: cannot be a required repair; the uncertainty does not bear on whether a criterion "
      "is met, so FOLLOW_UP rather than INVESTIGATE."),
  "prevalence": "UNKNOWN; no persistent trigger identified", "origin": "INTRODUCED", "intentionality": "NO", "disclosure": "UNDISCLOSED to maintainers",
  "repair": "R-16", "round6": "Raised by the blind pass; Watson's first deposition reached the same cycle independently from the same source (W-O-1, INFORMATIONAL)."},
 {"id": "F-34", "origin_id": "M-F-2 (M-A-5)", "raised_by": "blind_pass", "round_raised": 6,
  "mechanism": ("'All the head's checks have completed' and 'every check on the head has completed' are vacuously true before any check suite has registered on a "
      "new head; the attach-time reads with 'acts at once' (coordinator) and 'stop there if the wait is already over' (solo) can then end a CI wait before CI runs."),
  "severity": "LOW", "status": "HYPOTHESIS", "basis": ["SOURCE", "INFERENCE"], "disposition": "FOLLOW_UP",
  "sources": [S(SK, 133, 136), S(SK, 148, 153), S(SK, 114, 118), "subject/AGENTS.md (Merge gate item 3)", "evidence/blind_pass/BLIND_PASS.md (M-A-5, M-F-2)"],
  "impact": ("If triggered: a CI wait ends early -> the worker resumes and finds no checks -> it reposts (feeding F-33) or proceeds; undrafting requires green CI "
      "and the merge gate requires required checks green and reports 'no CI' rather than calling it green, so the merge is still guarded. Live gh behaviour with "
      "zero checks not observed."),
  "severity_rationale": ("LOW, which departs from the blind pass's MODERATE: the worst triggered outcome is an early resume or an early undraft and bot window on a head "
      "whose checks have not run; the merge gate re-reads CI. Bounded, minor impairment."),
  "decision_relevance": ("Criteria 5, 8 and 9 use the same predicate, so the text meets them; this is a gap in the specification, the same family as F-20 "
      "(status-only CI). Hypothesis on GitHub behaviour; FOLLOW_UP."),
  "prevalence": "UNKNOWN (likely the seconds between a push and check-suite registration; persistent where every workflow skips a head)",
  "origin": "PRE_EXISTING", "intentionality": "UNKNOWN", "disclosure": "UNDISCLOSED to maintainers", "repair": "R-17",
  "round6": "Raised by the blind pass; the predicate wording predates round 6 (round-4 text), so origin is PRE_EXISTING within this PR."},
 {"id": "F-35", "origin_id": "H-F-2", "raised_by": "blind_pass", "round_raised": 6,
  "mechanism": "The coordinator's handoff duties (accept, listen, resume, bound, log the bot timeout) appear only in the worker-addressed 'Review and merge gate' section; 'Coordinator rules' does not point to them.",
  "severity": "INFORMATIONAL", "status": "CONFIRMED", "basis": ["SOURCE"], "disposition": "FOLLOW_UP",
  "sources": [S(SK, 129, 139), S(SK, 183), "evidence/blind_pass/BLIND_PASS.md (H-F-2)"],
  "impact": "No identified adverse consequence; #387 scopes the text to this section.",
  "decision_relevance": "INFORMATIONAL: cannot be a required repair. FOLLOW_UP (optional pointer).",
  "prevalence": "N/A", "origin": "INTRODUCED", "intentionality": "UNKNOWN", "disclosure": "N/A (no adverse consequence)", "repair": "R-18",
  "round6": "Raised by the blind pass."},
 {"id": "F-36", "origin_id": "W-F-1", "raised_by": "watson", "round_raised": 6,
  "mechanism": "'If you are resumed while your wait is still open' (L138-L139) does not say how the worker learns whether its wait is open; one read of the head's checks or reviews is implied, not stated, next to a sentence that forbids re-querying check status on a schedule.",
  "severity": "LOW", "status": "HYPOTHESIS", "basis": ["SOURCE"], "disposition": "FOLLOW_UP",
  "sources": [S(SK, 120, 121), S(SK, 138, 139), "evidence/watson/WATSON_FIRST.md (W-F-1)"],
  "impact": "A careless worker carries on without checking, or a cautious one hesitates over whether one read is polling. Watson judges the intended reading the likely one.",
  "severity_rationale": "LOW: the coordinator's own condition is the first guard; the solo paragraph already models a single read per event.",
  "decision_relevance": "No criterion names the means; agent behaviour is a hypothesis. FOLLOW_UP.",
  "prevalence": "UNKNOWN", "origin": "INTRODUCED", "intentionality": "NO", "disclosure": "UNDISCLOSED", "repair": "R-15", "round6": "Raised by Watson's first deposition."},
 {"id": "F-37", "origin_id": "W-F-2; M-A-6", "raised_by": "watson", "round_raised": 6,
  "mechanism": "The resume condition has branches for 'a wait on CI' and 'a wait on the review bot' only; a handoff that waits on both (a fix pushed after undrafting reruns CI while the bot may review again) is not covered, and no text says whether a new head opens a new bot window.",
  "severity": "LOW", "status": "CONFIRMED", "basis": ["SOURCE", "INFERENCE"], "disposition": "FOLLOW_UP",
  "sources": [S(SK, 125, 139), S(SK, 157), "evidence/watson/WATSON_FIRST.md (W-F-2)", "evidence/blind_pass/BLIND_PASS.md (M-A-6, M-A-7)"],
  "impact": "A coordinator resumes when one condition holds -> the worker finds the other still open, reposts and exits -> one extra comment and one extra agent start; converges (blind pass M-A-6).",
  "severity_rationale": "LOW: self-correcting through the repost rule at the cost of one round.",
  "decision_relevance": "Criterion 9 names the two branches, which are present. Not a criterion violation; the cost is bounded. FOLLOW_UP.",
  "prevalence": "UNKNOWN", "origin": "INTRODUCED", "intentionality": "NO", "disclosure": "UNDISCLOSED", "repair": "R-16",
  "round6": "Raised by Watson; the blind pass reached the same case separately (M-A-6) and traced it to convergence. Two contexts, one source."},
 {"id": "F-38", "origin_id": "W-F-3", "raised_by": "watson", "round_raised": 6,
  "mechanism": "The repost rule speaks to 'you' being resumed; L129-L130 also lets the coordinator start 'a fresh agent from its ledger', which the rule does not name.",
  "severity": "LOW", "status": "HYPOTHESIS", "basis": ["SOURCE"], "disposition": "FOLLOW_UP",
  "sources": [S(SK, 129, 130), S(SK, 138, 139), "evidence/watson/WATSON_FIRST.md (W-F-3)"],
  "impact": "A fresh agent decides the rule is not its own and waits; the no-polling rule (L120) still forbids waiting by polling.",
  "severity_rationale": "LOW: the general no-polling rule still binds; Watson rates LOW/INFORMATIONAL.",
  "decision_relevance": "No criterion violated; agent behaviour is a hypothesis. FOLLOW_UP.",
  "prevalence": "UNKNOWN", "origin": "INTRODUCED", "intentionality": "NO", "disclosure": "UNDISCLOSED", "repair": "R-15", "round6": "Raised by Watson's first deposition."},
]
for f in new: F[f["id"]] = f
for fid, upd in ext.get("finding_updates", {}).items(): F[fid].update(upd)
findings = [F[k] for k in sorted(F, key=lambda x: int(x[2:]))]
notes = copy.deepcopy(prior["notes"])
for r in notes["repairs"]:
    if r["id"] == "R-13":
        r["round6"] = ("F-30 part (with CodeRabbit's extension) integrated at 614ed9f with test_resume_matches_what_the_handoff_waits_for; RED at 742e8ab, GREEN at "
            "head. The F-28 and F-29 parts remain PROPOSED follow-ups.")
    if r["id"] == "R-14":
        r["round6"] = "Integrated at 614ed9f (comment variant); verified by the blind pass (H-C-14). No active obligation."
notes["repairs"] += ext.get("repairs", [
  {"id": "R-15", "findings": ["F-32", "F-36", "F-38"], "type": "TEST", "scope": "FOLLOW_UP", "disposition": "FOLLOW_UP", "validation": "PROPOSED",
   "edit": "Extend the asserted phrase to '...repost the handoff and exit without waiting.'; optionally say the worker reads the head's checks or reviews once to learn whether its wait is open, and name a fresh agent started from the ledger.",
   "acceptance": "The three fo-mutants fail; fresh reader check of the sentence."},
  {"id": "R-16", "findings": ["F-33", "F-37"], "type": "DOC", "scope": "FOLLOW_UP", "disposition": "FOLLOW_UP", "validation": "PROPOSED",
   "edit": "Bound the coordinated wait as a whole: a reposted handoff for the same head keeps the first handoff's bound (or a second repost for the same head reports to the user); say how a handoff waiting on both CI and the bot is resumed.",
   "acceptance": "Phrase assertion calibrated by a mutant that removes the sentence."},
  {"id": "R-17", "findings": ["F-34"], "type": "DOC", "scope": "FOLLOW_UP", "disposition": "INVESTIGATE", "validation": "PROPOSED",
   "edit": "Establish what `gh pr checks` prints and returns for a head with no check suites; if the trigger holds, require that at least one check has registered, or that the repository has no CI (and say so).",
   "acceptance": "Observed gh behaviour recorded; phrase assertion if text changes."},
  {"id": "R-18", "findings": ["F-35"], "type": "DOC", "scope": "FOLLOW_UP", "disposition": "FOLLOW_UP", "validation": "PROPOSED",
   "edit": "Add a pointer from 'Coordinator rules' to the handoff duties in 'Review and merge gate'.", "acceptance": "Optional."}])
notes.update(ext.get("notes", {}))
notes.update({
  "tier": ("focused. The delta changes operative skill text on the coordinator handoff path (round 4 examined it at standard tier) plus one test and one comment; "
      "it changes no security-control text (the T03 acceptance rule at L130-L132 is untouched), persistence, migration or compatibility. Focused is the ordinary "
      "delta tier; triage was not chosen because the change alters agent-facing instructions where reader comprehension matters (RU-20)."),
  "blind_pass": ("Performed: one fresh context, combined Holmes and Moriarty briefs (packets/blind-holmes.md, packets/blind-moriarty.md, both with the stateful "
      "review reference), given the pinned head 614ed9f, #387, the gh help and the repository instructions; told not to read prior cases, the evidence branch or PR "
      "threads; reports compliance. Exposure: commit subjects and two test comments name F-14 and a CodeRabbit comment. It served as this round's Holmes and "
      "Moriarty inquiries and replaced the finding-aware reassessment; the front office checked prior findings anew and replayed round 4's mutants as regression checks (RU-21)."),
  "watson": ("First deposition in its own fresh context, blind to prior findings (frozen, evidence/watson/WATSON_FIRST.md). Recall in the same context (continuation) "
      "with the frozen deposition, the blind-pass testimony and the provisional findings (evidence/watson/WATSON_REPAIRS.md)."),
  "disclosure": hdr["separation"],
  "round_budget": "Round 6 > budget 2; continued because no CRITICAL or HIGH finding is open (RU-19).",
  "coverage_limits": [
    "No live run of gh event listen or gh pr checks; contracts judged from the gh 2.106.0 help text. F-34's trigger is unobserved.",
    "Coordinator listener implementation out of scope (#387).",
    "Rust, compiler and CLI behaviour not examined (unchanged by this PR).",
    "Delta basis: skill text outside L133-L139 not re-examined finding-aware this round (unchanged since round 4's standard-tier examination); the blind pass and Watson read the whole section.",
    "Blind pass and Watson isolation by instruction; both knew the change's purpose from commit subjects and a test comment.",
    "Blind pass is one context doing two roles: not independent witnesses.",
    "No formal GitHub review (author account is the only account).",
    "PR body not re-audited line by line (F-8); the Changelog check passed at the head.",
  ],
})
notes.pop("decision_statement", None)
notes.update(ext.get("final_notes", {}))
rulings = copy.deepcopy(prior["rulings"]) + [
  {"id": "RU-19", "subject": "Round budget", "ruling": ("Round 6 exceeds the default round budget of 2. Read round 5's case record (case5/case.json, decision READY at "
      "ac6adea, findings F-1..F-31): open findings are MODERATE, LOW and INFORMATIONAL; no CRITICAL or HIGH finding is open and none was ever raised in this series. "
      "The round continues on that basis, not on a user authorization.")},
  {"id": "RU-20", "subject": "Basis and tier", "ruling": ("DELTA_ANCESTOR from ac6adea to 614ed9f (git merge-base --is-ancestor exits 0; base main unchanged at "
      "1aba47f; merge base 1aba47f). The delta is two commits by the commissioning session: 742e8ab (red test) and 614ed9f (skill L136-L139, test comment). "
      "Tier focused (notes.tier). Every prior finding not WITHDRAWN is checked anew (round6 notes).")},
  {"id": "RU-21", "subject": "Fresh blind code pass", "ruling": ("Applies: 614ed9f is a material revision written by the commissioning session in response to "
      "findings and a bot review, and examined so far only by finding-aware parties. Performed by a fresh combined Holmes/Moriarty context; it found no defect "
      "that violates a criterion; findings F-32..F-35 registered.")},
  {"id": "RU-22", "subject": "Adjudication of round-6 testimony", "ruling": ("H-F-1 -> F-32 (LOW CONFIRMED FOLLOW_UP: every word of criterion 9's rule is "
      "asserted; survivors add words after it). M-F-1 -> F-33 (MODERATE HYPOTHESIS FOLLOW_UP; W-O-1 corroborates from the same source). M-F-2 -> F-34 (LOW, "
      "lowered from the blind pass's MODERATE because the merge gate re-reads CI; HYPOTHESIS; FOLLOW_UP). H-F-2 -> F-35 (INFORMATIONAL). W-F-1 -> F-36, "
      "W-F-2 with M-A-6 -> F-37, W-F-3 -> F-38 (LOW FOLLOW_UP). No finding is CRITICAL or HIGH; none meets the adverse-consequence rule for a required repair; "
      "existing follow-ups stay batched.")},
]
rulings += ext.get("rulings", [])
for r in rulings:
    if r["id"] == "RU-22": r["ruling"] = r["ruling"].replace("survivors add words after it", "survivors add words after it [superseded by RU-22a]")
probe = copy.deepcopy(prior["probe_triage"]) + ext.get("probes", [
  {"id": "P-15", "origin": "Blind-pass mutants.py (6 killed, 3 survived) and front-office fo-mutants (3 survived)", "disposition": "ARCHIVE",
   "rationale": "Regression evidence; the survivors inform R-15 (FOLLOW_UP)."},
  {"id": "P-16", "origin": "Round-6 replay of round 4's 55 mutants at 614ed9f (replay/)", "disposition": "ARCHIVE", "rationale": "Regression evidence for F-25/F-26."}])
cov = copy.deepcopy(prior["coverage_matrix"])
for r in cov:
    r["round6"] = "Re-examined by the blind pass (BLIND_PASS.md Table 5) for the changed sentences; outcome as recorded below."
    if r["row"] == "Polling or retry loops":
        r["outcome"] = "F-14 repaired; F-30 repaired at 614ed9f; residual readings F-19, F-21, F-33 (no aggregate coordinated bound, hypothesis), F-34 (vacuous completion, hypothesis); FOLLOW_UP"
    if r["row"] == "Repository conventions":
        r["outcome"] = ("Golden green at 614ed9f (47 tests, 3.9.6 and 3.13; discover 187 OK, 1 skipped). RED at 742e8ab (4 assertion failures). 55/55 round-4 mutants "
            "fail; 6 new-text mutants killed; 3 resumed-worker survivors (F-32, FOLLOW_UP).")
errata = copy.deepcopy(prior["errata"]) + ext.get("errata", [])
case = {"header": hdr, "findings": findings, "errata": errata, "rulings": rulings, "path_to_ready": [], "followups": [],
        "probe_triage": probe, "coverage_matrix": cov, "decision": ext.get("decision", "READY"), "notes": notes}
json.dump(case, open("case.json", "w"), indent=1, ensure_ascii=False); print("ok", len(findings))
