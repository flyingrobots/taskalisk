---
title: Issue sources
summary: Define a provider-neutral planning boundary for GitHub and additional issue sources.
type: decision
visibility: public
status: draft
created: 2026-12-02T00:01:09-08:00
related: [../decisions/0001-rust-issue-dag-contract.md, 0001-native-milestones.md]
---

# RFC 0003. Issue sources

## Summary

Taskalisk already reads through a Rust port with a separate GitHub adapter. Make that boundary usable by a second source so people can compile the same kind of plan for work tracked outside GitHub.

## Design proposal

A plan selects one issue source. The source supplies the issues, stable references, state, and provenance required to plan. Planning rules for dependencies, cycles, readiness, and ranking remain shared. An installation can compose compatible adapters for issue storage, trust evidence, review observations, milestones and writes. Each installation declares which adapter is authoritative for each capability.

Keep the GitHub experience and its existing frontmatter references compatible. Start by proving the boundary with a small second read-only source. A file or database fixture can expose hidden assumptions before a production adapter for Linear or Jira is selected.

## Technical design

Use the existing `Forge` read port, the separate `ForgeWrite` port and the recorded-observation adapter as starting points. The live CLI currently constructs `GhForge`. The interfaces still carry GitHub-shaped references, repository permissions, CODEOWNERS, and pull-request observations. Inventory each field as a core planning input, provider-specific trust evidence, or an optional capability before changing the contract. [Read port](../../crates/issue-dag-core/src/forge.rs) · [Write port](../../crates/issue-dag-core/src/edit.rs) · [Live CLI](../../crates/taskalisk/src/cli.rs)

Resolve references through the selected source to a stable issue identity. Preserve GitHub `owner/repo#123` behavior and introduce provider qualifiers only through a compatible, versioned contract. A provider policy must map trustworthy actor and evidence observations into the same planning admission rules. A provider that cannot observe required evidence yields an incomplete observation. An unsupported optional capability yields an explicit finding. Both outcomes stay distinct from an observed empty result.

Keep GitHub milestone publication in its adapter. One service can supply several capabilities. An issue source such as Linear could be paired with GitHub for review observations only if the configuration defines a verifiable association between issues and pull requests. If two adapters claim the same authority, refuse ambiguous configuration. Evaluate a versioned out-of-process extension interface for user-built adapters. The initial fixture can use the existing Rust interface while the wire format and isolation model are studied. Separate read credentials from write credentials, and keep trusted completion evidence distinct from an adapter’s unverified claims. A different source can eventually offer equivalent membership or publishing capabilities where they are supported. The initial read-only experiment excludes cross-provider dependencies, synchronization and writes.

## Verification and rollout

Start with a deterministic local file fixture feeding the shared planner. Compare its dependency edges, cycle findings, frontier and rank with the equivalent GitHub fixture under an explicit identity mapping and equivalent policy assumptions. Compare those observations while allowing provider IDs and receipts to differ. Exercise identical display IDs from different namespaces, a missing observation, and a provider with no review or milestone capability. Capture and replay the second source offline and verify the existing GitHub compatibility fixtures. Exercise duplicate authority, incompatible adapters, and an issue-to-review link that cannot be verified.

## Open decisions

Choose the first production source after the boundary is tested. Compare built-in Rust adapters with a stable subprocess protocol before committing to third-party packaging. Define discovery, compatibility negotiation, privileges, and which capabilities can be composed without compromising issue identity or auditability. Determine whether any new reference syntax belongs in the issue-dag format, its planning profile, or adapter configuration. Document the minimum evidence an adapter must provide before planning can be enabled.
