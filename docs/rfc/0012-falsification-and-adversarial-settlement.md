---
title: Falsification and adversarial settlement
summary: Give an independent falsifier the job of finding counterexamples to a task's claimed result before and after it settles.
type: proposal
status: draft
visibility: public
created: 2026-12-05
related:
  - flyingrobots/taskalisk#263
  - flyingrobots/taskalisk#240
  - flyingrobots/taskalisk#261
---

# RFC 0012 · Falsification and adversarial settlement

**Editor's Edition — ENHANCE; approve as revised.** Adopt adversarial verification and truth maintenance, but reject the claim that a surviving mutant necessarily disproves the product's invariant. It may instead disprove the adequacy of the cited test. Bind challenges to approved contracts and evidence, and preserve historical settlement when current applicability changes.

## Contents

This RFC is long, so this list routes to each part; the executive summary gives the conclusion first.

- [Topic map](#topic-map)
- [Executive summary](#executive-summary)
- [Summary](#summary)
- [Design proposal](#design-proposal)
  - [Roles and independence](#roles-and-independence)
  - [Falsification contract and record](#falsification-contract-and-record)
  - [What a challenge proves](#what-a-challenge-proves)
  - [Settlement and truth maintenance](#settlement-and-truth-maintenance)
  - [Merge and publication boundary](#merge-and-publication-boundary)
- [MUST / SHOULD / COULD / DON'T](#must--should--could--dont)
- [Verification and rollout](#verification-and-rollout)
- [Decisions formerly open](#decisions-formerly-open)
- [SENSEI WISDOM™](#sensei-wisdom)
- [COOL IDEAS™](#cool-ideas)
- [Appendix A. Glossary](#appendix-a-glossary)
- [Appendix B. Prior art](#appendix-b-prior-art)

Each section opens with its point and closes with its conclusion, so a reader can stop after any paragraph.

## Topic map

The proposal has four branches: who does the work, what a challenge records, what a finding proves, and how current truth is maintained without rewriting history. Figure 1 shows them.

```mermaid
mindmap
  root((Adversarial settlement))
    Roles
      Builder submits a candidate
      Falsifier challenges claims
      Evaluator applies the contract
      Adjudicator resolves disputes
    Falsification record
      Subject and contract pins
      Scope, method and budget
      Typed result
    What a finding proves
      Counterexample refutes
      Surviving mutant challenges the test
      Bounded-clean is not proof
    Truth maintenance
      Historical judgments are immutable
      Current applicability is derived
      Stale, contested and unknown hold admission
```

_Figure 1. The four branches of the proposal (conceptual). A falsifier's findings feed a settlement evaluator, and history is never rewritten when current applicability changes._

The rest of the RFC develops each branch in this order.

## Executive summary

Adopt an independent falsifier and truth maintenance on top of the settlement model of #263, and treat every finding by what it actually demonstrates. A builder submits a candidate; it never certifies its own work. A falsifier, launched with verifiable independence, searches within a declared scope and budget. The settlement evaluator applies the approved contract to the evidence, and only applicable verified satisfaction admits dependent work. A surviving mutant disproves the adequacy of the cited test, not necessarily the product's invariant. Historical settlement receipts stay immutable; a later change can make them stale for the current basis without rewriting them. The first slice records falsification results and binds roles through trusted provenance, with no change to frontier semantics until #263 ships.

The recommendation is to approve this edition as revised and build the first slice after #263's settlement contract exists.

## Summary

The proposal separates building, challenging and judging a result. A minion submits a candidate for settlement; it does not certify its own work. An independent falsifier searches for counterexamples, missing cases, weak witnesses and invalid assumptions. The settlement evaluator applies the approved Definition of Done to applicable evidence. Failure to discover a counterexample is not a universal proof.

This RFC depends on #263 for the acceptance contract, evidence classes and settlement evaluator. It defines adversarial evidence and the interface for truth maintenance, not a competing settlement calculus. #240 and #261 remain related planning and challenge work. Baker Street, including the Moriarty falsification pass, supplies an existing operational precedent. The desired behavior is a derived frontier, not GitHub closure as an authority on truth.

In short: the frontier is derived from judged evidence, and the falsifier's job is to find where that evidence is wrong.

## Design proposal

The design defines four roles, a falsification record, the consequence of each kind of finding, and how settlement stays truthful over time. Figure 2 shows the roles in one settlement cycle; the subsections specify each part.

```mermaid
sequenceDiagram
    participant B as Builder
    participant S as Evidence store
    participant F as Falsifier
    participant E as Settlement evaluator
    participant A as Adjudicator
    B->>S: Submit immutable candidate and supporting evidence
    F->>S: Read approved contract, candidate and builder evidence
    F->>F: Search within declared scope and budget (sandboxed)
    F->>S: Append typed result and reproduction artifacts
    E->>S: Read contract, evidence and challenges for the exact basis
    E->>S: Append deterministic judgment with derivation, or unknown or conflict
    opt Policy or evidence dispute
        A->>S: Append recorded decision or approved contract revision
    end
```

_Figure 2. One settlement cycle (conceptual). Every role appends to the evidence store; none overwrites another's record, and the falsifier never changes the contract or the subject._

The sequence holds for every obligation; risk policy decides when the falsifier step is required.

### Roles and independence

Four roles take part, and independence is proven by the execution record, never asserted. Table 1 lists each role's objective and output.

| Role | Objective | Output |
| --- | --- | --- |
| Builder | Establish the desired outcome | Immutable candidate and supporting evidence |
| Falsifier | Challenge claims and witness adequacy within a declared scope and budget | Reproducible counterexamples, coverage challenges, inconclusive or bounded-clean searches |
| Settlement evaluator | Apply the approved contract and evidence policy | Deterministic judgment with a derivation, or explicit unknown/conflict |
| Adjudicator, when needed | Resolve a policy or evidence dispute within delegated authority | Signed/recorded decision or approved contract revision; never an overwritten historical judgment |

_Table 1. The roles in adversarial settlement. Only the evaluator produces a judgment, and the adjudicator decides disputes without overwriting history._

Independence is a property of the execution and authority record, not a field asserted by an agent. Record distinct invocation and context identities, roles, candidate/contract pins, trusted launcher identity, tool/model version, authorized input set and relevant provenance. A falsifier may read the same approved requirements and candidate, and inspect the builder's evidence as a claim to challenge; it must not inherit the builder's private working context or approval authority. Use independent fresh-context review for required falsification. The same underlying model family can satisfy process separation; it is not proof of independent error distributions. A human reviewer may provide a machine-verifiable attestation under policy, which establishes that a judgment was made, not that the underlying software theorem was proved.

No builder-produced record may self-declare independent status. A deterministic evaluator is a trusted checker, not a third language model vote. Roles may share infrastructure, but builder/falsifier roles for a candidate must be distinct where independent review is required. A falsifier may not alter the accepted contract, subject or evidence store. It has only sandboxed, least-privilege verification access.

Independence therefore rests on trusted launch provenance and separate contexts, and every role is limited to its own output.

### Falsification contract and record

A search runs under an approved scope, and its record says exactly what was searched and what came of it. Before a search, approve a scope appropriate to the obligation and its risk. Ordinary regression checks may not need a separate falsification pass; security boundaries, distributed authority, irreversible data changes and critical determinism invariants should require one by policy. A bounded search cannot lower required verification standards. The acceptance evaluator, not the builder, determines whether the declared search satisfies a required procedure. Table 2 lists the record's fields.

| Field | Required contents |
| --- | --- |
| Identity | Versioned search ID, invocation and trusted role/independence evidence |
| Subject | Repository stable identity, immutable revision/artifact digest, contract digest and environment/input basis |
| Claims | Exact obligation IDs, proposition and expected evidence strength |
| Scope and method | Allowed inputs, files, environment, mutation operators, seeds, toolchain, reproducibility recipe, exclusions |
| Budget | Time/attempt/resource limits; actual usage and termination reason |
| Observations | Inputs, commands or verifier identities from trusted policy, observed output and digest references |
| Findings | Typed challenge, claimed consequence, counterexample or reproduction artifact, applicable scope |
| Result | Counterexample, witness inadequacy, not reproduced, clean within bounds, inconclusive, interrupted, or unavailable |

_Table 2. The falsification record. Pinning the subject, contract and budget makes every result replayable and bounds what a clean search can claim._

Distinguish a confirmed counterexample from a suspicion. An unavailable reproduction environment is not `not_reproduced`; an exhausted or interrupted search is not a successful clean search. A clean completed search states what was searched and the limits of that conclusion. Store exact evidence and verdicts in append-only Parley records; public PR comments link to redacted projections, not private logs or authority material.

A falsification result is evidence only within its recorded scope, and the record keeps it that way.

### What a challenge proves

Each kind of finding has a specific, limited consequence for settlement. Table 3 maps findings to consequences; the key distinction is between refuting a proposition and refuting a test's adequacy.

| Finding | Settlement consequence |
| --- | --- |
| Reproduced violation of an approved invariant on the exact candidate | Refute that proposition within the demonstrated domain |
| A test claimed to detect removal of a behavior still passes after a valid non-equivalent mutation shown to remove or alter that specific claimed behavior | Refute the test adequacy claim; withhold the obligation's required evidence if that test was its only witness |
| Mutant killed | The particular mutant was detected; no universal coverage or correctness claim |
| Mutation equivalent, invalid, not built, or environment unavailable | Inconclusive or out of scope; never a surviving-mutant finding |
| Review hypothesis or unverified allegation | Record pending challenge; apply explicit risk-based hold policy, not an automatic confirmed refutation |
| Prior finding against a different revision | Retain historically; applicability requires revalidation or an approved equivalence witness |
| Applicable evidence conflicts | Contested; hold dependent admissions until the trusted evaluator or adjudicator resolves the conflict |

_Table 3. The settlement consequence of each kind of finding. A surviving mutant withholds evidence; only a reproduced violation refutes the proposition._

Mutation runs use isolated copies and explicitly identified derivatives of the subject. They cannot publish or modify the canonical branch and their results cannot be confused with tests of the unmutated subject. A passing test on a mutant does not prove that the original implementation is wrong. A valid counterexample must include an observation, applicability check and reproduction (or a trusted verifier's equivalent witness); an agent's text alone is not a refutation.

A challenge proves no more than its reproduction shows, and an agent's prose alone proves nothing.

### Settlement and truth maintenance

Historical judgments are immutable facts, and current satisfaction is derived separately for the basis that matters now. The settlement judgment is a historical immutable fact: a specified evaluator and policy accepted or refused a specified candidate using specified evidence. Current satisfaction is a separate derived judgment about the required basis. Do not mutate a historical `verified` receipt into `refuted` or `stale`. Append an invalidation, challenge, superseding judgment or new applicability evaluation, with cause and scope.

The canonical settlement model belongs to #263. This RFC requires it to distinguish the projected states in Table 4.

| Projection | Meaning |
| --- | --- |
| Unproven | The required obligation has not been established |
| Supported | Some applicable support exists, but the acceptance predicate has not passed |
| Verified | Approved predicate holds for the exact candidate, contract and basis |
| Refuted | Applicable, validated counterexample defeats the proposition |
| Stale | Previously relevant evidence cannot presently be shown applicable to the required basis |
| Contested | Applicable evidence conflicts without a resolved authoritative judgment |
| Unknown | A required observation, verifier or applicability check is unavailable |

_Table 4. Projected settlement states the evaluator must distinguish. Only Verified satisfies a dependent's admission._

These labels need not be one mutually exclusive storage enum: proof applicability, conflict and knowledge completeness are separate dimensions. The evaluator determines precedence for the displayed judgment and retains all relevant evidence; for admission, only applicable verified satisfaction counts. Do not conflate unknown with false. Figure 3 shows typical movements of the displayed projection.

```mermaid
stateDiagram-v2
    [*] --> Unproven
    Unproven --> Supported: applicable support recorded
    Supported --> Verified: approved predicate passes on the exact basis
    Verified --> Stale: relevant basis changes
    Stale --> Verified: applicability re-established
    Verified --> Refuted: validated counterexample
    Supported --> Contested: conflicting applicable evidence
    Contested --> Verified: evaluator or adjudicator resolves
    Contested --> Refuted: evaluator or adjudicator resolves
    Unproven --> Unknown: required observation unavailable
    Unknown --> Unproven: observation available again
```

_Figure 3. Typical movements of the displayed projection (conceptual). It simplifies: the projections are not one exclusive enum, and each movement appends a record rather than editing an earlier judgment._

A change may invalidate current availability or proof, not historical completion. A pinned release remains supported by its own evidence unless that evidence or release applicability is invalidated; a new unrelated commit is not automatically a refutation. First use conservative invalidation over the affected declared requirement/evidence cone when a relevant basis changes, including contract version, delivery, verifier policy or dependencies. If impact cannot be bounded soundly, hold the affected scope. Invalidation triggers a new plan evaluation (RFC 0009). A dependent already executed historically remains historical; its current relied-on capability may require re-verification or an approved remediation task. Do not reopen all historical GitHub issues automatically. Report both loss of satisfaction and resulting frontier contraction/expansion explicitly.

Truth maintenance appends new judgments and lets the frontier contract, while every earlier judgment stays as it was recorded.

### Merge and publication boundary

Settlement evidence must apply to what is actually merged, and it never authorizes a merge or release by itself. Pre-merge evidence must apply to the actual merge candidate or have a trusted equivalence/merge-queue witness. Settlement of an implementation obligation does not prove that a release is available. If policy requires main-branch or release verification, collect it after the corresponding effect and before final delivery satisfaction. The protected publisher and claim authority still govern merge/publish; a falsification or settlement receipt does not independently authorize either. Closing as `completed` is a legacy observation under old profiles only. Under settlement-aware profiles GitHub closure can be a projection of settlement, never proof.

Authority to merge and publish stays with the protected publisher and claim authority.

## MUST / SHOULD / COULD / DON'T

These normative rules summarize the design in four strengths. They use MUST, SHOULD and COULD as a formal contract.

### MUST

The mandatory rules keep challenges bound, results distinct and history intact.

- Bind every challenge to immutable subject, approved contract, exact obligation and evidence basis; verify independence through trusted execution provenance.
- Distinguish confirmed counterexample, inadequate witness, bounded-clean, unavailable and inconclusive results; preserve conflicting evidence.
- Keep historical settlement immutable and derive current applicability separately; hold affected admissions when required satisfaction cannot be established.
- Respect authority boundaries, sandbox mutation/verification, retain reproducible evidence, and ensure proposed acceptance changes follow the approved intent-edit procedure.
- Evaluate with the same settlement engine that derives readiness; never permit a reviewer or builder to bypass a required obligation via prose or issue closure.

An implementation that breaks any of these is not adversarial settlement.

### SHOULD

The recommended rules scale falsification to risk and reuse existing practice.

- Require independent falsification for high-consequence obligations under risk policy; reuse Baker Street as the initial integration rather than inventing an unrelated review system.
- Maintain explicit dependency/evidence cones and targeted re-verification; retain conservative invalidation until narrower impact is demonstrated sound.
- Expose proof-strength and falsification coverage in RFC 0013/0017, including unsupported claims and budgets exhausted.
- Separate the acceptance policy from mutable candidate tests; when new regression tests are part of the task, independently validate their claimed coverage against the approved contract.

Departing from these needs a recorded reason.

### COULD

The optional extensions widen the search without changing its rules.

- Add mutation operators, property-based generation, deterministic race replay and periodic re-challenges of long-lived invariants.
- Use approved human adjudication for conflicting evidence or justified exceptions; record waivers as waivers, never counterfeit proofs.

Each extension keeps the same record and evaluator.

### DON'T

The prohibitions name the shortcuts that would turn settlement back into a vote.

- Do not equate no counterexample found, a surviving mutant, a model's agreement, or a green check with universal correctness.
- Do not allow a worker to impersonate an independent falsifier, change acceptance criteria to pass, or substitute stale evidence silently.
- Do not rewrite settled history, revoke unrelated immutable deliveries, or indiscriminately reopen issues when current applicability changes.

Each prohibited shortcut would let unverified claims satisfy dependents.

## Verification and rollout

The proposal is verified with offline fixtures and rolled out in three slices, none changing frontier semantics before #263 ships. Table 5 lists the fixtures and their required results.

| Fixture | Required result |
| --- | --- |
| Test claimed to catch removed behavior passes on a valid non-equivalent mutant | Adequacy challenge confirmed; required witness withheld, not automatic semantic refutation |
| Valid invariant counterexample on exact candidate | Refuted proposition with reproducible witness |
| Mutant killed, equivalent, failed to build or timed out | Distinct bounded-clean/inconclusive outcomes; no universal proof |
| Builder attempts to submit independent challenge | Refuse independence via trusted provenance, even if record schema validates |
| Same model, independently launched fresh contexts | Accept independence only if policy and recorded launch evidence hold |
| Older candidate or changed contract | Retain finding, mark non-applicable until verified against the new basis |
| Required observation unavailable / applicable conflicting evidence | Unknown / contested; neither satisfies dependent admission |
| Relevant dependency changes after settlement | Historical receipt unchanged; applicability stale, affected current gates held and plan revised |
| New unrelated commit, immutable pinned release still valid | Do not invalidate release merely because repository head moved |
| Offline replay of recorded candidate/challenge evidence | Same deterministic judgment; no rerunning LLM search or network calls |

_Table 5. Verification fixtures. Each runs offline and pins the distinction between refutation, inadequacy, inconclusive results and staleness._

First slice: versioned falsification records, trusted role binding and offline mutation/adequacy fixtures, with no changed frontier semantics until #263 ships. Second: evaluator integration and high-risk policy under opt-in settlement-aware planning, including stale/conflict handling and merge candidate basis. Third: targeted invalidation, approved remediation and periodic challenge. Mutation infrastructure is bounded to the evidence class used in the slice; broader fuzzing is separate work.

Each slice is independently mergeable, and the first changes no planning behavior.

## Decisions formerly open

The questions an earlier draft left open are now settled as follows. Independence is verified launcher provenance and separate context, not a self-asserted flag. Risk policy selects required challenges. The evaluator resolves machine-checkable conflicts; unresolved policy disputes go to an authorized adjudicator and stay held. Staleness has no arbitrary automatic expiry: it clears only when applicability is re-established or approved intent changes. Records are authoritative evidence; PR comments are projections. Retention follows referenced evidence roots (#262/RFC 0009), not receipt rotation alone.

No open decision remains in this RFC; the settlement model itself is decided in #263.

## SENSEI WISDOM™

The maintainer's closing reflection states the idea behind the design. Verification asks whether a claim is supported. Falsification asks whether it survives contact with reality. Settlement answers neither by counting votes. It applies a contract to evidence on a particular basis. Yesterday's sound judgment and today's valid counterexample can coexist without contradiction when their subjects or knowledge differ.

Judgments are about a basis, so new evidence adds to history rather than contradicting it.

## COOL IDEAS™

These ideas are candidates for later work, not part of this proposal's commitments.

- **Moriarty receipts:** make Baker Street challenges portable, replayable evidence rather than review comments lost in a thread.
- **Proof mutation score:** measure which explicitly non-equivalent mutants a contract detects; report coverage gaps without claiming universal correctness.
- **Counterexample minimization:** reduce a failing trace to the smallest reproducible witness, then propose an appropriately scoped regression task.
- **Epistemic time travel:** reconstruct what was accepted before a counterexample appeared, then explain exactly how the new observation changes applicability.

Each would build on the falsification record defined above.

## Appendix A. Glossary

The terms in Table 6 are used with these meanings throughout the RFC.

| Term | Meaning |
| --- | --- |
| Candidate | The immutable revision or artifact a builder submits for settlement |
| Falsifier | An independently launched role that searches for counterexamples and inadequate witnesses within a declared scope |
| Settlement evaluator | The trusted, deterministic checker that applies the approved contract to evidence (#263) |
| Counterexample | A reproduced observation that defeats an approved proposition on an applicable basis |
| Witness adequacy | Whether a cited test or check would actually detect the absence of the behavior it is claimed to cover |
| Bounded-clean | A completed search that found nothing within its declared scope and budget; not a proof |
| Applicability | Whether recorded evidence holds for the basis that is required now |
| Truth maintenance | Appending invalidations and new judgments so current satisfaction stays accurate while history is preserved |

_Table 6. Glossary. The distinctions between counterexample, witness adequacy and bounded-clean carry most of the design._

These definitions follow the settlement vocabulary that #263 will fix.

## Appendix B. Prior art

The proposal builds on practice already used in this repository rather than on external systems. Table 7 lists what it takes from each.

| Source | What this RFC takes |
| --- | --- |
| Baker Street review practice (fresh-context reviewers, the Moriarty falsification pass, mutation probes) | The operational precedent for independent challenge and for mutation probes that test whether a test would fail without its behavior |
| flyingrobots/taskalisk#263 settlement decision | The acceptance contract, evidence classes and settlement evaluator this RFC depends on |
| RFC 0009 planning and execution boundary | Re-evaluation of the plan when invalidation changes satisfaction |
| Parley receipts | Append-only, replayable records for falsification evidence |

_Table 7. Prior art. The design formalizes a review practice already in use instead of introducing an unrelated system._

No external publication is cited, so this RFC has no reference list.
