# Decision recheck: BS-2026-12-07-taskalisk-pr-281-r3

Edition rechecked: `case.json` canonical SHA-256
`0f087f3f890a517292420588976c429cb6051f6c8e98fd34cfa7fcec5f4abe57`. I
recomputed it from `case.json`; it matches `papers/manifest.json` and
`papers/versions/0f087f3f…/CASE_FILE.md`, which is byte-identical to
`papers/CASE_FILE.md`. The earlier editions d919fec0… and 958f91c3… are still
present. `DECISION_CHECK.md` is unchanged.

## Basis

- **Reviewer basis:** SEQUENTIAL_SELF_CHECK for this recheck. I am the same
  context that wrote `DECISION_CHECK.md` and proposed K-E1..K-E9. The front
  office applied those errata, so this recheck examines wording I proposed. It
  is not a fresh read of that wording.
- **Scope:** exactly what the front office asked for: (a) the revised R-8,
  (b) whether the errata are applied faithfully, and (c) the decision.

## Executions (EXECUTED, Python 3.9.6, cwd `evidence/checker/work/head`, a `git archive` of c946358)

| ID | Command | Purpose |
| --- | --- | --- |
| K-X3 | `python3 -I scripts/recheck.py <case>` | `validate.py` with R-8 replaced by the E-1 wording. It runs baseline, R-10 GREEN, R-10 mutants, R-8+R-10 RED at the head, R-8+R-10 GREEN, phrase counts, and Moriarty's patches re-applied on the R-8 text |
| K-X4 | `python3 -I scripts/recheck2.py <case>` | Four mutants written by hand against the R-8 text |

_Table 1. Executions performed in this recheck._

Outputs are in `runs-recheck/`: `*.out`, `results.json` and `results2.json`.
Both scripts restored the work copy's `SKILL.md` and test file and checked
them byte for byte (`"restored": true`).

A leftover file remains: `work/head/skills/taskalisk-execute/SKILL.md.rej`,
written by `patch` when one hunk failed (see the second bullet under (a)
below). I did not delete it. It is scratch, not evidence.

## (a) Revised R-8: HOLDS

The E-1 wording, applied verbatim:

- **RED:** at the head, `test_every_listener_misses_nothing` fails 6 of 6
  subtests, each on its own phrase (`runs-recheck/r8r10-red-head.out`, 16
  tests). These are assertion failures, not setup failures.
- **GREEN:** after the prose edit, 16 tests OK (`r8r10-green.out`).
- **Phrase counts:** no asserted phrase in the combined R-8+R-10 test file
  changes its count. Each new phrase goes from 0 to 1.
- **The bare "head SHA":** its count goes from 2 to 3, because of "the
  handoff's head SHA". That assertion was already vacuous (F-15), and R-10
  replaces it. R-8 must therefore land with R-10, which the path to READY
  already requires.
- **"after a reconnect":** its count goes from 1 to 3. No assertion uses that
  phrase on its own, and the asserted "each time the listener attaches,
  including after a reconnect" is unchanged.
- **No new vacuous match:**
  - Moriarty's four patches that still apply (head SHA, wait and next step,
    attach-state, stop-after-first-event) each fail on their intended phrase
    on the R-8 text.
  - `any-review-ends-window` does not apply to the R-8 text: `patch` exits 1
    and the hunk fails. That is a setup failure, not a survivor.
  - Its equivalent written against the R-8 text, `r8-any-review-ends-window`,
    fails on "Only the bot's review ends the window" (K-X4).
- **The new head binding is guarded (K-X4):**
  - `r8-bot-review-not-bound-to-head`, which restores the unbound "if the bot
    has already reviewed, the window is over", fails.
  - `r8-coord-not-bound-to-head` fails.
  - `r8-coord-unbounded`, which deletes the bound clause, fails.
- **New claims against the gh 2.106.0 help:**
  - "When it attaches and again after a reconnect" is consistent with the
    help: a status message is printed on each attach, the command reconnects,
    and missed events are not delivered.
  - Reading the checks after an event matches the help.
  - Binding a review to a head is not a gh claim. The saved review data shows
    that reviews carry a commit (`pr-threads-read1.json`), so "reviewed the
    current head" is checkable.
  - The bound has no value, which matches the solo wait and is disclosed
    (F-18 class).
- **No stale-head guarantee remains:**
  - The bot window ends only on a review of the current head.
  - The coordinator acts only on what "has already happened on that head".
  - A handoff for an old head is already refused at L131-L132.
- **One non-blocking ambiguity:** "resumes you only after all the head's
  checks have completed or the bot window has ended" could be read as letting
  a CI handoff resume when a bot window ends. It cannot happen in practice,
  because undrafting, and so the bot window, requires green CI first (L117).
  No erratum is needed.

## (b) Errata applied faithfully: HOLDS, with one stale field

E-1 to E-9 each record the original assertion, the correction, the reason, the
evidence and the affected decisions. The changed fields match them:

- R-8 `edit`, `new_claims` and `note`;
- F-14 `severity_rationale`;
- F-13 `decision_relevance` (the two mutants removed from the list and
  pointed to F-15);
- RU-7, P-2, P-6 and P-7;
- R-6 `new_claims`;
- R-10 `validation` and `note`;
- the polling row of the coverage matrix;
- RU-10, a new ruling.

The original assertions survive in the errata and in the retained edition
d919fec0.

Testimony is untouched: `front_office/testimony-frozen.sha256` verifies OK for
`HOLMES.md`, `MORIARTY.md` and `WATSON_FIRST.md`. The case did not change
`WATSON_REPAIRS.md`; that file has no frozen digest, and its sha256 is now
`edc7f869…a9b2`.

The stale field: R-8 `acceptance` still says "(Watson's in-memory
phrase-count check: each new phrase occurs 0 times at head and once after)".
That check examined the rejected wording. Proposed erratum E-10: replace it
with

> checker recheck K-X3: each new phrase 0→1; no asserted phrase in the R-8+R-10
> test file changes count; bare "head SHA" 2→3, so R-8 lands with R-10

Then set R-8 `validation` to "VALIDATED (wording and tests in a scratch copy;
K-X3, K-X4)", with these limits:

- `test_build_skill_release` and `discover` were not run on the edited copy;
- the repair is not integrated.

Two minor points need no erratum:

- P-2's rationale still opens "Validation PROPOSED" before the appended
  "Validated …". It reads as history.
- E-6 is honest that Holmes's logs sit under `copy/`.

## (c) Decision: HOLDS

CHANGES_REQUIRED, with `path_to_ready` [F-14 via R-8, F-15 via R-10].

- Nothing in the errata changes a finding's status, severity or disposition.
- No CRITICAL or HIGH finding is open, and there is no INVESTIGATE
  obligation.
- The polling coverage limit is now stated as NOT_EXERCISED at runtime and
  stays visible.

READY still needs these steps:

1. R-8 lands, red first, together with R-10.
2. A fresh review of the new head returns READY.
3. CI is green on the new head.
4. No threads are unresolved and no review requests are open.

## Recommendation

**Issue after E-10.** E-10 is a one-field correction to R-8's `acceptance`,
with `validation` set to VALIDATED on the stated limits. It changes no
conclusion, so it needs no further recheck. If the front office prefers to
issue now, the edition is sound in substance: the only defect is one stale
reference in R-8's acceptance check.
