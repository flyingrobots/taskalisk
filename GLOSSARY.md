# Taskalisk glossary

These terms distinguish how Taskalisk groups work, orders it and records its acceptance. The milestone, workstream and evidence terms describe the models proposed in the [RFCs](docs/rfc/README.md).

## Planning

A plan groups tasks by what has to happen first.

**Task**

An independently deliverable outcome represented by an issue.

**Candidate task**

A proposed piece of work captured during grilling and associated with the milestone under discussion. It can be promoted to a task after review and has no effect on dependency ordering or progress before promotion.

**Container**

An issue that groups tasks or other containers. Ordinary containers organize work without imposing an execution order.

**Issue source**

The system that supplies the issues and observations for a plan.

**Frontier**

The open tasks with no incomplete prerequisites.

## Milestones and workstreams

A milestone marks a specific achievement. A workstream groups work that continues over time.

**Milestone**

A specific achievement with an optional target date and a formal end recorded by its close-milestone task. Acceptance requires its member work to be settled and any milestone-wide criteria to be satisfied.

**Workstream**

An ongoing grouping of related tasks with no formal start, close task, or acceptance criteria of its own. Its tasks can belong to milestones or remain unassigned.

Dependencies can connect tasks across workstreams. A workstream itself cannot block or be blocked, become a milestone child, or appear as an entry on the Taskalisk roadmap.

**Native milestone**

The GitHub milestone that defines which issues belong to the milestone.

**Milestone umbrella**

The GitHub issue that represents an enrolled milestone and gives maintainers a place to discuss its outcome and progress.

**Close-milestone task**

The task that records formal acceptance of a milestone and serves as its completion gate. It holds any milestone-wide acceptance criteria, including machine-checkable criteria that go beyond the checks on member tasks.

**Milestone view**

A generated presentation of a milestone’s observed state, such as its dependency graph or Kanban board.

## Completion

Completion distinguishes accepted work from an issue that was canceled.

**Completion evidence**

An observation or authorized attestation supporting a specific acceptance criterion or Definition of Done item.

**Settled task**

A task whose required completion evidence has been accepted, or whose cancellation has been explicitly accepted for the decision that depends on it.
