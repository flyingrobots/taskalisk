# 0004. Views live in a generated comment

Status: Accepted. Decided by the owner on 2026-11-28, after round 1 of counsel ([ledger](decisions-ledger.md)). Supersedes decisions 4, 5 and 19 of [0003](0003-milestone-and-roadmap-upkeep.md). Agent-written.

## Context

ADR 0003 proposed publishing each milestone's and the ROADMAP's views inside the issue body, between markers. GitHub replaces a whole body on each edit and offers no conditional update, so a writer cannot prove the body is unchanged since it was read.

The write protocol in 0003 claimed to detect a concurrent human edit. It did not. The writer reads body A, a person saves body B, the writer writes its version of A, and its read-back matches what it wrote. The run reports success, and B is gone. The lost text could be a `.children` change or an acceptance decision. Counsel A traced this in round 1, and the trace was confirmed against `docs/views.md`.

The alternative was to keep the body and add a check of GitHub's edit history after each write. That would detect an overwrite afterwards, and the text would be recoverable unless the revision had been deleted. It would not prevent the overwrite, and it would require some identity to be a trusted editor of issue bodies.

## Decision

Each enrolled container has one designated generated comment. All of its views are published there: the summary, the board, and the dependency graph, or the ROADMAP table. The issue body is never written by the publisher.

1. The comment is identified by its recorded comment ID, its parent issue, its repository and its expected author. A marker alone never identifies it.
2. The issue body carries a stable link to the comment, added once, when the container is enrolled.
3. Enrolment creates the comment. For a new container this makes it the first comment, directly under the body.
4. The issue body holds only human text: the frontmatter, the outcome, the scope, the acceptance list and decisions.

## Consequences

- No human edit can be overwritten by the publisher.
- No identity needs to be trusted as a body editor ([0005](0005-publish-with-the-workflow-token.md)).
- The views are one click or one scroll from the body. On an issue that already has comments, the generated comment sits below them. This is the cost the owner accepted.
- `docs/views.md` described body regions and had to be rewritten for a comment surface. It was rewritten on 2026-11-28.
- The per-view digest, the board classification, the size budget and the per-target outcomes in 0003 still apply, now to a comment.
