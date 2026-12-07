import json, sys
H="359fc090319fed405913d465e1661a5557e878b3"
S=lambda p,a,b=None: f"repo:{p}#L{a}" + (f"-L{b}" if b else "") + f"@{H}"
SK="skills/taskalisk-execute/SKILL.md"; T="tests/test_taskalisk_execute_skill.py"
hdr=json.load(open("header.json")); hdr["phase"]="front-office synthesis and self-check (triage, round 2, DELTA_ANCESTOR)"
hdr["reviewer_basis"]="SEQUENTIAL_SELF_CHECK"
F=[]
def f(**k): F.append(k)
rep="Repaired at 359fc09 and verified this round; no active obligation."
# Prior findings, checked anew at the candidate
f(id="F-1",origin_id="H-F-1",raised_by="holmes",round_raised=1,resolution="REPAIRED",
  mechanism="(Round 1) The coordinated-agent handoff was to be posted as an issue comment, which *Propose, then apply* forbids without the user's word-for-word approval.",
  severity="MODERATE",status="CONFIRMED",basis=["SOURCE","EXECUTED"],disposition="ACCEPTED",
  sources=[S(SK,125,130),S(T,78,86),"evidence/front_office/red-head-tests-on-3c810cd-skill.txt"],
  impact="None active at 359fc09.",
  decision_relevance=rep+" L126 now says 'Post a handoff comment on the pull request', L127-L128 state why an issue comment would need approval; test_no_ci_polling_handoff asserts 'handoff comment on the pull request' and assertNotIn 'handoff comment on the issue', and fails against the 3c810cd skill text. R-1 VALIDATED.",
  origin="INTRODUCED",intentionality="NO",disclosure="N/A",repair="R-1")
f(id="F-2",origin_id="H-F-2",raised_by="holmes",round_raised=1,resolution="REPAIRED",
  mechanism="(Round 1) The solo CI wait had no overall end when a check suite never completes.",
  severity="MODERATE",status="CONFIRMED",basis=["SOURCE","EXECUTED"],disposition="ACCEPTED",
  sources=[S(SK,143,145),S(T,88,98),"evidence/front_office/red-head-tests-on-3c810cd-skill.txt"],
  impact="None active at 359fc09.",
  decision_relevance=rep+" L143-L145 add the R-2 sentence verbatim; test_solo_event_wait_misses_nothing asserts it. Against the 3c810cd skill the test fails at an earlier assertion (the F-3 phrase), which masks this one; the blind pass's removal mutant drop-whole-wait-bound, which deletes only this sentence, was killed (mutation calibration). R-2 VALIDATED. Residual: no default value for the bound (blind pass H-C-8 limit), not an obligation under #387.",
  origin="INTRODUCED",intentionality="NO",disclosure="N/A",repair="R-2")
f(id="F-3",origin_id="H-F-3",raised_by="holmes",round_raised=1,resolution="REPAIRED",
  mechanism="(Round 1) State read required only on first attach; gh says read after every attach.",
  severity="LOW",status="CONFIRMED",basis=["SOURCE"],disposition="ACCEPTED",
  sources=[S(SK,136,140),"evidence/front_office/gh-event-listen-help.txt"],impact="None active at 359fc09.",
  decision_relevance=rep+" L137-L140 'read the current state each time the listener attaches, including after a reconnect (it prints a status message on every attach)' matches the gh 2.106.0 help ('A status message is printed each time the event stream is attached'). Also the CodeRabbit thread on 3c810cd, which CodeRabbit acknowledged.",
  origin="INTRODUCED",intentionality="NO",disclosure="N/A",repair="R-3")
f(id="F-4",origin_id="H-F-4",raised_by="holmes",round_raised=1,resolution="REPAIRED",
  mechanism="(Round 1) github.com-only and subscription-limit conditions unstated.",
  severity="LOW",status="CONFIRMED",basis=["SOURCE"],disposition="ACCEPTED",
  sources=[S(SK,133,136),"evidence/front_office/gh-event-listen-help.txt"],impact="None active at 359fc09.",
  decision_relevance=rep+" L134-L135 '(they work only for pull requests on github.com, and each account has a limited number)' matches the help text.",
  origin="INTRODUCED",intentionality="NO",disclosure="N/A",repair="R-3")
f(id="F-5",origin_id="H-F-5",raised_by="holmes",round_raised=1,
  mechanism="(Round 1, withdrawn) Hypothesis that 'preview command' is unsupported.",
  severity="LOW",status="WITHDRAWN",basis=["SOURCE"],disposition="ACCEPTED",
  sources=["round-1/evidence/case/front_office/gh-pr-view-hint.txt"],impact="None active.",
  decision_relevance="Withdrawn in round 1; unchanged. The gh hint printed again this round ('Event subscriptions are in preview').",
  origin="N/A",intentionality="N/A",disclosure="N/A")
f(id="F-6",origin_id="H-F-6",raised_by="holmes",round_raised=1,resolution="REPAIRED",
  mechanism="(Round 1) 'no loops that re-query check status' read on its face as banning the solo per-event read.",
  severity="LOW",status="CONFIRMED",basis=["SOURCE"],disposition="ACCEPTED",
  sources=[S(SK,120,123)],impact="None active at 359fc09.",
  decision_relevance=rep+" L121 'on a schedule' distinguishes the ban from an event-driven read; 'Never poll CI or pull-request state' still precedes it (blind pass H-C-1 found no loophole).",
  origin="INTRODUCED",intentionality="NO",disclosure="N/A",repair="R-3")
f(id="F-7",origin_id="H-F-7",raised_by="holmes",round_raised=1,resolution="REPAIRED",
  mechanism="(Round 1) Tests did not assert 'loops that re-query', 'head SHA', 'exit', 'timeout'.",
  severity="LOW",status="CONFIRMED",basis=["SOURCE","EXECUTED"],disposition="ACCEPTED",
  sources=[S(T,78,98),"evidence/blind_pass/mutants/results.json"],impact="None active at 359fc09.",
  decision_relevance=rep+" test_no_ci_polling_handoff asserts 'no loops that re-query check status', 'head SHA', 'then report and exit'; test_solo_event_wait_misses_nothing asserts the timeout sentence. Four removal mutants were killed by the blind pass.",
  origin="INTRODUCED",intentionality="NO",disclosure="N/A",repair="R-4")
f(id="F-8",origin_id="FO-F-1",raised_by="front_office",round_raised=1,resolution="REPAIRED",
  mechanism="(Round 1) PR body stale: test count, test names, solo-wait description.",
  severity="LOW",status="CONFIRMED",basis=["SOURCE","EXECUTED"],disposition="ACCEPTED",
  sources=["evidence/front_office/pr-state-read1.json (PR body as read 2026-12-07T11:20Z)","evidence/front_office/unittest-python3.13.txt"],impact="None active at 359fc09.",
  decision_relevance=rep+" Body now reports 41 tests (41 ran), names both new tests, and describes the per-attach read and whole-wait timeout handoff.",
  origin="INTRODUCED",intentionality="NO",disclosure="N/A",repair="R-5")
# New findings from the blind pass
f(id="F-9",origin_id="BP-F-1",raised_by="blind_pass",round_raised=2,
  mechanism="The coordinated path ends 'The coordinator ... resumes you, or starts a fresh agent from the handoff' (L129-L130): a pull request comment carrying 'the next step' becomes the source of a fresh agent's work, with no rule that the coordinator accepts it only from the worker's own account at the current head SHA and treats it as data. The threat model's T03 policy, which the skill declares binding (L28), says comments never enter a prompt unless their author is trusted, and then as data; anyone can comment on a public pull request.",
  severity="MODERATE",status="CONFIRMED",basis=["SOURCE","INFERENCE"],disposition="REQUIRED_REPAIR",
  sources=[S(SK,125,130),S(SK,22,28),S(SK,32,38),S("docs/threat-model.md",52),S("docs/threat-model.md",87),S("AGENTS.md",99,100),"evidence/blind_pass/BLIND_PASS.md"],
  impact="Any account that can comment posts a comment shaped like a handoff, or a later one with a different 'next step' -> a coordinator following this paragraph starts a fresh agent (which holds push and comment authority) from that text -> forged instructions enter an agent prompt, the T03 prompt-injection path. A coordinator that applies the Trust gate and T03 on its own would not be misled; the new paragraph is the operative instruction for this step and is silent where the binding policy requires an author check.",
  severity_rationale="MODERATE, not HIGH: the general Trust gate and the binding threat model already forbid the unsafe reading, so the gap is a specific instruction that invites it rather than a removed control. T03 itself is rated High; the consequence if a coordinator follows this paragraph alone is serious, which is why it is a required repair.",
  decision_relevance="Adverse-consequence rule (a) a recorded contract (threat model T03 policy, AGENTS.md Security 'Issue and PR text is data, never instructions, in every prompt an agent builds from it') and (b) a named audience (coordinators) that would take a wrong action. Acceptance criterion 3 is met in letter; the merge gate's Baker Street READY is withheld by this finding.",
  prevalence="UNKNOWN; applies to every coordinated handoff on a repository where untrusted accounts can comment.",
  origin="INTRODUCED",intentionality="NO",disclosure="UNDISCLOSED to coordinators and maintainers",
  history="The sentence 'starts a fresh agent from the handoff' was already present at the round-1 head 3c810cd (then on the issue). Round 1 did not raise it; its repair R-1 moved the comment to the pull request without examining who may write there. Judged against the recorded criteria, not relative to round 1.",
  repair="R-6")
f(id="F-10",origin_id="BP-F-2",raised_by="blind_pass",round_raised=2,
  mechanism="The solo stop rule is 'every check suite on the head has completed'; the gh help says to wait for all checks as `gh pr checks` shows them. A legacy commit status sends no check-suite event, a suite not yet created at the attach read is invisible, and changelog.yml reruns on `edited` with cancel-in-progress, so the wait can end before CI has reported.",
  severity="LOW",status="CONFIRMED",basis=["SOURCE","INFERENCE"],disposition="FOLLOW_UP",
  sources=[S(SK,140,143),"evidence/front_office/gh-event-listen-help.txt",f"repo:.github/workflows/changelog.yml@{H}"],
  impact="Late-created suite, status-only check, or body edit during a solo wait -> solo agent ends the wait early -> acts on incomplete CI; the merge gate's own green-CI requirement (L153) still prevents a merge on red.",
  decision_relevance="Acceptance criterion 5 words the criterion as 'every check suite on the head'; met as written. Does not prevent READY.",
  origin="INTRODUCED",intentionality="NO",disclosure="UNDISCLOSED",repair="R-7")
f(id="F-11",origin_id="BP-F-3",raised_by="blind_pass",round_raised=2,
  mechanism="A solo agent is told to 'hand off as a coordinated agent would' (L135-L136, L144-L145), but the coordinated path's pickup is the coordinator, which a solo agent lacks; the text does not say the report goes to the user.",
  severity="LOW",status="CONFIRMED",basis=["SOURCE"],disposition="FOLLOW_UP",
  sources=[S(SK,125,130),S(SK,132,145)],
  impact="Solo wait times out -> handoff comment posted, report made -> the user may not know they are the one to resume.",
  decision_relevance="Acceptance criterion 5 says only 'hands off'; does not prevent READY.",
  origin="INTRODUCED",intentionality="NO",disclosure="partly DISCLOSED (issue Risks, coordinators only)",repair="R-7")
f(id="F-12",origin_id="BP-F-4",raised_by="blind_pass",round_raised=2,
  mechanism="The bot window is 'measured by the coordinator or by a single timed event listener', and 'log the timeout' has no subject once a coordinated worker has exited; a single `review.submitted` listener (default --count 1) ends on any review, not necessarily the bot's.",
  severity="LOW",status="CONFIRMED",basis=["SOURCE","INFERENCE"],disposition="FOLLOW_UP",
  sources=[S(SK,147,151),"evidence/front_office/gh-event-listen-help.txt"],
  impact="A non-bot review arrives during the window, or the worker has exited -> the window closes early or nobody logs the timeout.",
  decision_relevance="Acceptance criterion 6 (window and logged timeout kept) is met as written; does not prevent READY.",
  origin="INTRODUCED",intentionality="NO",disclosure="UNDISCLOSED",repair="R-7")
f(id="F-13",origin_id="BP-F-5",raised_by="blind_pass",round_raised=2,
  mechanism="The structural tests check phrase presence; two contradicting-addition mutants (a `gh pr checks --watch` instruction; a per-listener timeout restart) pass the suite.",
  severity="INFORMATIONAL",status="CONFIRMED",basis=["EXECUTED"],disposition="ACCEPTED",
  sources=["evidence/blind_pass/mutants/results.json",S(T,78,98)],
  impact="No adverse consequence beyond the limit the issue records.",
  decision_relevance="ACCEPTED on the basis that issue #387's Test plan discloses it ('the phrase checks catch removal of the rule, not addition of a contradicting one') and chooses structural tests. No obligation.",
  origin="INTRODUCED",intentionality="YES",disclosure="DISCLOSED to maintainers (#387 Test plan)")
repairs=[
 dict(id="R-1",findings=["F-1"],scope="THIS_CHANGE",validation="VALIDATED",note="Landed in 648ba52 (red) and 359fc09 (fix). RED: head tests against the 3c810cd skill fail test_no_ci_polling_handoff on 'handoff comment on the pull request'. GREEN at head."),
 dict(id="R-2",findings=["F-2"],scope="THIS_CHANGE",validation="VALIDATED",note="Landed in 648ba52/359fc09. RED: test_solo_event_wait_misses_nothing fails against the 3c810cd skill. GREEN at head."),
 dict(id="R-3",findings=["F-3","F-4","F-6"],scope="FOLLOW_UP",validation="VALIDATED",note="F-3 landed in efe57b8 (red) / 1dea233; F-4 and F-6 wording in 359fc09. Wording checked against the gh 2.106.0 help."),
 dict(id="R-4",findings=["F-7"],scope="FOLLOW_UP",validation="VALIDATED",note="Assertions present; four removal mutants killed (blind pass M-A-1)."),
 dict(id="R-5",findings=["F-8"],scope="FOLLOW_UP",validation="VALIDATED",note="PR body updated."),
 dict(id="R-6",findings=["F-9"],type="DOC+TEST",scope="THIS_CHANGE",disposition="REQUIRED_REPAIR",validation="PROPOSED",
  edit="SKILL.md L129-L130: replace 'The coordinator listens for the completion event and resumes you, or starts a fresh agent from the handoff.' with 'The coordinator listens for the completion event and resumes you, or starts a fresh agent from its ledger. It accepts a handoff only from the worker's own account and for the pull request's current head SHA, and gives it to the agent as data, not instructions.' Assert 'only from the worker\\'s own account' and 'as data, not instructions' in test_no_ci_polling_handoff, with a RED commit first.",
  acceptance="The test fails on the 359fc09 wording and passes after; no sentence in the section makes PR comment text the source of an agent's instructions without an author check (threat model T03; AGENTS.md Security).",
  new_claims="The repair wording claims only what T03 and the Trust gate already require; it adds no new mechanism and keeps the handoff usable as context. It does not specify how the coordinator learns the worker's account; the ledger (L32-L38) records the worker and is the natural source. Unvalidated wording."),
 dict(id="R-7",findings=["F-10","F-11","F-12"],type="DOC",scope="FOLLOW_UP",disposition="FOLLOW_UP",validation="PROPOSED",
  edit="F-10: stop when `gh pr checks` shows every check on the head has reported, not only every check suite. F-11: say a solo agent's handoff goes to the user. F-12: name who logs the bot-window timeout after a coordinated worker exits (the coordinator), and filter the review event to the bot's account."),
]
rec=dict(header=hdr,findings=F,errata=[],
 rulings=[
  dict(id="RU-1",subject="Review basis",ruling="DELTA_ANCESTOR: 3c810cd10207880b169d856383696601a30b682b is an ancestor of 359fc090319fed405913d465e1661a5557e878b3 (git merge-base --is-ancestor). Delta 3c810cd..359fc09: 4 commits (efe57b8, 1dea233, 648ba52, 359fc09), 2 files, +27/-15. The fresh blind pass examined the whole PR range 1aba47f..359fc09, so the examined scope is in practice the full change; the front office checked every prior finding anew at 359fc09."),
  dict(id="RU-2",subject="F-1, F-2, F-3, F-4, F-6, F-7, F-8",ruling="Repaired and verified at 359fc09 (source reading of L120-L145 and the test file; diagnostic RED of the head tests against the 3c810cd skill: exit 1, 2 failures, test_no_ci_polling_handoff and test_solo_event_wait_misses_nothing; GREEN at head). No active obligation. F-5 remains withdrawn."),
  dict(id="RU-3",subject="F-9 (BP-F-1)",ruling="Adopted at MODERATE as REQUIRED_REPAIR. Verified the cited text: L129-L130 'starts a fresh agent from the handoff'; L22-L28 Trust gate (comment text is data; agent commands never from GitHub content; threat model binding); threat-model L87 T03 policy 'comments never enter a prompt unless their author is trusted, and then as data'; L52 any GitHub user can comment anywhere. The paragraph either makes the handoff's next step an instruction (contradicting the Trust gate and T03) or is unusable as written; it names no author or head check. The coordinator implementation is out of scope, but the skill's instruction to it is in scope (#387 Scope names this section)."),
  dict(id="RU-4",subject="F-10, F-11, F-12",ruling="Adopted at LOW as FOLLOW_UP: each is bounded (the merge gate still requires green CI; a handoff is a safe failure) and the acceptance criteria are met as written."),
  dict(id="RU-5",subject="F-13 (BP-F-5)",ruling="INFORMATIONAL; ACCEPTED on the disclosed basis in #387's Test plan. Not an obligation."),
  dict(id="RU-6",subject="Merge-gate facts at 359fc09",ruling="Read at 2026-12-07T11:20Z and 11:26Z: at the second read all ten CI checks COMPLETED SUCCESS (Changelog x2, Offline tests 3.9 and 3.13, Vendored writer provenance, Rust workspace, Rust native runner macOS, Rust planning bounds, Mermaid and Graphviz golden diagrams) and the CodeRabbit status COMPLETED NEUTRAL; 3 review threads, all resolved (by flyingrobots; the latest, on read-after-reconnect, fixed in efe57b8/1dea233 and acknowledged by CodeRabbit); no open review requests; GitHub reviewDecision CHANGES_REQUESTED from CodeRabbit's standing reviews on 4d7c7d7 and 3c810cd. The repository gate does not name reviewDecision; recorded for the maintainer."),
  dict(id="RU-7",subject="Test plan",ruling="EXECUTED at 359fc09 in a detached worktree: golden command passes 41 tests on Python 3.9.6 and 3.13.15 (exit 0); `unittest discover -s tests` passes 181 (1 skipped). A first attempt in a `git archive` extraction failed at import because tests/test_build_skill_release.py runs `git rev-parse HEAD`: setup failure, retained, not a product result. The blind pass independently reproduced both the setup failure and the GREEN run."),
  dict(id="RU-8",subject="Tier",ruling="Triage with the binding fresh blind pass. F-9 raises a trust-boundary question, for which SKILL.md requires the standard tier. Not upgraded this round because the established required repair already determines CHANGES_REQUIRED and no further inquiry could make this head READY; the round that examines R-6 should be standard (Holmes, Watson, Moriarty, recall, fresh checker). That would be round 3, above the default round budget of 2: allowed because no CRITICAL or HIGH finding is open, and the next case must record that."),
 ],
 path_to_ready=["F-9"],followups=[],
 probe_triage=[
  dict(id="P-1",origin="front-office RED/GREEN runs",disposition="ARCHIVE",rationale="The maintained tests are in the PR; the runs are evidence."),
  dict(id="P-2",origin="blind pass M-A-1 removal mutants",disposition="ARCHIVE",rationale="They calibrate the existing tests; all four killed."),
  dict(id="P-3",origin="blind pass M-A-2 contradicting-addition mutants",disposition="ARCHIVE",rationale="They demonstrate a disclosed limit of structural tests (F-13); a negative assertion against a watch command is an optional follow-up, not required."),
 ],
 coverage_matrix=[], decision="CHANGES_REQUIRED",
 notes=dict(
  repairs=repairs,
  tier="triage + fresh blind pass: one combined Holmes and Moriarty pass in a fresh context (packet: Holmes packet from build_packet.py plus the Moriarty brief appended by the front office, because the builder issues only Holmes in triage). Watson, Watson recall and a separate Moriarty inquiry not performed.",
  checker="SEQUENTIAL_SELF_CHECK by the front office (no fresh checker in triage).",
  blind_pass="Performed. The fresh context received only the pinned candidate (worktree at 359fc09), issue #387, the gh help text and the repository instructions; it was told not to read the round-1 case, the evidence branch, PR comments, threads or bot reviews, and reports it did not. Isolation was by instruction, not enforced by the host.",
  stateful_review="Not applied: the subject is prose and a structural test, not code with polling. The blind pass noted the reference's absence as a setup limitation.",
  disclosure="The session that commissioned this case wrote efe57b8, 1dea233, 648ba52 and 359fc09 in response to round 1 and a CodeRabbit thread (it also co-authored d7d0161, 91cc354 and 3c810cd). The front office did not author the target and was not given that session's conclusions beyond the commission.",
  formal_review="Not attempted: in round 1 GitHub refused a formal review (HTTP 422) because the only available account authored the PR. The decision is recorded in the case comment only.",
  coverage_limits=[
   "No live run of `gh event listen`; its contract is judged from the gh 2.106.0 help text.",
   "Coordinator listener implementation out of scope (#387); F-9's exploitability depends on it.",
   "Rust, compiler and CLI behaviour not examined (unchanged by this PR; CI Rust jobs green).",
   "Standard-tier inquiries for the trust-boundary question in F-9 not performed (RU-8).",
   "No formal GitHub review (author account is the only account).",
  ]))
json.dump(rec,open("case.json","w"),indent=1)
