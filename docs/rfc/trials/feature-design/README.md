# Feature-design workflow trial

The trial adapts the hand-built milestone umbrella and its generated graph
to a small Rust release scenario. The addresses under `trial/design`
identify synthetic issues in the preview. [Hand-built umbrella](https://github.com/flyingrobots/school/issues/426) · [Archived prototype](https://github.com/flyingrobots/taskalisk/issues/140#issuecomment-7236084100)

## What changed in review

A **candidate task** is a piece of proposed work. A **close-milestone
task** is the delivery gate for acceptance of the outcome. The milestone
groups that work around an achievement. A workstream could continue
across releases without adding a gate. The preview follows the ratified
v1 decisions on container scope and manual closure. The native milestone
binding and later gate semantics remain proposals in RFC 0001.
[Glossary](../../../../GLOSSARY.md) · [ADR 0009](../../../decisions/0009-native-milestones-are-observational.md) · [ADR 0012](../../../decisions/0012-keep-gates-acceptance-and-view-scope-narrow.md) · [RFC 0001](../../0001-native-milestones.md)

The first draft treated the rendered graph and release notes as enough
evidence to ask a maintainer to accept the milestone. In the simulated
review, the reviewer asked for separate evidence that acceptance becomes
stale when a member reopens and that replay gives the same explanation.
That requirement comes from RFC 0001's proposed acceptance policy. The
review produces two candidates, one to supply the verifier and one to
exercise the scenario. The close task now waits for the scenario and the
notes. Rendering and writing notes remain eligible while the verifier
is missing. [Acceptance policy and trial](../../0001-native-milestones.md#first-acceptance-policy)

| Evidence item | Evidence mode and result |
| --- | --- |
| The preview emits a parseable dependency graph | Existing machine verifier. The repository's pinned Mermaid CLI check parsed both emitted diagrams. |
| Reopening a settled member makes a previously accepted milestone gate stale, and replay gives the same reason | Missing machine verifier. Candidate #6 supplies the verifier and #7 runs it. The compiled edge #6 → #7 holds the scenario and, through #4, milestone acceptance. The trial verifies this dependency. The proposed gate behavior needs its own implementation and evidence. |
| The release outcome satisfies the milestone basis | Human attestation. An authorized maintainer must acknowledge the agreed revisions and scope in #4 after the evidence task and the release notes finish. The offline trial supplies no attestation. |

## Reproduce the preview

From the repository root, run the following against the two committed input
bundles. Use the Mermaid CLI and browser versions from the test workflow
when checking the emitted files. [Pinned test workflow](../../../../.github/workflows/test.yml)

```bash
preview_dir=$(mktemp -d)
for stage in before-review after-review; do
  taskalisk plan --offline --from-bundle \
    "docs/rfc/trials/feature-design/$stage.json" --emit-mermaid \
    > "$preview_dir/$stage.jsonl"
  jq -r 'select(.event == "rendering" and .format == "mermaid") | .text' \
    "$preview_dir/$stage.jsonl" > "$preview_dir/$stage.mmd"
  jq -c 'select(.event == "frontier_node") | [.rank, .id]' \
    "$preview_dir/$stage.jsonl"
  jq -c 'select(.event == "edge") | [.from, .to]' "$preview_dir/$stage.jsonl"
done
python3 scripts/check_mermaid.py "$preview_dir"
```

| Bundle | Open tasks | Ranked frontier | Compiled edges |
| --- | ---: | --- | --- |
| [Before review](before-review.json) | 4 | #2, #3 | #2 → #4, #3 → #4, #4 → #5 |
| [After review](after-review.json) | 6 | #2, #6, #3 | #2 → #7, #3 → #4, #4 → #5, #6 → #7, #7 → #4 |

The revised evidence-path check fails on the first graph because #6 → #7
and #7 → #4 are missing. It passes on the revised graph, with #3 on both
frontiers. The real backlog's retained observation record replayed with
the same 23 open tasks, 19 ranked frontier entries, and dependency edges
as the live compile. That comparison uses the same retained observations
and can be repeated offline. Both previews and the replay ran with GitHub
and Git executables absent from `PATH`. [Live capture and replay contract](../../../decisions/0001-rust-issue-dag-contract.md)

## Tracker proposal held for approval

The [tracker proposal](tracker-proposal.json) lists every operation in
order. Issue creation reserves numbers using the listed titles, labels,
and temporary body. The remaining operations replace each temporary body
with the complete body at its JSON Pointer in the revised bundle. Resolve
every synthetic address through the numbers allocated in the first pass,
including addresses in the frontmatter and prose, before replacing a body.
The payload holds all writes for approval. A real publication must name
its target repository and have approval for both the number reservation
and the resolved body writes. [Revised bodies](after-review.json)

| Proposed operation | Issue or field changes | Basis and acceptance |
| --- | --- | --- |
| Reserve a milestone umbrella, #1 | Title **Rust release pilot**, label `milestone`, kind `container`, children #2, #3, #4, #6, #7 | Record the planned achievement and include the accepted children. The umbrella supplies no prerequisite edges. |
| Promote rendering candidate, #2 | Title **Render the preliminary milestone graph**, task, no prerequisites | Emit Mermaid from the declared issue graph and check that it parses with the existing verifier. |
| Promote notes candidate, #3 | Title **Draft release notes**, task, no prerequisites | Provide the release changes and migration notes for the maintainer to review. |
| Promote close-task candidate, #4 | Title **Close the milestone after human acceptance**, task. Replace draft prerequisite #2 with #7 and keep #3. | The maintainer attests to the retained acceptance basis after the evidence and notes are available. |
| Promote release candidate, #5 | Title **Cut the Rust release**, task outside this pilot, blocked by #4 | Cut the release after the prerequisite closes. |
| Promote verifier candidate, #6 | Title **Add a verifier for stale milestone acceptance**, task, no prerequisites | Provide a check that records the relevant member transition and verifies that live evaluation and replay explain the stale gate. |
| Promote verification candidate, #7 | Title **Verify acceptance invalidation and offline replay**, task, blocked by #2 and #6 | Run the simulated reopened-member scenario in an isolated fixture. Retain its recorded basis and the two matching explanations. |

The proposed milestone membership is the five children listed under #1.
The current Taskalisk write contract supports authoring issue bodies and
explicit edges with approval. A future RFC 0001 publication could add
the proposed native milestone creation and membership operations once
that capability exists and is separately approved. The JSON lists those
operations apart from the v1 issue writes. The trial produced only
the two local previews. [Propose, then apply](../../../../skills/taskalisk/SKILL.md#workflow)

## First implementation task

**Build a draft-only feature-design rehearsal.** Compose the existing
domain-modeling and grilling workflows to persist a candidate list,
link requirement revisions, propose evidence prerequisites, and invoke
Taskalisk's offline compiler. Its acceptance test runs the two-stage
review above, leaves #3 eligible, and emits the pending tracker operations
for approval. Decide the skill's packaging and verifier discovery after
this rehearsal.
