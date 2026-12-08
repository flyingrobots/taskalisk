---
title: Witnessed view publication, external drift ledger, and explicit drift repair
status: accepted
date: 2026-12-06
source: flyingrobots/taskalisk#278
---

# ADR 0017. Witnessed view publication, external drift ledger, and explicit drift repair

Status: Accepted. Amended on 2026-12-07 under the owner's ruling (see *Amendment*).

A generated view comment is a projection, not a source of truth. It must be replaceable, recoverable, independently verifiable, and incapable of influencing the plan from which it was generated. Prior-content evidence cannot live solely inside the comment it guards, because an editor who alters or destroys the comment can alter or destroy that evidence too.

This decision resolves the three open design questions and subsidiary checks in [flyingrobots/taskalisk#278](https://github.com/flyingrobots/taskalisk/issues/278), unblocking the view publisher ([flyingrobots/taskalisk#279](https://github.com/flyingrobots/taskalisk/issues/279)) and CI sync workflow ([flyingrobots/taskalisk#280](https://github.com/flyingrobots/taskalisk/issues/280)). Production enablement remains conditional on the required acceptance witnesses and live platform checks.

## Decisions

### 1. Vocabulary: stale, drifted, divergent, malformed, and unverified

Taskalisk distinguishes five states of an enrolled view comment:

| State | Meaning | Resolution |
| --- | --- | --- |
| **Stale** | The rendering inputs changed. | Regenerate automatically. |
| **Drifted** | The published bytes changed outside an authorized publication. | Separate, explicitly approved repair. |
| **Divergent** | Identical rendering inputs produced different output. | Investigate and correct the renderer. |
| **Malformed** | The comment cannot be interpreted by the reader. | Refuse the target locally under ADR 0013, subject to the drift check. |
| **Unverified** | Sufficient prior-content evidence is unavailable. | Recover evidence or refuse globally. |

Divergence potentially indicates a nondeterministic renderer. It **must not** be cleared by the same mechanism that repairs an edited comment, or repair could launder nondeterminism into accepted history.

### 2. Failure precedence

Independently established drift takes precedence over presentation defects and causes a **global preflight refusal** (zero writes). An edit that destroys the machine-readable marker or breaks a section must not receive more lenient treatment than an edit that leaves the marker intact.

Once independent external evidence establishes that the observed comment bytes match the previously authorized bytes, unsupported protocols and presentation defects (`view.malformed`, `view.version`, `view.size`) retain their **local refusal** scope under [ADR 0013](../decisions/0013-define-the-root-failure-scope-and-board-partition.md).

### 3. External Git-backed publication ledger

Prior-content evidence **must** exist outside the generated comment. Taskalisk maintains a durable publication ledger on a dedicated state branch, separate from the consumer repository's default branch:

```text
refs/heads/taskalisk/views-state
```

Reviewed enrolment configuration remains on the default branch; operational publication history lives on the state branch. Updates to `refs/heads/taskalisk/views-state` are fast-forward-only to detect competing state changes. GitHub Actions artifacts are not used as the sole authoritative ledger because they are subject to expiration and deletion.

Each publication receipt binds at least:

- `target`: `CommentIdentity` (repository, parent issue, comment ID, expected author)
- `previous_body_digest`: `Digest` (SHA-256 of the entire prior comment body, including its machine-readable record)
- `intended_body_digest`: `Digest`
- `observed_body_digest`: `Option<Digest>`
- `view_digest`: `Digest`
- `renderer`: `RendererIdentity`
- `profile`: `ProfileIdentity`
- `run`: `RunIdentity`
- `outcome`: `PublicationOutcome`

The self-reported `text` hash inside the comment remains supplementary only; it is never treated as authentication.

### 4. Publication as a write-ahead intent and reconciliation protocol

Publication follows a recoverable write-ahead protocol:

1. **Preflight**: compile, validate, compare external ledger evidence against observed bytes, and authorize.
2. **Record publication intent**: durably bind `previous_body_digest` and `intended_body_digest` on the state branch before mutating GitHub.
3. **Publish**: recheck the target comment immediately before writing and update the designated comment by ID.
4. **Observe**: read back the actual published bytes.
5. **Settle / Reconcile**: record the verified receipt, or reconcile interrupted/unknown outcomes on the next run before attempting new publications:

| Observed digest | Interpretation |
| --- | --- |
| Previous digest | Intended change is not presently visible. |
| Intended digest | Intended change is present; settle through observation. |
| Neither | Unexpected mutation; refuse. |
| Cannot observe | Outcome remains unknown; refuse. |

GitHub's comment update endpoint does not provide a body-digest compare-and-swap operation. Rechecking immediately before publication narrows the race window but does not eliminate it; the specification documents this limitation rather than promising atomicity.

### 5. Explicit, digest-bound drift repair

Drift is cleared only through a separate, explicitly approved, digest-bound repair operation:

```text
taskalisk views repair --propose OWNER/REPO#123
taskalisk views repair --apply <proposal-digest>
```

The proposal binds the exact enrolled target, previous verified digest, currently observed digest, intended replacement digest, and applicable rendering identities. If anything changes between proposal and application, the approval expires. Repair preserves the existing comment ID and records the repair as a distinct authorized event in the ledger; it never silently adopts the drifted comment as the new trusted baseline.

### 6. Separate authorization classes and workflow permissions

Enrolment, repair, renderer/profile upgrades, and ordinary regeneration remain separate authorization classes.

The workflow permission contract is amended to isolate ledger writes from comment writes:

- The ledger-writing jobs require `contents: write` at the job `permissions:` level. Because GitHub Actions `contents: write` is repository-wide for that job's `GITHUB_TOKEN`, restricting writes to `refs/heads/taskalisk/views-state` is enforced by branch protection/rulesets on `main` and all other protected branches, with `refs/heads/taskalisk/views-state` itself protected against deletion and force-pushes.
- The comment publisher job retains its narrower permissions (`contents: read`, `issues: write`, `pull-requests: read`).
- Across a multi-target run, the workflow separates into three phases so ledger writes and comment writes never share one token: (1) a preflight + intent job (`contents: write`) that records the batch of publication intents on `refs/heads/taskalisk/views-state`, (2) the comment publisher job (`issues: write`, `contents: read`) that rechecks and updates each approved comment by ID and reads back the published bytes, and (3) a settlement job (`contents: write`) that settles the verified receipts (or `outcome-unknown` / `mismatch` records) onto `refs/heads/taskalisk/views-state`.

### 7. Subsidiary rulings

- **Enrolment configuration**: `.taskalisk/views/enrollments.json`, versioned and reviewed on the default branch:
  ```json
  {
    "version": 1,
    "enrollments": [
      {
        "container": "owner/repo#146",
        "comment_id": 1234567890,
        "expected_author": "github-actions[bot]"
      }
    ]
  }
  ```
  Each entry names the `container` (`owner/repo#N` in the home repository), the immutable integer `comment_id`, and the normalised `expected_author` login.
- **Initial comment author**: dedicated, explicitly approved enrolment workflow using `GITHUB_TOKEN` (no trust allowlist entry, per [ADR 0005](../decisions/0005-publish-with-the-workflow-token.md)).
- **Initial evidence**: capture and verify the initial comment in the ledger before admitting its enrolment.
- **Comment budget (checked 2026-12-06)**: GitHub's REST/GraphQL comment limit is documented as `65,536` characters (`body is too long (maximum is 65536 characters)`). Retain `60,000` overall and `24,000` per section; live API verification of the exact Unicode counting unit (UTF-16 code units vs. Unicode scalar values) remains a pre-production check.
- **`issues: deleted` trigger (checked 2026-12-06)**: GitHub Actions' `issues` workflow trigger supports `types: [..., deleted]` when the workflow is on the default branch; include `deleted` in the workflow `issues` trigger list.
- **Backstop**: derive the bulk-write guard bound from the reviewed enrolment inventory in `.taskalisk/views/enrollments.json`.

## MUST

- Independently witness the last authorized comment contents outside the comment itself.
- Persist publication intent before mutating a GitHub comment.
- Reconcile interrupted publications before attempting new ones.
- Refuse globally when required evidence is missing (`view.unverified`) or independent drift is established (`view.drifted`).
- Separate repair authorization from upgrade authorization, enrolment, and ordinary regeneration.
- Preserve the existing enrolment identity boundary (repository, parent issue, comment ID, expected author), compiler semantics, trust boundaries, bulk guard, and prohibition on automatic recreation or rebinding.

## SHOULD

- Keep operational state (`refs/heads/taskalisk/views-state`) separate from source-controlled configuration (`.taskalisk/views/enrollments.json`).
- Make the publication ledger inspectable through `taskalisk doctor`.
- Avoid ledger commits for ordinary unchanged runs.

## COULD

- Provide publication history and receipt export commands (`taskalisk views status`, `history`, `verify`, `diff`).

## DON'T

- Implement a generic `--force` flag.
- Treat a self-reported checksum inside the comment as authentication.
- Automatically recreate missing comments or rebind comment IDs.
- Introduce a new database or GitHub App for this feature.
- Expand v1 into a general-purpose publication framework.

## Amendment

The publication ledger built for [flyingrobots/taskalisk#378](https://github.com/flyingrobots/taskalisk/issues/378) records two outcomes differently from sections 3 and 6. The owner's ruling of 2026-12-07 on the views publication work addressed both. For item 1 it ratified the implementation's representation of unknown outcomes ("I agree with the implementation here") and asked for an amendment. For item 2 it asked that `failed` be documented as an observation that the intended change was not visible, not as proof the API rejected it. Only the points below change; the rest of this record stands.

1. **An unknown outcome is recorded only by its open intent.** When a publication's outcome cannot be observed, nothing is committed. The intent stays open, and that open intent is the record of the unknown outcome. It blocks every later write to the target (`view.unverified`) until a run observes the comment and reconciles the intent. No `outcome-unknown` receipt is committed. This supersedes section 6's "(or `outcome-unknown` / `mismatch` records)", which now covers verified receipts, `failed` receipts and `mismatch` records only. It also supersedes the `Option` in section 3's `observed_body_digest: Option<Digest>`: every committed receipt carries an observed digest, and a receipt without one is refused as corrupt evidence.
2. **`failed` is an observation, not proof of rejection.** A `failed` receipt records that the read-back showed the previous body, so the intended change was not visible. It does not prove that the API rejected the write. A write whose comment cannot be read back is an unknown outcome (item 1), whatever the API answered. If the write becomes visible after its `failed` receipt, the next run observes a body that is not the verified one and is refused as `view.drifted`, although Taskalisk made it. This fails closed until a repair transition can clear it.
