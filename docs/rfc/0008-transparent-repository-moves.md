---
title: Transparent repository moves
summary: Preserve Taskalisk graphs across verified GitHub repository renames and transfers.
type: decision
audience: Taskalisk maintainers and operators
visibility: public
status: draft
created: 2026-12-03T16:26:19-08:00
related: [flyingrobots/taskalisk#204, ../decisions/0001-rust-issue-dag-contract.md, 0003-issue-sources.md, ../adr/0016-transparent-repository-moves.md]
---

# RFC 0008. Transparent repository moves

Taskalisk should compile the same work graph after a verified GitHub repository rename or transfer, even when issue bodies still use the old name. The proposal adds a read-only diagnostic, an operator-approved alias and a replayable planning profile. It describes a rollout for [Transparent Repository Moves](https://github.com/flyingrobots/taskalisk/milestone/1).

The accepted decision and rollout gates are in [ADR 0016](../adr/0016-transparent-repository-moves.md). This RFC preserves the proposal and the alternatives considered.

## Contents

The proposal starts with the operator experience, then defines the evidence needed to make that experience safe and reproducible.

- [Summary](#summary)
- [Design proposal](#design-proposal)
- [Technical design](#technical-design)
- [Verification and rollout](#verification-and-rollout)
- [Open decisions](#open-decisions)
- [References](#references)

Start with the summary for the recommended design and alternatives.

## Summary

Use a verified alias from the old repository name to the current name. The alias binds both names to one GitHub repository ID, which is the numeric identity supplied by GitHub. Operators approve the alias and destination scope once. Existing issue bodies can keep their references.

```mermaid
mindmap
    moves((Repository moves))
        Detect
            Discover names in the graph
            Report changes in doctor
        Verify
            Match repository identity
            Check destination scope
        Plan
            Resolve canonical issue references
            Retain inputs for replay
        Roll out
            Capture a baseline
            Compare both graphs
```

_Figure 1. The four parts of a verified repository move. Operators approve the identity and scope before planning uses the new name._

GitHub redirects old repository links after a transfer.[^github-transfer] Taskalisk currently uses the qualified address `owner/repo#N` as an issue reference. It reports an issue returned at a different address as transferred and checks that each issue's `.id` names the issue itself. The planned moves from `flyingrobots/taskalisk` and `flyingrobots/issue-dag` to the `taskalisk` organization provide a concrete test.[^frontmatter]

| Option | Benefit | Cost |
| --- | --- | --- |
| Verified aliases, recommended | Existing issue bodies continue to work, including cross-repo references | Requires trusted alias input and a replayable planning profile |
| Rewrite each issue body | Works with current evaluators once every reference is updated | Requires writes across repos and can miss closed prerequisites or external references |
| Follow redirects automatically | Needs little operator setup | A redirect alone cannot establish prior identity or authorize a new owner |
| Replace issue references with provider IDs | Could make names incidental throughout the stack | Changes frontmatter, output and interoperability contracts across issue sources |

_Table 1. Repository move options. Verified aliases preserve existing issue bodies and make the approval boundary explicit._

Keep a rewrite available as a separate migration option for consumers that require canonical strings in stored issue bodies.

## Design proposal

Give operators one workflow for discovery and one for adoption. A redirect is evidence that an address changed. A previously recorded repository ID and an explicit approval are what allow Taskalisk to interpret the old name under the new address.

Run `taskalisk doctor` before the move to record the canonical names and repository IDs in scope. Run it again after the move to compare that evidence with current observations. It should enumerate the home repository and names found in issue references, including closed prerequisites and cross-repo container membership. Local Git remotes can add observations. The GitHub adapter remains the source of GitHub repository identity. Discovering names in issue text does not grant permission to fetch bodies or inspect repos outside the operator-approved discovery scope.

The diagnostic should report the original name, current name, expected and observed IDs when available, and affected issue fields. It should distinguish a verified move from a redirect with missing prior evidence, an unavailable destination and a name now bound to a different repository. The report can propose an alias for an operator to approve. It changes no issue body or live setting.

Once adopted, the alias applies to the home name, explicit roots and the `.id`, `.blocked_by` and `.children` values in the admitted graph. Plans display canonical issue addresses and retain the authored reference as provenance. Old and new names for the same issue collapse to one node before cycle detection, readiness, ranking and dispatch selection. A transfer of a single issue outside its verified repository remains subject to the current transferred-issue rule.

Enroll the planning scope before resolving the home name. Store the baseline's effective owner and repository grants in operator-approved settings. With the alias-capable profile, a move or a fresh clone at the new address never recomputes the implicit home-owner grant. An operator must explicitly grant the canonical destination repository before Taskalisk can fetch its issues. Other repositories under either owner keep only the access given by the recorded grants or an explicit policy amendment.

The destination must independently pass editor trust and review attribution rules. Dispatch and writes also require current destination authorization, branch rules and execution scope. Repository identity continuity preserves references. Authority comes from the destination's current policy.

## Technical design

Apply repository aliases as an explicit input to evaluation. The GitHub adapter supplies identity observations. The planner uses the same admitted mapping for live evaluation and replay.

```mermaid
flowchart LR
    storedReference[Stored issue reference] --> historicalName{Enrolled historical name?}
    historicalName -->|No| existingRules[Use existing resolution rules]
    historicalName -->|Yes| aliasApproved{Active approved alias?}
    aliasApproved -->|No| unresolvedReference
    aliasApproved -->|Yes| repositoryVerified{Repository ID and scope verified?}
    repositoryVerified -->|No| unresolvedReference[Report unresolved reference]
    repositoryVerified -->|Yes| canonicalAddress[Resolve canonical address]
    canonicalAddress --> issueVerified{Issue belongs to verified repository?}
    issueVerified -->|No| unresolvedReference
    issueVerified -->|Yes| canonicalGraph[Compile canonical graph]
    canonicalGraph --> replayInputs[Capture inputs for offline replay]
```

_Figure 2. Issue resolution with an approved repository alias. An identity or scope failure leaves the reference unresolved._

The initial alias record should carry the provider, historical qualified repo name, expected repository ID, approved canonical name and whether resolution is active or quarantined. Store it in operator-approved settings. Treat the baseline and the new observation as evidence, and the active alias record as authorization to interpret the historical name. Check the proposed target directly on each fresh live run, including its current address and ID. If the old name now resolves to a different repository, fail closed and report the collision. Handle repeated moves by approving each historical name directly against the latest canonical name and the same repository ID. Reject ambiguous mappings and alias chains in the initial version.

When the operator disables a move, keep the historical name and its repository ID quarantined. Graph resolution refuses that name even if a replacement repository has the same issue number and lies within the read scope. Restore an alias only after verifying the original repository identity and destination grant. A former historical name may be released for reuse through a separate operator-approved migration after checking and removing historical references. Before that, scope admission must preserve the quarantine, including when the operator tries to use an older planning profile through the same Taskalisk deployment.

This paragraph records the proposal's persistent quarantine model. For alias removal and rollback during the accepted rollout, follow [ADR 0016](../adr/0016-transparent-repository-moves.md#delivery-and-release-gates).

Normalize an issue number within the verified repository only. Check that the fetched issue has the expected number, belongs to the verified repository and is an issue rather than a pull request. Run discovery, trust and graph admission against canonical references while retaining authored strings. Normalize once at the planning boundary so diagnostics, edit previews, linked PR evidence and preflight agree about node identity. A write or dispatch path that cannot consume that verified identity must refuse aliased inputs until its contract supports them. Active claims need explicit migration or settlement before the coordinator restarts. Alias resolution by itself does not transfer a lease.

The planning profile determines how references are interpreted. Add an explicit alias-capable profile under [ADR 0001](../decisions/0001-rust-issue-dag-contract.md), while preserving the old profiles and the issue-dag/2 syntax. Capture the selected profile, approved alias and quarantine inputs, the enrolled read scope and the repository ordering keys used by the run, old and current identity observations, canonical issue observations, and any unresolved evidence used by the evaluation. Replay consumes those retained inputs offline and reports missing inputs or unsupported identities. Preserve old capture artifacts as written.

Preserve order under a move by enrolling the baseline repository name as a stable ordering key for the repository ID. Use that name with the issue number wherever canonical text previously broke rank or critical-path ties. Unenrolled repositories use their canonical names. Resolve semantic graph identity separately, and refuse conflicting ordering keys among distinct graph members. Run both sides of the comparison with the same enrollment and profile. Edges, readiness, ranking and batch decisions should agree under the address mapping when trust, state and resource inputs are equivalent. Report differences caused by a change in destination policy separately.

Before implementation, check whether the current observation bundle, evaluation record and finding schemas can represent the evidence. Introduce versioned schema changes where the existing formats are insufficient. This keeps the frontmatter format tool-neutral and lets each evaluator declare exactly what it understands.

## Verification and rollout

Prove the read-only path first. Move the live repositories only after operators can capture a baseline and run the alias-capable planner on a nonproduction move.

| Stage | Taskalisk work | Evidence to advance |
| --- | --- | --- |
| 1. Detect | Add repository identity observations and a read-only `doctor` move report | A fixture covers unchanged names, a verified move, a redirect with missing prior identity, an unavailable destination and old-name reuse. Evidence includes a repository found only through a closed cross-repo prerequisite. |
| 2. Plan | Add the approved-alias profile and canonical graph admission | Equivalent trust and graph inputs produce the same edges, cycles, rank, frontier and batch under the identity mapping. Equal-rank tasks in different repos with a shared hold keep the same batch winner. Test mixed spellings, single-issue moves and conflicting aliases. For a moved home, check previously granted repos and prove that ungranted repos under the new owner remain unread. |
| 3. Replay and enforce | Retain the observations, support offline replay and verify execution boundaries | Live and offline outcomes agree for successful and refused moves. Replay both sides of the equal-rank shared-hold fixture and confirm the same batch winner under the address mapping. Existing records reproduce under their original profiles. Missing evidence fails. Disabling an alias after name reuse leaves the replacement issue unread and unresolved. Trust, PR checks, write admission and claim handling use the canonical destination or refuse the operation. |
| 4. Exercise the cutover | Capture a baseline, rehearse a repo move, then move Taskalisk and issue-dag if authorized | Compare the rehearsal with baseline under the same identity mapping. For each authorized live move, verify the destination rules and scope, compare the DAG and run read-only preflight before resuming dispatch. |

_Table 2. Delivery order and evidence gates. Each stage gives the next stage a reproducible input._

Implementation tasks should be created in the milestone after the proposal is reviewed, with stages 2 through 4 depending on the evidence they consume. At cutover, pause dispatch and settle active claims. Keep the baseline, alias approvals and comparison receipts. On disagreement, quarantine affected names and keep dispatch paused. Resume dispatch only after a fresh successful comparison and read-only preflight. Read-only diagnostics remain available during quarantine.

The first live cutover is complete when Taskalisk compiles and replays the same work graph using the existing issue bodies and fresh destination policy.

## Open decisions

The proposal raised three questions about how operators share alias approvals and how clients consume canonical output. ADR 0016 records the accepted rollout policy.

| Question | Proposed default |
| --- | --- |
| Where should team-wide alias approvals live? | Start with trusted operator settings. Add a shared source only with a defined review and trust boundary. |
| How should output consumers correlate pre-move and post-move results? | Emit canonical references in plans and expose authored aliases and resolution evidence in diagnostics and capture. Add a stable public issue field only if comparison clients need it. |
| How should claims spanning a cutover be handled? | Require settlement before resuming dispatch. Add identity-preserving claim migration separately if an operator needs to move with live claims. |

_Table 3. Choices to settle before the new profile controls work. Each default keeps the first rollout small enough to verify._

The core acceptance condition is unchanged by these choices. A verified move preserves graph meaning and keeps destination authorization explicit.

## References

The references anchor the proposal in GitHub's transfer behavior and Taskalisk's current reference rules.

[^github-transfer]: [1] GitHub, “Transferring a repository,” GitHub Docs. [Online]. Available: [repository transfer documentation](https://docs.github.com/en/repositories/creating-and-managing-repositories/transferring-a-repository). Describes redirects and the effect of reusing the old location.
[^frontmatter]: [2] Taskalisk, “Frontmatter model,” issue-dag/2. [Online]. Available: [References](../frontmatter-model.md#references). Defines qualified issue references and current transfer handling.

The proposal changes how an explicitly approved move is interpreted while preserving the existing reference syntax.
