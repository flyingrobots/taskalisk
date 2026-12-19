# Current findings for pull request 579

Decision: CHANGES_REQUIRED for head `3f120aa01839b50c6521d96328e35a1f3f8dc33e`.

READY is withheld by F-1, F-2, and F-3. Completing repairs R-1, R-2, and R-3, each with a maintained test, is the path to READY. Follow-ups do not withhold this decision. No CRITICAL or HIGH finding is registered. The decision is not BLOCKED: fail-closed admission held on the exercised invalid and non-regular paths.

The fresh recheck of edition `fc42fc2a9b636f1d705cde18fe34ca86336de9b5c3807377248f262213a71824` recommended issue as drafted. The first check failed one case-paper sentence. That sentence is corrected. The product findings did not change.

## Required repairs

### F-1. Out-of-scope findings omit the R-010 grant

CONFIRMED, MODERATE, REQUIRED_REPAIR.

An out-of-scope plan finding names the subject and says the reference was not read. It does not name the unread reference or the published-file or CLI grant. A missing-scope doctor `profile.D3` names the unread reference and does not name a grant. Doctor stderr on that run is empty. Plan stderr does name `.taskalisk/scope.toml` and the flags.

Rationale: merge-base RFC-0020 R-010 is MUST. The finding itself must name the reference and the grant. Plan stderr does not replace the finding. A doctor reader receives no stderr remedy.

Fix R-1: a missing-scope plan finding names the unread reference and `.taskalisk/scope.toml`, or `--trust-repo` / `--trust-owner`. A missing-scope doctor `profile.D3` names the unread reference and `.taskalisk/scope.toml`, and does not tell the doctor operator to pass a flag that live doctor rejects. Keep the plan stderr remedy. Add a maintained test.

### F-2. Execute preview reports an invalid published file as an incomplete body read

CONFIRMED, MODERATE, REQUIRED_REPAIR.

Preview maps every published-scope load error to `preflight.preview_incomplete` and the problem `could not verify the complete issue body and edit history`, with no remedy. The run exits 2 and writes no preview.

Rationale: fail-closed admission held. The printed recovery names the wrong object. An operator who follows that problem inspects the issue body and edit history while the default-branch file remains the cause.

Fix R-2: preview with an invalid published file exits 2, writes no preview line, and prints a published-scope code plus a remedy that names the default-branch file. Add a maintained preview test.

### F-3. Execute preview does not report an ignored working-tree allowlist

CONFIRMED, LOW, REQUIRED_REPAIR.

Preview loads the published scope and never reads `ignored_working_tree`. A successful preview receipt from a checkout that contains `.taskalisk/scope.toml` contains the receipt head and end only. On that fixture the checkout copy was not authority.

Rationale: merge-base RFC-0020 R-012 is MUST. A run reports when a working-tree copy exists and was ignored. Preview is a run that reads published scope. Held authority limits severity and does not remove the MUST.

Fix R-3: preview from a checkout that contains `.taskalisk/scope.toml` reports that the working-tree copy was ignored, and still does not admit names that appear only in that copy. Add a maintained preview test.

## Follow-ups

These stay open and do not withhold CHANGES_REQUIRED.

- F-4, LOW. `doctor --repo OWNER/NAME` from another directory does not report a checkout copy outside the process directory. Fix R-9: settle whether R-012 inspects the process directory or the named checkout, then make doctor match that directory.
- F-5, LOW. Dry-run prints `scope.published_invalid`, then `preflight.plan`. Fix R-10: keep the published-scope diagnosis as the terminating error.
- F-6, MODERATE. Maintained tests cover plan and doctor. Edit, parked, views, audit, preview, and dry-run lack maintained admission tests. Probes did not show wrong admission. Fix R-4: add those maintained tests. Preview tests are already required by R-2 and R-3.
- F-7, MODERATE. README states this repository's published list in the present tense while `main` does not yet contain the file. Fix R-5: say that a live run reads the default branch, so a feature-branch copy is not yet the published list.
- F-8, LOW. RFC-0020 still mixes pre-implementation wording and an unshipped operator grant with implemented present tense. Fix R-6: recast those sentences to match C2 and C6.
- F-9, LOW. The output contract omits published-scope receipt and capture fields, and the audit row omits the published-scope read. Fix R-7: document both.
- F-10, LOW. Skill doctrine 9 omits working-tree non-authority and fail-closed invalid published files. Fix R-8: add those two rules.
- F-11, INFORMATIONAL. The RFC performance sentence says one contents read. Fix R-6: replace it with the implemented commit, tree, and blob fetch.
- F-12, LOW. The findings README `profile.D3` remedy tells the reader to pass `--trust-repo` or `--trust-owner`. Live doctor rejects those flags. Fix R-11: keep the publish-file remedy and say the flags widen a command that accepts them.

## Checks and limits

The recheck held F-1, F-2, F-3, F-6, and CHANGES_REQUIRED. Live GitHub planning of this repository was not run. The head contains `.taskalisk/scope.toml`, so the post-merge live plan remains possible. `docs/FAQ.md` is absent, and the pull request discloses that wait. Fake `gh` is not live GitHub. Pull request 543 overlap is recorded and not resolved.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
