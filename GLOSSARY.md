# Taskalisk glossary

These terms distinguish how Taskalisk groups work, orders it and records its acceptance. The milestone and evidence terms describe the models proposed in the [RFCs](docs/rfc/README.md).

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

## Milestones

A milestone groups work toward an outcome that someone can accept.

**Native milestone**

The GitHub milestone that defines which issues belong to the milestone.

**Milestone umbrella**

The GitHub issue that represents an enrolled milestone and gives maintainers a place to discuss its outcome and progress.

**Close-milestone task**

The issue that represents acceptance of a milestone outcome. A dependent can wait on it as a completion gate.

**Milestone view**

A generated presentation of a milestone’s observed state, such as its dependency graph or Kanban board.

## Completion

Completion distinguishes accepted work from an issue that was canceled.

**Completion evidence**

An observation or authorized attestation supporting a specific acceptance criterion or Definition of Done item.

**Settled task**

A task whose required completion evidence has been accepted, or whose cancellation has been explicitly accepted for the decision that depends on it.
