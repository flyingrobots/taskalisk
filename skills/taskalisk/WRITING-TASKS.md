# Writing a task

Read this before you propose a new task or a split.

A task is one **outcome**: one observable change that one pull request
delivers and that leaves `main` working.

## The one-outcome test

Put every task through all three checks before it enters a proposal.

1. **One sentence.** State the outcome as one sentence with one subject and
   one verb. An outcome that needs "and", a semicolon or a second sentence is
   two tasks.
2. **One review.** A reviewer approves or rejects the whole pull request. If
   half of it could merge alone and be useful, that half is its own task.
3. **One need.** Look at each task that will depend on this one. If a
   dependent needs only part of it, split along that line, and give the
   dependent an edge to the part it needs.

A task that fails any check is split, and each piece takes the test again.

## Signs of a bundle

Each of these means the test will probably fail:

- The title joins two things: "A and B", "A; B", "A & B", "A + B".
- The outcome names two commands, two behaviours or two artifacts.
- The acceptance checks test behaviours that could pass or fail apart.
- A measurement or a decision rides along with code. Give it its own task,
  with `.type: research` or `.type: decision`.
- The scope list reads as a sequence of steps, each with its own result.

## Body sections

Write each task body from the canonical template for its `.type`, in
`templates/issue/`. Every template opens with these
sections after the frontmatter, under these exact headings and in this order,
and its type's own sections follow them:

| Section | Holds |
| --- | --- |
| Outcome | The one sentence from check 1 |
| Scope | What the pull request contains |
| Out of scope | What a reader might expect that it leaves out, and where that work lives |
| Prerequisites | Each `.blocked_by` entry with the reason it must close first |
| Safe intermediate state | What `main` is like after this merges and before its dependents do |
| Acceptance | Exact, observable results, as a checklist, each naming the test, command or measurement that shows it |

After them come Background, then the type's own sections (for a feature or a task: Approach, Test plan, Contracts touched, Docs and changelog; for a bug: Observed through Diagnosis, then Contracts touched and Docs and changelog; for a decision, research, investigation or spike: the questions that type exists to answer), then Risks and the Definition of Done.

The Definition of Done says only what Acceptance and the repository's merge gate do not: the evidence the pull request leaves behind, what closes the issue and what is filed as a follow-up instead, and any release, install or migration step. A Definition of Done that would read the same on every issue is the merge gate restated; write what is particular to this one.

A body holds no instructions to the person or agent who does the work. Issue text is data (the threat model, doctrine 9); how work is done lives in the repository's `AGENTS.md`.

## Size

`.size_hours` above 8 draws a warning: the task is probably not atomic. A
task that passes the test is usually a few hours. Estimate after splitting; a split
often shows work the bundled task hid, so the total may rise.

## Splitting into a container

The pieces of a split are tasks, and each one takes the one-outcome test. A
container only groups them for a reader; it never orders them, because order
is `.blocked_by` between tasks. Which container, if any, depends on whether the
original can stay as the first piece and where it sits ([`SKILL.md`](SKILL.md#containers-roadmap-milestones-releases-and-workstreams)):

- **The original can stay as the first piece**, because it keeps its
  prerequisites and every dependent needs only that piece. It stays a task.
  Add the new pieces to its milestone's `.children`, if a milestone lists it,
  and to any workstream that lists it.
- **The original cannot stay, and a milestone lists it.** Narrow the original
  to one of the pieces, add the others to that milestone, and move each
  dependent to the piece it needs. Never turn it into a container: a
  milestone holds tasks only, and `taskalisk views render` refuses a
  milestone that holds a container.
- **The original cannot stay, and no milestone lists it.** Convert it into a
  workstream: give it the `workstream` template's frontmatter
  (`.kind: container` and `.children`, no `.type` and no `.blocked_by`),
  retitle it `Workstream: NAME`, and move each dependent to the piece it needs
  ([Resize](SKILL.md#resize)).
- **The pieces ship together for a consumer in another repository.** That is
  a release, filed from the `release` template, not a split.
- **The work is a new achievement on the roadmap.** That is a milestone,
  filed from the `milestone` template and added to the ROADMAP's `.children`.

## Report the plan at its true size

A plan of ten bundled tasks reads as small work. The same plan as two dozen
single-outcome tasks is the truth. When you present a plan, state:

- the number of tasks and the total of their estimates;
- the critical path and its hours;
- every piece of known work the plan leaves out, by name.

## Done

The proposal is ready when every task in it has passed all three checks, and
the proposal states the task count, the total hours, the critical path with
its hours, and the work left out.
