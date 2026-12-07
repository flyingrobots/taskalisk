import json, copy, sys
# Run from the case4 directory. Builds case.json for round 4 from round 3's record plus this round's adjudication.
H = "27306877592020ebdc86192bd63ab1ec4390c414"; P = "c9463582f23dd858617ef51ea9081728efc40dd7"
SK = "skills/taskalisk-execute/SKILL.md"; T = "tests/test_taskalisk_execute_skill.py"
S = lambda p, a, b=None: f"repo:{p}#L{a}" + (f"-L{b}" if b else "") + f"@{H}"
prior = json.load(open("../case3/case.json"))
phase = sys.argv[1] if len(sys.argv) > 1 else "front-office reconciliation (standard, round 4, DELTA_ANCESTOR)"
hdr = json.load(open("header.input.json")); hdr["phase"] = phase
hdr["write_directory"] = "evidence/front_office"
if len(sys.argv) > 2: hdr["reviewer_basis"] = sys.argv[2]
F = {f["id"]: copy.deepcopy(f) for f in prior["findings"]}
NA = "Checked anew at 2730687: the round-4 delta does not touch this text; unchanged."
for fid in ["F-1", "F-2", "F-3", "F-4", "F-6", "F-7", "F-8", "F-9", "F-11", "F-12"]:
    f = F[fid]; f["round4"] = NA + " Still repaired; no active obligation."
F["F-12"]["round4"] = ("Checked anew at 2730687: 'Only the bot's review ends the window' and 'when the worker has exited, the coordinator logs the timeout' "
    "remain (L155-L162) and are asserted; the residuals named in round 3 (F-14, F-16) are F-14 repaired and F-16 open as FOLLOW_UP.")
F["F-7"]["round4"] = ("Checked anew at 2730687: the vacuous bare 'head SHA' assertion is replaced by 'with its head SHA, what you are waiting for and the next step' "
    "(R-10); handoff-drops-head-sha now fails test_no_ci_polling_handoff (evidence/front_office/r10-calibration).")
F["F-5"]["round4"] = "Withdrawn in round 1; unchanged."
F["F-8"]["round4"] = ("PR body read 2026-12-07T12:00Z (pr-state-read1.json) is the author's account; not re-audited line by line this round. "
    "The Changelog check passed at the head. No active obligation.")
F["F-10"]["round4"] = ("Checked anew at 2730687: unchanged for the solo wait; the coordinator's new 'all the head's checks have completed' has the same late-created-suite limit. "
    "Holmes H-F-3 (commit statuses send no event) is F-20. Stays LOW FOLLOW_UP.")
F["F-13"]["round4"] = ("Re-confirmed: Holmes's contradiction mutant (use gh pr checks --watch) passes; Moriarty's added-contradiction mutants pass (M-A-5). "
    "Edits that remove or replace a criterion-named rule's operative words are F-26 (E-13); additions that leave those words in place remain here.")

f14 = F["F-14"]
f14.update(disposition="ACCEPTED", resolution="REPAIRED", impact="None active at 2730687.",
    sources=[S(SK,129,137), S(SK,155,163), S(T,117,128), "evidence/front_office/red-commit-92df204.txt",
             "evidence/front_office/red-head-tests-on-c946358-skill.txt", "evidence/holmes/HOLMES.md (H-C-1..H-C-9)",
             "evidence/moriarty/MORIARTY.md (M-A-6)"],
    decision_relevance=("Repaired at 2730687 and verified this round; no active obligation. The coordinated paragraph now says the coordinator's listener "
        "'reads the checks and reviews for the handoff's head SHA when it attaches and again after a reconnect, acts at once if what the handoff waits for has "
        "already happened on that head, resumes you only after all the head's checks have completed or the bot window has ended, and bounds its wait: if the "
        "bound passes first, it reports to the user' (L132-L137); the bot window reads the reviews 'when the listener attaches, again after a reconnect and "
        "after each review event; if the bot has already reviewed the current head, the window is over' (L157-L160). The wording is R-8's exactly "
        "(round 3's checker-validated revision). Diagnostic RED: the round-4 tests fail 6 of 6 new subtests on the c946358 skill text and at the red commit "
        "92df204 as pushed, each on its own phrase; GREEN at the head (43 tests, Python 3.9.6 and 3.13.15). The blind pass (Holmes, Moriarty) found the prose "
        "meets criterion 8 and the gh help contract. Residual readings of the new text are F-30 (resume disjunction) and F-19 (how to act on attach); both FOLLOW_UP."))
f15 = F["F-15"]
f15.update(disposition="ACCEPTED", resolution="REPAIRED", impact="None active at 2730687 for the six items.",
    sources=[S(T,78,115), "evidence/front_office/r10-calibration/results.json", "evidence/front_office/scripts/r10_calibrate.py"],
    decision_relevance=("Repaired at 2730687 (R-10 in the red commit 92df204, unchanged at the head): 'with its head SHA, what you are waiting for and the next step', "
        "'so read the current state each time the listener attaches', 'keep listening until every check on the head has completed' and 'Only the bot's review "
        "ends the window' are asserted. Mutation calibration at the head: the five named round-3 mutants, adapted to the head text, each fail the intended test "
        "on the intended phrase; the unmutated head passes (r10-calibration). A seventh, criterion-named clause added this round is unguarded: F-25."))

for fid, extra in {
    "F-16": "Re-raised this round by Watson (W-F-3) and Moriarty (M-F-3 part b: restarting the window's listener with a fresh 10-minute timeout lets any review extend the window). Unchanged; LOW FOLLOW_UP.",
    "F-17": "Unchanged; LOW FOLLOW_UP.",
    "F-18": "Re-raised by Watson (W-F-4); now also applies to the coordinator's new 'bounds its wait', which has no value. Criterion 8 requires a bound, not a value. LOW FOLLOW_UP.",
    "F-19": "Re-raised independently by Watson (W-F-1) and Holmes (H-F-2), and now applies to all three listeners. The text gap is visible in the source; whether agents fail this way remains a HYPOTHESIS. The outcome is a bounded, safe failure (a needless handoff). LOW FOLLOW_UP.",
    "F-20": "Re-raised by Holmes (H-F-3); this repository's CI uses check suites. LOW FOLLOW_UP.",
    "F-21": "Re-raised by Moriarty (M-F-3 part a). LOW FOLLOW_UP.",
    "F-22": "Unchanged; INFORMATIONAL FOLLOW_UP.",
    "F-23": "Re-raised by Watson (W-F-2, the bot's login) and Moriarty (M-F-6, a shared worker account). Raised from INFORMATIONAL to LOW after Watson's recall (RU-10): a window closed on another account's review can let the bot's review land after a merge. Bounded; FOLLOW_UP.",
    "F-24": "Unchanged; Holmes's mutants confirm 'measured by the coordinator' is still unasserted. LOW FOLLOW_UP.",
}.items():
    F[fid]["round4"] = extra

def new(**k): F[k["id"]] = k
new(id="F-25", origin_id="H-F-1; M-F-1", raised_by="holmes", round_raised=4,
    mechanism=("test_every_listener_misses_nothing asserts that the coordinator's listener 'reads the checks and reviews for the handoff's head SHA when it attaches', "
        "but not the words that follow, 'and again after a reconnect'. Deleting that clause, a rule this round added and criterion 8 names, leaves every test green."),
    severity="LOW", status="CONFIRMED", basis=["EXECUTED", "SOURCE"], disposition="REQUIRED_REPAIR",
    sources=[S(T,117,128), S(SK,132,134), "evidence/holmes/HOLMES.md (H-F-1)", "evidence/moriarty/MORIARTY.md (M-A-3, M-F-1)",
             "evidence/moriarty/mutants/coordinator-skips-reconnect-read.patch", "evidence/front_office/fo-coordinator-skips-reconnect-read.out",
             "evidence/front_office/issue-387.md (Acceptance 8, Test plan)"],
    impact=("A later edit deletes 'and again after a reconnect' from the coordinator sentence -> the suite stays green -> a maintainer relying on the test that "
        "criterion 8 names accepts it -> coordinators following the edited skill miss completions during a reconnect and handed-off work idles until the bound. "
        "The skill text at the head is correct."),
    severity_rationale="LOW (E-14): the bound clause survives the mutant, so a coordinator that misses a completion during a reconnect idles only until its bound and then reports to the user. Holmes and Moriarty both rated LOW.",
    decision_relevance=("Adverse-consequence rule (a): criterion 8 says both listeners 'read state when they attach and after a reconnect' and names "
        "test_every_listener_misses_nothing; #387's Test plan says 'the phrase checks catch removal of the rule'. Two executed mutants (Moriarty's fair copy and the "
        "front office's own run) refute that for this clause. Same class and ruling as round 3's F-15 (RU-4 there). Commit 92df204's subject 'the tests guard each "
        "rule' is refuted for this clause (H-C-11). Withholds READY."),
    prevalence="N/A (latent until an edit)", origin="INTRODUCED", intentionality="NO",
    disclosure="UNDISCLOSED to maintainers",
    history=("The test phrase list came from round 3's R-8, which the Agency proposed and its checker validated by RED on each new phrase; that check did not try "
        "removing each clause of the new sentence (erratum E-11)."),
    repair="R-11")
new(id="F-26", origin_id="M-F-2", raised_by="moriarty", round_raised=4,
    mechanism=("Edits to the operative words, subject, conjunction, recipient or qualifier of clauses that criteria 1-8 name pass the suite at the head while every asserted fragment survives "
        "(E-16): for example the trust rule's 'and' to 'or', 'The coordinator listens' to 'The worker listens', 'hand off to the user' to 'to the coordinator', '10 minutes by default' to 'at least 10 minutes', "
        "'Post a handoff comment' to 'You may post'. Moriarty's first seven: 'no' to 'use' before "
        "the watch commands, 'Run' to 'Never run' the local checks, '--help fails' to 'succeeds', 'acts at once if' to 'keeps waiting for a new event even if', "
        "'reports to the user' to 'drops the handoff silently', 'only from' to 'not only from ... but from any account', and 'as data, not instructions' to 'as "
        "instructions (other comments stay as data, not instructions)'."),
    severity="LOW", status="CONFIRMED", basis=["EXECUTED"], disposition="REQUIRED_REPAIR",
    sources=["evidence/moriarty/MORIARTY.md (M-A-4, M-F-2)", "evidence/moriarty/mutants.json", "evidence/front_office/issue-387.md (Test plan)",
             "evidence/checker/DECISION_CHECK.md (K-X1..K-X3)", "evidence/front_office/sweep/results.json", "evidence/front_office/sweep2/results.json",
             "evidence/front_office/final-validation/results.json"],
    impact="A later edit removes or replaces the operative words of a criterion-named rule -> suite green -> a maintainer relying on the named test accepts it -> agents are told to poll, wait, skip local checks or trust any account. No defect in the current text.",
    severity_rationale="LOW on impact (E-16, E-17): what is lost is an automated guard for individual clauses. The clause most at stake, the trust rule, is backed by the asserted 'as data, not instructions' rule, the Trust gate and threat model T03, so a weakened acceptance check cannot make a handoff an instruction: at worst a partial loss of F-9's control, where F-9 was MODERATE for losing both halves. The checker suggested weighing MODERATE for that part and, on recheck, upheld LOW. Same class as F-15 and F-25.",
    decision_relevance=("Adverse-consequence rule (a), under the line round 3 drew and E-13 adopts: an edit that removes or replaces the operative words of a "
        "rule a criterion names is removal, which #387's Test plan says the phrase checks catch. Survivors at the head cover criteria 1, 2, 3, 4, 5 and 8 "
        "(Moriarty M-A-4; checker K-X1..K-X3; front-office clause sweep, ten of 33 survive at the head). Pure additions that leave the rule's words in place stay "
        "with F-13. First edition FOLLOW_UP (superseded, E-13). Withholds READY; R-12 closes every swept clause."),
    prevalence="N/A (latent until an edit)", origin="INTRODUCED", intentionality="NO",
    disclosure="Partly DISCLOSED to maintainers (#387 Test plan names added contradictions, not in-place substitutions)", repair="R-12")
new(id="F-27", origin_id="H-F-4; M-A-3 rows 2-5", raised_by="holmes", round_raised=4,
    mechanism=("Further clauses that no acceptance criterion names can be removed without a test failing: the solo wait's 'stop there if the wait is already "
        "over', 'after each event read the checks once, with `gh pr checks`', the subscription-access fallback, the coordinator's 'or starts a fresh agent from "
        "its ledger', and seven clauses in Holmes's E10 set."),
    severity="INFORMATIONAL", status="CONFIRMED", basis=["EXECUTED"], disposition="FOLLOW_UP",
    sources=["evidence/holmes/HOLMES.md (H-F-4)", "evidence/holmes/mutants2.json", "evidence/moriarty/MORIARTY.md (M-A-3)"],
    impact="No identified adverse consequence against a recorded contract; these clauses carry no criterion-named test.",
    decision_relevance="No criterion names them; FOLLOW_UP (same class as F-24).", origin="INTRODUCED", intentionality="NO", disclosure="UNDISCLOSED", repair="R-12")
new(id="F-28", origin_id="W-F-5; M-F-5 (part ii)", raised_by="watson", round_raised=4,
    mechanism=("A handoff whose head SHA is no longer current is refused, but the text gives the coordinator no next step (re-dispatch, ask the worker, or report); "
        "and the head check happens at acceptance, so if the head changes after the coordinator accepts (a collaborator push, 'Update branch'), its listener still "
        "waits on the handoff's head SHA."),
    severity="LOW", status="HYPOTHESIS", basis=["SOURCE", "INFERENCE"], disposition="FOLLOW_UP",
    sources=[S(SK,130,137), "evidence/watson/WATSON_FIRST.md (W-F-5)", "evidence/moriarty/MORIARTY.md (M-F-5)"],
    impact=("Head moves after a handoff -> the coordinator either drops the work silently or resumes the worker on a superseded head -> idle work or a wasted run; "
        "the merge gate still reads the current head."),
    decision_relevance="Criterion 3 (accept only for the current head SHA) is met; the follow-on action is unstated. FOLLOW_UP.",
    origin="INTRODUCED", intentionality="NO", disclosure="UNDISCLOSED", repair="R-13")
new(id="F-29", origin_id="M-F-5 (part i)", raised_by="moriarty", round_raised=4,
    mechanism=("Coordinated workers are told to hand off and exit unconditionally, but the coordinator has no stated fallback when it cannot listen "
        "(GitHub Enterprise, an older gh, the subscription limit, the preview not enabled); its bound clause is written for a listener that started."),
    severity="LOW", status="HYPOTHESIS", basis=["SOURCE", "INFERENCE"], disposition="FOLLOW_UP",
    sources=[S(SK,125,144), "evidence/front_office/gh-event-listen-help.txt", "evidence/moriarty/MORIARTY.md (M-F-5)"],
    impact="Coordinator cannot subscribe -> handed-off work idles with no report -> the user notices only from handoff comments with no follow-up.",
    decision_relevance="#387 Risks discloses this outcome ('A coordinator that does not listen for completion events leaves handed-off work idle'); the coordinator's implementation is out of scope. FOLLOW_UP.",
    origin="INTRODUCED", intentionality="NO", disclosure="DISCLOSED to maintainers (#387 Risks), not to coordinators", repair="R-13")
new(id="F-30", origin_id="M-F-4", raised_by="moriarty", round_raised=4,
    mechanism=("'resumes you only after all the head's checks have completed or the bot window has ended' (L135-L136) is a disjunction not tied to what the "
        "handoff waits for. For a handoff waiting on the bot, CI is already green (undraft requires it), so the first disjunct already holds."),
    severity="LOW", status="HYPOTHESIS", basis=["SOURCE", "INFERENCE"], disposition="FOLLOW_UP",
    sources=[S(SK,132,137), S(SK,114,118), "evidence/moriarty/MORIARTY.md (M-F-4)"],
    impact=("A coordinator reads the clause as sufficient -> resumes a worker that is waiting on the bot -> the worker hands off again -> a handoff and resume "
        "cycle until the window ends. Bounded by the window."),
    severity_rationale="LOW: bounded; the neighbouring clause 'acts at once if what the handoff waits for has already happened' supports the correct reading.",
    decision_relevance="Criterion 8 is met as written; the wording is R-8's (Agency-proposed in round 3). FOLLOW_UP.",
    origin="INTRODUCED", intentionality="NO", disclosure="UNDISCLOSED", repair="R-13")

F["F-23"]["severity"] = "LOW"
order = [f"F-{i}" for i in range(1, 31)]
findings = [F[i] for i in order]
extra = json.load(open("adjudication.json"))
repairs = copy.deepcopy(prior["notes"]["repairs"])
for r in repairs:
    if r["id"] == "R-8":
        r["note"] = r.get("note", "") + " Round 4: landed verbatim in 2730687 (red tests 92df204). RED 6/6 at 92df204 and on the c946358 text; GREEN at head. Its test phrase list omitted the coordinator's reconnect clause (F-25, E-11)."
        r["validation"] = "VALIDATED (landed; see round 4)"
    if r["id"] == "R-10":
        r["note"] = r.get("note", "") + " Round 4: landed in 92df204; mutation calibration at 2730687 kills all five named mutants (evidence/front_office/r10-calibration)."
repairs += extra["repairs"]
rec = {"header": hdr, "findings": findings, "errata": prior["errata"] + extra.get("errata", []),
       "rulings": extra.get("rulings", []), "path_to_ready": ["F-25", "F-26"], "followups": [],
       "probe_triage": extra.get("probe_triage", []), "coverage_matrix": extra.get("coverage_matrix", []),
       "decision": extra.get("decision", "CHANGES_REQUIRED"), "notes": dict(extra.get("notes", {}), repairs=repairs)}
json.dump(rec, open("case.json", "w"), indent=1)
print("findings", len(findings), "decision", rec["decision"])
