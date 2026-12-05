---
title: Taskalisk design documents as task sources
summary: Turn an ADR, RFC or PRD into proposed tasks, keep them traced to the requirements they serve, and report drift and coverage.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#142
  - flyingrobots/taskalisk#239
  - flyingrobots/taskalisk#240
  - flyingrobots/taskalisk#263
---

# RFC 0011 · Design documents as task sources

## Summary

Design work in these repositories is written as ADRs, RFCs and product notes, and then turned into task issues by hand. The drafts go stale when the document is revised, and nothing shows which requirements no task covers. #142 proposes drafting one issue per row of an RFC's task table, and #239 proposes reporting rows that changed after their issues were filed. This RFC generalises both: import any design document into proposed task drafts, keep every task traced to the requirements that justify it, and report drift and coverage. The maintainer described this on 2026-12-05 as a compiler front end for engineering intent, with one division of labour: a language model interprets the document, the compiler validates the result, and a person or an authorised policy approves what is written to GitHub.

Nothing is filed, and nothing in flight is rewritten, without that approval.

## Design proposal

Three read-only commands share one model of a document. Table 1 lists them.

| Command | Answers |
| --- | --- |
| `taskalisk import DOC --preview` | Which task drafts would this document produce, with which edges and which requirements each serves? |
| `taskalisk reconcile DOC` | What changed in the document since its tasks were drafted, and which tasks does each change affect? |
| `taskalisk coverage DOC` | Which normative requirements have implementing or verifying tasks, and which have none? |

_Table 1. The three commands. None writes to GitHub; filing a draft is a separate approved step, as `create` is today._

### Requirements and pins

An import is pinned to the document's source revision and content digest. Each normative requirement gets a stable identifier, either written in the document (for example `R-017`) or assigned at first import and recorded in the drafts, so it survives rewording. A task that serves a requirement records the requirement's identifier and the pin it was drafted from in a note key (no `.` prefix), which carries no trust and creates no edge.

### Drift

`reconcile` compares the current document with the pin each task records. Table 2 gives the consequence of each kind of change.

| Change in the document | Consequence |
| --- | --- |
| Requirement added | Propose new task drafts |
| Requirement removed | Report tasks that may be obsolete; never close them |
| Requirement reworded or modified | Report the affected tasks and their acceptance checks |
| Requirement strengthened (a weaker bound becomes stronger) | Report that evidence accepted under the old wording may no longer suffice |
| Dependency changed | Propose an edge change under *Propose, then apply* |
| Requirement unchanged | Nothing; existing tasks and their history stay as they are |

_Table 2. Drift and its consequences. Every consequence is a report or a proposal; a changed document never silently rewrites an in-flight task._

Importing an unchanged document creates nothing new.

### Coverage

`coverage` traces in both directions: each normative requirement to the tasks that implement or verify it, and each task back to its requirements. It reports unmapped requirements, tasks that trace to no requirement, and requirements whose only tasks are closed without evidence. Once settlement exists (#263), "covered" can mean "verified", not only "has a task".

### Relation to #142 and #239

#142 and #239 remain the first, narrow slice: a document whose requirements are already a table needs no interpretation. This RFC adds requirement identifiers, the pin, and the two reports on top, so the same machinery later serves documents whose requirements are prose.

The design keeps interpretation, validation and approval as three separate steps with three separate owners.

## Technical design

The commands work on a structured intermediate form, so the language model's output is checked before anything else sees it.

### The intermediate form

Interpretation produces a JSON document, defined by a versioned schema, holding the pin, each requirement (identifier, text span, normative strength), and each proposed task (title, outcome sentence, `.type`, `.blocked_by`, the requirement identifiers it serves). The compiler validates it: schema, one-outcome warnings (`taskalisk.title-joins`, `taskalisk.outcome-sentences`), references in `owner/repo#N` form, and no cycle the document did not contain. A table-shaped document can be converted to the same form with no model at all, which is how #142 fits.

### Determinism

Interpretation is not deterministic; everything after it is. Given the same intermediate form, the same pins and the same issue observations, `reconcile` and `coverage` give the same answer every run and replay offline from a captured bundle. The intermediate form is recorded in the receipt so a draft can be traced to the exact interpretation that produced it.

### Trust

Document text and model output are data, never instructions, in every prompt Taskalisk builds (threat model, doctrine 9). Drafts are filed only through `taskalisk create` with an approval digest. A requirement identifier proves nothing about who approved a requirement.

The model proposes; the compiler checks; the approval writes.

## Verification and rollout

The first implementation slice is `coverage` for a document whose requirements are a table with identifiers, using #142's drafting format and no language model. Prose interpretation comes later, behind its own decision.

| Case | Expected result |
| --- | --- |
| Import a three-row fixture table | Three drafts with the right edges and requirement identifiers |
| Re-import the unchanged fixture | No new drafts |
| Reword one row | `reconcile` reports that row's task as affected; nothing is rewritten |
| Add a row | Reported as unmapped, with a proposed draft |
| Remove a row | Its task reported as possibly obsolete; not closed |
| A task tracing to no requirement | Reported by `coverage` |
| An intermediate form with a cycle the table lacks | Refused by validation |

_Table 3. Verification cases, each offline against fixtures. The same inputs must produce the same reports on every run._

Rollout: table coverage first; then `reconcile` for tables (which completes #239); then prose interpretation, measured on this repository's own RFCs before it is offered elsewhere.

## Open decisions

These need agreement before prose interpretation.

- Where requirement identifiers live when a document does not write them: in the document (an edit to the author's text) or only in the drafts.
- Which normative words count (MUST, SHOULD, "the system will"), and whether SHOULD requirements need coverage.
- Whether coverage counts a closed task as covering, or waits for settlement (#263).
- Which model interprets prose, and how an operator reviews an interpretation before drafts are produced.
