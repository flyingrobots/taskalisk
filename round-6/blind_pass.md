# Blind pass, round 6: combined sequential Holmes and Moriarty inquiry

Case `BS-2026-12-07-taskalisk-pr-281-r6`, series `github:flyingrobots/taskalisk/pull/281`, round 6.
Target: PR flyingrobots/taskalisk#281 at head `614ed9fb7bd53f1e47adf187060e27913d923878`, base
`1aba47f7a3615f710aee62048732a34ea2bc93dc`; delta basis `ac6adeaf0d149c276025c1c3a6c63c7a94afe2a2..614ed9fb7bd53f1e47adf187060e27913d923878`.
Written 2026-12-07T13:04Z (UTC).

**Reviewer basis.** One fresh agent context did both assignments in sequence: Holmes (H-C-n,
H-F-n), then Moriarty (M-A-n, M-F-n). This is a **combined sequential pass**, not two independent
witnesses. Moriarty's attacks were chosen after Holmes's reading, in the same context. Neither role
issues a decision, a Repair Menu or a decision check. Repair notes below are suggestions only.

## Reading and execution basis

**Read.** Both role packets (`packets/blind-holmes.md` in full, and the Moriarty role brief in
`packets/blind-moriarty.md`). `evidence/front_office/issue-387.md`,
`evidence/front_office/gh-event-listen-help.txt`. `subject/skills/taskalisk-execute/SKILL.md`
L1-L10, L20-L76 and L112-L200. All of `subject/tests/test_taskalisk_execute_skill.py`. The T03 row
of `subject/docs/threat-model.md` and the C1 text after it. The merge gate in `subject/AGENTS.md`
(given in the session context and grepped). The whole PR diff and the round-6 delta.

**Exposure declared.**
- I read the one-line subjects of the PR's commits (`git log --oneline`). They name earlier topics
  ("trust only the worker's own handoff", "every listener reads state on attach", and similar).
- Test comments at head cite "Baker Street F-14 on flyingrobots/taskalisk#281" (L119) and
  "CodeRabbit on flyingrobots/taskalisk#281" (L132). So I know that an earlier finding F-14 and a
  CodeRabbit comment exist. I know only what those comments say about them.
- From the case header I know that the commissioning session wrote the commits after `3c810cd`.

**Not read.** Other case directories, other files in `case6/evidence` or `case6/packets`, the
`baker-street/pr-281` branch, and the PR's comments, threads, reviews and CI state.

**Executed.** Everything ran in a scratch copy at `evidence/blind_pass/copy/`, built with
`git archive 614ed9f | tar -x`. I then ran `git init` and made one scratch commit there
(`387319f0a56e15dda1380fd7f5f1ef08a49f9655`), with no hook-skipping option.
- Python 3.13.15 with `PYTHONDONTWRITEBYTECODE=1`.
- No network, no `gh` calls and no live subscriptions.
- Isolation: a scratch directory only. It is not a sandbox, so the tests were inspected before
  they ran: they read files and run `git rev-parse HEAD`.
- The subject worktree was not modified. `git -C subject status --short` is empty.

**Identities.**

| Item | Identity |
| --- | --- |
| `subject` HEAD | `614ed9fb7bd53f1e47adf187060e27913d923878` |
| `skills/taskalisk-execute/SKILL.md` | blob `7a4d44be82f7c4557714e16c5b97a77c52ec2a2b`, sha256 `751f45202b2096e76313faf5bb5d8dae619ce668b582848a10aa5523061352c2` |
| `tests/test_taskalisk_execute_skill.py` | blob `ec4473850f6c52b286be6ec0ee948d457e533c7e`, sha256 `3d2add614f28c2c7204b99c21ca3dada55155d055533719dcd821b7960949ce5` |

_Table 1. Identities of the subject head and the two changed files._

**Artifacts in `evidence/blind_pass/`.**

| File | What it holds | sha256 |
| --- | --- | --- |
| `baseline.out` | Output of the golden test command | `915d1d65a070e6429338e8d990be9a2ef9d1b5acbc456470aa1a9854deb2adb9` |
| `mutants.py` | The mutation script | `b81848c69188d7efa05f559d5fc0d1a1bd8eeb55338582a3d632fb288fd33f21` |
| `mutants.json` | The results | `315a8775f60b0250e521743e8428dcf0b04ee4b4e7d29a83da755231de272077` |
| `mutants.stdout` | The script's console output | not hashed |
| `mutants/<name>.out` | One unittest output per mutant | not hashed |

_Table 2. Artifacts preserved beside this report._

Golden command, run in `copy/`:

```sh
python3.13 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release
```

It exited 0: "Ran 47 tests ... OK".

The mutation command, from `evidence/blind_pass/`, was
`PYTHONDONTWRITEBYTECODE=1 python3.13 -I mutants.py`. It applies one exact text replacement to
`SKILL.md` in the copy, runs `tests.test_taskalisk_execute_skill`, and restores the original bytes.
It asserts that the restore matches, and `git status` in the copy was clean afterwards.

These mutants were not run with `scripts/run_mutant.py`. Each `patch_sha256` in `mutants.json` is
the SHA-256 of `json.dumps([old, new])`, not of a patch file. A front office that wants runner-form
records must re-express these mutants as patch files.

## Holmes: claims

Citations are to `repo:skills/taskalisk-execute/SKILL.md@7a4d44be82f7c4557714e16c5b97a77c52ec2a2b`
("S") and `repo:tests/test_taskalisk_execute_skill.py@ec4473850f6c52b286be6ec0ee948d457e533c7e`
("T"), unless stated otherwise.

| ID | Proposition (scoped) | Assessment | Basis | Evidence and limits |
| --- | --- | --- | --- | --- |
| H-C-1 | The "Review and merge gate" section forbids `gh pr checks --watch`, `gh run watch` and loops that re-query check status (criterion 1). | SUPPORTED | SOURCE, EXECUTED | S#L120-L121; T#L78-L83 and L145 pass at head. |
| H-C-2 | The section tells agents to run the required checks locally before each push (criterion 2). | SUPPORTED | SOURCE, EXECUTED | S#L121-L123; T#L81, L146. |
| H-C-3 | A coordinated agent that is only waiting on CI or the bot posts a handoff on the PR (head SHA, what it waits for, next step), exits, and does not post on the issue (criterion 3, first part). | SUPPORTED | SOURCE, EXECUTED | S#L125-L128; T#L80-L85, L164. |
| H-C-4 | The coordinator accepts a handoff only from the worker's own account and for the current head SHA, and passes it on as data (criterion 3, T03). | SUPPORTED | SOURCE | S#L130-L132. Consistent with T03 ("comments never enter a prompt unless their author is trusted, and then as data"). Limit: when workers share the operator's login, "the worker's own account" also admits the operator's other comments. That account is still trusted under T03, so no defect. |
| H-C-5 | The coordinator listens for the completion event (criterion 3, last part). | SUPPORTED | SOURCE, EXECUTED | S#L129; T#L82, L174. |
| H-C-6 | A solo agent may wait with a timed `gh event listen` (criterion 4). | SUPPORTED | SOURCE | S#L141. |
| H-C-7 | The solo wait misses nothing (criterion 5). It checks `--help` and hands off on failure. It reads state on every attach, including after a reconnect. It keeps listening until every check has completed. It bounds the whole wait and hands off to the user on timeout. | SUPPORTED | SOURCE | S#L141-L155. Matches the help text: there is no replay, the stream reconnects without the missed events, each attach prints a status message, each check suite sends its own event, and `--timeout` exits with status 8. Limit: zero registered checks, see M-F-2. |
| H-C-8 | The 10-minute window and its logged timeout are kept (criterion 6). | SUPPORTED | SOURCE, EXECUTED | S#L157, L162-L163; T#L72-L76. |
| H-C-9 | Only the bot's review ends the window, and the coordinator logs the timeout after the worker has exited (criterion 7). | SUPPORTED | SOURCE, EXECUTED | S#L158-L164; T#L110-L115. |
| H-C-10 | The coordinator's listener and the bot-window listener read state on attach and after a reconnect, act at once on what already happened, and are bounded. A bot review of the current head that is already posted ends the window (criterion 8). | SUPPORTED | SOURCE, EXECUTED | S#L133-L138, L158-L162; T#L117-L128. Limit: each handoff's wait is bounded, but the whole coordinated wait is not, see M-F-1. |
| H-C-11 | (Round 6.) The coordinator resumes a CI wait only after all the head's checks have completed. It resumes a review-bot wait only after the bot has reviewed that head or the window has ended (criterion 9, first part). | SUPPORTED | SOURCE, EXECUTED | S#L135-L138. Mutants `resume-on-any-completion`, `swap-resume-wait-kinds`, `bot-wait-on-any-head`, `bot-wait-drops-window-end` and `ci-wait-on-first-check` are all killed (M-A-1). |
| H-C-12 | (Round 6.) A worker resumed while its wait is still open reposts the handoff and exits (criterion 9, second part). | SUPPORTED | SOURCE, EXECUTED | S#L138-L139. Mutant `drop-repost-rule` is killed. The words "without waiting" are not guarded, see H-F-1. |
| H-C-13 | `test_resume_matches_what_the_handoff_waits_for` guards criterion 9 against removal of the rule and against an edit to its conditions. | SUPPORTED with limit | EXECUTED | T#L130-L139. 6 of 6 removal and condition mutants were killed, each for the expected assertion (`mutants/*.out`). It misses an edit to "without waiting" (H-F-1). |
| H-C-14 | The reworded comment in `test_rules_keep_their_polarity` is accurate: a removal or an edit to the anchored words fails, and a negation added before an asserted phrase passes. | SUPPORTED | EXECUTED, SOURCE | T#L142-L143. Mutant `resume-negated-prefix` survives, which is the behaviour the comment discloses. This agrees with the #387 Known failure modes ("not addition of a contradicting one"). The earlier wording, "an in-place inversion fails", overclaimed. |
| H-C-15 | Test plan golden: `python3 -m unittest tests.test_taskalisk_execute_skill tests.test_build_skill_release` passes. | SUPPORTED | EXECUTED | `baseline.out`: 47 tests OK, exit 0. Ran under `python3.13`, in a scratch copy with one fresh scratch commit. |
| H-C-16 | The skill description says the bot-review window runs "without CI polling". | SUPPORTED | SOURCE, EXECUTED | S#L6; T#L160. |
| H-C-17 | The change stays within the scope #387 declares: the skill and its test only. | SUPPORTED | SOURCE | `git diff --stat`: 2 files, +154 −6. |
| H-C-18 | Repository merge gate: CI green, no unresolved threads, Baker Street READY (criterion 11). | UNRESOLVED | NONE | Not examinable under this pass's separation: no PR, thread or CI reads were permitted. The front office must establish it. |

_Table 3. Holmes's claims, each with its assessment, basis and evidence._

## Holmes: findings

### H-F-1: the resumed-worker rule's direction words are not asserted

| Field | Value |
| --- | --- |
| Related | H-C-12, H-C-13, criterion 9; #387 Known failure modes. |
| Status | CONFIRMED |
| Basis | EXECUTED (mutation) and SOURCE. |
| Severity | LOW |
| Prevalence | N/A; this is a latent test gap. |
| Origin | INTRODUCED (round-6 delta). |
| Intentionality | UNKNOWN |
| Disclosure | UNDISCLOSED to maintainers. |
| Disposition (proposed) | FOLLOW_UP |
| Decision relevance | Not a violation of a literal criterion. Criterion 9 names the test, and the test catches removal of the rule. The #387 test plan accepts that phrase checks miss additions, but this mutation is an edit to the rule's own words. A front office that holds the polarity convention to cover every rule may reclassify it. |

**Evidence.** The asserted phrase is "If you are resumed while your wait is still open, repost the
handoff and exit" (T#L136). It stops before "without waiting" (S#L139). Two mutants survive:
- `resumed-worker-waits`: "...and exit after waiting for it to close."
- `resumed-worker-polls`: "...and exit, or re-query check status until it closes."

Both pass all 17 tests in the module (`mutants/resumed-worker-waits.out` and
`mutants/resumed-worker-polls.out`).

**Impact.** A later edit could reverse the rule's direction into a wait, or reintroduce a re-query
loop. In both cases resumed workers would wait or poll, which is the failure #387 exists to
prevent, and the suite would stay green. The general "Never poll" sentence (S#L120) would still be
present, and would contradict the edited rule.

**Next check.** Extend the asserted phrase to "...repost the handoff and exit without waiting."
Confirm that both surviving mutants are then killed.

### H-F-2: the coordinator's duties are only in the worker-addressed section

| Field | Value |
| --- | --- |
| Related | Criteria 3 and 7 to 9. |
| Status | CONFIRMED |
| Basis | SOURCE |
| Severity | INFORMATIONAL |
| Origin | INTRODUCED |
| Disposition (proposed) | FOLLOW_UP (optional) |
| Decision relevance | None. #387 scopes the text to this section, so this does not bear on the scoped decision. |

**Evidence.** The coordinator's listener, acceptance, resume and timeout-logging duties appear only
in "Review and merge gate" (S#L129-L139, L163-L164). That section speaks to the worker ("you").
"Coordinator rules" (S#L183 onward) contains no pointer to them.

**Impact.** No adverse consequence has been identified. A coordinator that reads only "Coordinator
rules" could miss its handoff duties. This is the risk #387 names: handoffs with no follow-up.

## Moriarty: attempts

| ID | Hypothesis | Attacked contract | Method, setup and oracle | Outcome | Findings | Limits |
| --- | --- | --- | --- | --- | --- | --- |
| M-A-1 | The new test does not detect a regression of the resume condition or of the repost rule. | Criterion 9; T#L130-L139. | Six mutants of S#L135-L139 in a scratch copy: `resume-on-any-completion`, `swap-resume-wait-kinds`, `drop-repost-rule`, `bot-wait-on-any-head`, `bot-wait-drops-window-end`, `ci-wait-on-first-check`. Oracle: the module fails, and the failing assertion is the expected phrase (checked in each `.out`). | NOT_REPRODUCED. All six were KILLED for the expected reason. | none | Phrase-level mutants only. No semantic paraphrase was tried. |
| M-A-2 | An edit to the repost rule's direction words survives the suite. | Criterion 9, second part. | Mutants `resumed-worker-waits` and `resumed-worker-polls`. | CONFIRMED_FINDING. Both PASSED; they survived. | H-F-1 | Phrase-level only. |
| M-A-3 | A negation prefixed to the new rule survives the suite (control for the disclosed limit). | T#L142-L143 comment. | Mutant `resume-negated-prefix`. | Survived, as disclosed. No finding: #387 accepts this. | none | — |
| M-A-4 | The resume and repost rules can cycle without any aggregate bound. | Criterion 8 ("are bounded"); the #387 Background on rate-limit exhaustion and idle agents. | Source trace of S#L129-L139 against the solo rule at S#L153. Sequence: the worker hands off; the coordinator's predicate fires; the coordinator resumes the worker. The worker judges its wait still open, reposts and exits. A new handoff starts a new coordinator wait with a fresh bound, and the cycle repeats. Oracle: does any text bound the total number of cycles or the total time, as "Bound the whole wait, not each listener" does for the solo path? | CONFIRMED_FINDING (textual gap). The trigger, a persistent disagreement between the two predicates, is HYPOTHESIS. | M-F-1 | Source only. No coordinator implementation exists to run; #387 excludes one. |
| M-A-5 | A predicate of the form "all checks have completed" is satisfied by zero registered checks. It then fires right after a push, before any check suite exists, through the attach-time read and "acts at once". | Criteria 5, 8, 9. | Source trace of S#L133-L136 and S#L148-L153, plus the help text. The help text promises no check-suite registration before attach, and says the attach-time read must happen "even if you read it before". | INCONCLUSIVE. It is source-plausible. I could not run `gh pr checks` on a fresh head under this case's authority. | M-F-2 | Live GitHub behaviour is unknown, including the exit status of `gh pr checks` with no checks. |
| M-A-6 | A handoff that waits on both CI and the bot is mis-resumed. | Criterion 9. | Source. After undraft, a fix push makes the worker wait on CI and on the bot again. The resume rule has two disjoint branches (S#L135-L138). | NOT_REPRODUCED as a defect. One branch fires; the worker finds the other wait still open, reposts and exits (S#L138-L139); the cycle converges after one extra round. | none | Relies on the worker judging its wait correctly. Costs one extra agent start and one extra comment. |
| M-A-7 | For a bot wait on a later head, "the bot window has ended" refers to the original post-undraft window, so the coordinator resumes immediately and no bot review is awaited on fix pushes. | Criteria 7 and 9. | Source: S#L137 and S#L157 ("After undrafting, the review bot gets a bounded window"). No window is defined for later heads. | NOT_REPRODUCED as a contract violation. The merge gate (S#L167-L169) does not require a bot review, and criterion 9 is satisfied literally. The ambiguity is real but has no identified adverse consequence. | none | — |
| M-A-8 | A stranger's comment on the PR is taken as a handoff and becomes instructions. | T03; criterion 3. | Source: S#L130-L132 (own account only, current head, as data) and S#L22-L27 (trust gate). | NOT_REPRODUCED by source. | none | Prose contract only; no implementation exists. |
| M-A-9 | The scratch copy diverges from the subject, so the golden result is not about the head. | H-C-15. | `git archive` of the exact head commit. Blob IDs of both files were compared with the subject (Table 1). | NOT_REPRODUCED. The copy matches. | none | The `.git` metadata differs; the tests read only `HEAD` for the release fixture. |

_Table 4. Moriarty's attempts, from the strongest attack to the weakest._

## Moriarty: findings

### M-F-1: the coordinated resume and repost cycle has no aggregate bound

| Field | Value |
| --- | --- |
| Related | M-A-4, H-C-10, H-C-12; criterion 8; the #387 Background. |
| Status | CONFIRMED that the text has no aggregate bound. The trigger is HYPOTHESIS. |
| Basis | SOURCE, INFERENCE |
| Severity | MODERATE, judged on impact if triggered. |
| Prevalence | UNKNOWN. Any short divergence, such as M-F-2 or a combined CI and bot wait (M-A-6), converges quickly. An unbounded loop needs the two predicates to disagree persistently, and the texts of the predicates are identical. |
| Origin | INTRODUCED (round-6 delta). Before round 6, a resumed worker with an open wait had no instruction at all. |
| Intentionality | NO stated intent to leave the cycle unbounded. |
| Disclosure | UNDISCLOSED to maintainers. |
| Disposition (proposed) | FOLLOW_UP |
| Decision relevance | Criterion 8 asks that the listeners "are bounded", and each one is. Read literally, no criterion is violated. If the front office reads criterion 8 like criterion 5 ("bounds the whole wait"), this becomes a criterion gap. On that reading it would be REQUIRED_REPAIR in this change. I leave that reading to the front office. |

**Evidence.**
- S#L137-L138: the coordinator "bounds its wait: if the bound passes first, it reports to the user".
- S#L138-L139: "If you are resumed while your wait is still open, repost the handoff and exit
  without waiting".
- Nothing ties the bound of a reposted handoff to the original one, or limits the number of
  reposts.
- The solo path has such a limit (S#L153): "Bound the whole wait, not each listener".

**Impact.** Suppose the coordinator's "has happened" judgement and the worker's "still open"
judgement disagree persistently: for example, through interpretation, or through zero registered
checks (M-F-2). Then a coordinator following the skill keeps doing four things: it resumes or
starts agents, it re-reads checks and reviews, the agent re-reads state, and the agent posts a new
PR comment. No bound fires. The maintainers and the user then see repeated handoff comments,
repeated agent starts, and repeated API reads. That is the consumption #387 exists to remove.

**Next check.** Add a sentence such as "a reposted handoff keeps the first handoff's bound" or "a
second repost for the same head reports to the user". Add a phrase assertion for it, and calibrate
that assertion with a mutant that removes the sentence.

### M-F-2: zero registered checks may satisfy "all checks have completed"

| Field | Value |
| --- | --- |
| Related | M-A-5, H-C-7, H-C-10, H-C-11; criteria 5, 8 and 9. |
| Status | HYPOTHESIS |
| Basis | SOURCE, INFERENCE |
| Severity | MODERATE if triggered. |
| Prevalence | UNKNOWN. The likely window is short: the time between a push and the registration of its check suites. A repository whose workflows all skip a head (path filters) would keep the predicate vacuously true. |
| Origin | INTRODUCED by this PR's attach-time reads and its "acts at once" rule. The underlying "green CI" wording of the merge gate is PRE_EXISTING. |
| Intentionality | UNKNOWN |
| Disclosure | UNDISCLOSED to maintainers. |
| Disposition (proposed) | FOLLOW_UP. INVESTIGATE only if the front office treats premature resume as decision-critical. |
| Decision relevance | Criterion 9 uses the same predicate ("after all the head's checks complete"), so the skill matches the criterion. This is a gap in the specification itself, not a deviation from it. |

**Evidence.** Three rules read state immediately after a push and treat "all the head's checks
have completed" or "every check on the head has completed" as the end of a wait:
- the coordinator's listener "reads the checks ... when it attaches ... acts at once" (S#L133-L136);
- the solo wait reads "the current state each time the listener attaches ... and stop there if the
  wait is already over" (S#L148-L150);
- the resume condition (S#L135-L136).

None of them says what to do when no check has registered yet. AGENTS.md treats "no CI" as a
state to report, not as green (`subject/AGENTS.md` L89-L90).

**Impact.** If triggered, a coordinator resumes a CI wait before CI has run, or a solo agent stops
its wait early. A worker that judges correctly reposts, which feeds M-F-1. A worker that does not
proceeds towards undraft on checks that have not run. That last step is partly guarded: the
undraft rule requires "CI is green" (S#L117-L118), and the merge gate requires "green CI".

**Next check.** Without any subscription, establish what `gh pr checks` prints and returns for a
head with no check suites. If the trigger is confirmed, add "at least one check has registered,
or the repository has no CI (say so)" to the predicate.

## Coverage matrix (stateful code review)

| Row | Status | Attempt IDs | Property asserted | Code or log reference | Outcome | Material untested cases |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | EXERCISED (source; the subject is prose with no executable loop) | M-A-4, M-A-5, M-A-6 | Each wait ends on a correct predicate and has an aggregate bound. | S#L125-L155 | Solo: bounded overall. Coordinated: bounded per handoff only (M-F-1). Vacuous completion is possible (M-F-2). | Behaviour of a real coordinator: #387 excludes the implementation. Live `gh pr checks` with zero checks. |
| Saved positive evidence | EXERCISED (source) | M-A-7, M-A-8 | A saved handoff is accepted only for the current head and author. An earlier bot review counts only for "that head". | S#L130-L137, L160-L162 | NOT_REPRODUCED as a defect. The meaning of the window for a later head is ambiguous (M-A-7). | The head changes between handoff acceptance and resume; I traced it, and it converges through the repost rule. |
| Identity, switch or readiness decisions | EXERCISED | M-A-1, M-A-2, M-A-6 | The resume decision follows the wait kind. The worker's "still open" rule is the second predicate, and it is guarded. | S#L135-L139; T#L130-L139; `mutants/*.out` | Six mutants killed; two survived (H-F-1). | The worker and coordinator predicates are prose and cannot be run against each other. A disagreement candidate is M-F-2. |
| CLI and recovery commands | EXERCISED (source; no command was run) | M-A-5 | `gh event listen` and `gh pr checks` usage agrees with the help text, `gh 2.106.0`. | S#L141-L155; `gh-event-listen-help.txt` | Consistent. | Live subscriptions are not authorized. |
| Repository conventions | EXERCISED | H-C-15, H-C-17 | Golden tests pass. No machine-local paths. Scope is limited to the declared files. Issue and PR text is treated as data. | `baseline.out`; T#L212-L214 | Pass. | Merge gate (CI, threads, Baker Street) not examinable here (H-C-18). No native review provider was checked. |

_Table 5. Stateful-code-review coverage matrix, one line per row of the reference._

## Limits and untried vectors

- These are phrase-level mutants only. A semantic paraphrase that keeps every asserted phrase
  while changing meaning elsewhere in a sentence was not attempted systematically. Apart from the
  negation control, #387 declares that class out of reach.
- No live GitHub behaviour was observed: neither `gh pr checks` with zero checks nor event
  delivery. The `gh event listen --help` text is front-office evidence, not executed here.
- Criterion 11, the repository merge gate, is unexamined by design.
- One context did both roles. The attempts are not independent of Holmes's reading.
