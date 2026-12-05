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

## Summary

A minion submits a candidate for settlement; it does not certify its own work. An independent falsifier searches for counterexamples, missing cases, weak witnesses and invalid assumptions. The settlement evaluator applies the approved Definition of Done to applicable evidence. Failure to discover a counterexample is not a universal proof.

This RFC depends on #263 for the acceptance contract, evidence classes and settlement evaluator. It defines adversarial evidence and the interface for truth maintenance, not a competing settlement calculus. #240 and #261 remain related planning and challenge work. Baker Street, including the Moriarty falsification pass, supplies an existing operational precedent. The desired behavior is a derived frontier, not GitHub closure as an authority on truth.

## Design proposal

### Roles and independence

| Role | Objective | Output |
| --- | --- | --- |
| Builder | Establish the desired outcome | Immutable candidate and supporting evidence |
| Falsifier | Challenge claims and witness adequacy within a declared scope and budget | Reproducible counterexamples, coverage challenges, inconclusive or bounded-clean searches |
| Settlement evaluator | Apply the approved contract and evidence policy | Deterministic judgment with a derivation, or explicit unknown/conflict |
| Adjudicator, when needed | Resolve a policy or evidence dispute within delegated authority | Signed/recorded decision or approved contract revision; never an overwritten historical judgment |

Independence is a property of the execution and authority record, not a field asserted by an agent. Record distinct invocation and context identities, roles, candidate/contract pins, trusted launcher identity, tool/model version, authorized input set and relevant provenance. A falsifier may read the same approved requirements and candidate, and inspect the builder's evidence as a claim to challenge; it must not inherit the builder's private working context or approval authority. Use independent fresh-context review for required falsification. The same underlying model family can satisfy process separation; it is not proof of independent error distributions. A human reviewer may provide a machine-verifiable attestation under policy, which establishes that a judgment was made, not that the underlying software theorem was proved.

No builder-produced record may self-declare independent status. A deterministic evaluator is a trusted checker, not a third language model vote. Roles may share infrastructure, but builder/falsifier roles for a candidate must be distinct where independent review is required. A falsifier may not alter the accepted contract, subject or evidence store. It has only sandboxed, least-privilege verification access.

### Falsification contract and record

Before a search, approve a scope appropriate to the obligation and its risk. Ordinary regression checks may not need a separate falsification pass; security boundaries, distributed authority, irreversible data changes and critical determinism invariants should require one by policy. A bounded search cannot lower required verification standards. The acceptance evaluator, not the builder, determines whether the declared search satisfies a required procedure.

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

Distinguish a confirmed counterexample from a suspicion. An unavailable reproduction environment is not `not_reproduced`; an exhausted or interrupted search is not a successful clean search. A clean completed search states what was searched and the limits of that conclusion. Store exact evidence and verdicts in append-only Parley records; public PR comments link to redacted projections, not private logs or authority material.

### What a challenge proves

| Finding | Settlement consequence |
| --- | --- |
| Reproduced violation of an approved invariant on the exact candidate | Refute that proposition within the demonstrated domain |
| A test claimed to detect removal of a behavior still passes after a valid non-equivalent mutation | Refute the test adequacy claim; withhold the obligation's required evidence if that test was its only witness |
| Mutant killed | The particular mutant was detected; no universal coverage or correctness claim |
| Mutation equivalent, invalid, not built, or environment unavailable | Inconclusive or out of scope; never a surviving-mutant finding |
| Review hypothesis or unverified allegation | Record pending challenge; apply explicit risk-based hold policy, not an automatic confirmed refutation |
| Prior finding against a different revision | Retain historically; applicability requires revalidation or an approved equivalence witness |
| Applicable evidence conflicts | Contested; hold dependent admissions until the trusted evaluator or adjudicator resolves the conflict |

Mutation runs use isolated copies and explicitly identified derivatives of the subject. They cannot publish or modify the canonical branch and their results cannot be confused with tests of the unmutated subject. A passing test on a mutant does not prove that the original implementation is wrong. A valid counterexample must include an observation, applicability check and reproduction (or a trusted verifier's equivalent witness); an agent's text alone is not a refutation.

### Settlement and truth maintenance

The settlement judgment is a historical immutable fact: a specified evaluator and policy accepted or refused a specified candidate using specified evidence. Current satisfaction is a separate derived judgment about the required basis. Do not mutate a historical `verified` receipt into `refuted` or `stale`. Append an invalidation, challenge, superseding judgment or new applicability evaluation, with cause and scope.

The canonical settlement model belongs to #263. This RFC requires it to distinguish these projected states:

| Projection | Meaning |
| --- | --- |
| Unproven | The required obligation has not been established |
| Supported | Some applicable support exists, but the acceptance predicate has not passed |
| Verified | Approved predicate holds for the exact candidate, contract and basis |
| Refuted | Applicable, validated counterexample defeats the proposition |
| Stale | Previously relevant evidence cannot presently be shown applicable to the required basis |
| Contested | Applicable evidence conflicts without a resolved authoritative judgment |
| Unknown | A required observation, verifier or applicability check is unavailable |

These labels need not be one mutually exclusive storage enum: proof applicability, conflict and knowledge completeness are separate dimensions. The evaluator determines precedence for the displayed judgment and retains all relevant evidence; for admission, only applicable verified satisfaction counts. Do not conflate unknown with false.

A change may invalidate current availability or proof, not historical completion. A pinned release remains supported by its own evidence unless that evidence or release applicability is invalidated; a new unrelated commit is not automatically a refutation. First use conservative invalidation over the affected declared requirement/evidence cone when a relevant basis changes, including contract version, delivery, verifier policy or dependencies. If impact cannot be bounded soundly, hold the affected scope. Invalidation triggers a new plan evaluation (RFC 0009). A dependent already executed historically remains historical; its current relied-on capability may require re-verification or an approved remediation task. Do not reopen all historical GitHub issues automatically. Report both loss of satisfaction and resulting frontier contraction/expansion explicitly.

### Merge and publication boundary

Pre-merge evidence must apply to the actual merge candidate or have a trusted equivalence/merge-queue witness. Settlement of an implementation obligation does not prove that a release is available. If policy requires main-branch or release verification, collect it after the corresponding effect and before final delivery satisfaction. The protected publisher and claim authority still govern merge/publish; a falsification or settlement receipt does not independently authorize either. Closing as `completed` is a legacy observation under old profiles only. Under settlement-aware profiles GitHub closure can be a projection of settlement, never proof.

## MUST / SHOULD / COULD / DON'T

### MUST

- Bind every challenge to immutable subject, approved contract, exact obligation and evidence basis; verify independence through trusted execution provenance.
- Distinguish confirmed counterexample, inadequate witness, bounded-clean, unavailable and inconclusive results; preserve conflicting evidence.
- Keep historical settlement immutable and derive current applicability separately; hold affected admissions when required satisfaction cannot be established.
- Respect authority boundaries, sandbox mutation/verification, retain reproducible evidence, and ensure proposed acceptance changes follow the approved intent-edit procedure.
- Evaluate with the same settlement engine that derives readiness; never permit a reviewer or builder to bypass a required obligation via prose or issue closure.

### SHOULD

- Require independent falsification for high-consequence obligations under risk policy; reuse Baker Street as the initial integration rather than inventing an unrelated review system.
- Maintain explicit dependency/evidence cones and targeted re-verification; retain conservative invalidation until narrower impact is demonstrated sound.
- Expose proof-strength and falsification coverage in RFC 0013/0017, including unsupported claims and budgets exhausted.
- Separate the acceptance policy from mutable candidate tests; when new regression tests are part of the task, independently validate their claimed coverage against the approved contract.

### COULD

- Add mutation operators, property-based generation, deterministic race replay and periodic re-challenges of long-lived invariants.
- Use approved human adjudication for conflicting evidence or justified exceptions; record waivers as waivers, never counterfeit proofs.

### DON'T

- Do not equate no counterexample found, a surviving mutant, a model's agreement, or a green check with universal correctness.
- Do not allow a worker to impersonate an independent falsifier, change acceptance criteria to pass, or substitute stale evidence silently.
- Do not rewrite settled history, revoke unrelated immutable deliveries, or indiscriminately reopen issues when current applicability changes.

## Verification and rollout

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

First slice: versioned falsification records, trusted role binding and offline mutation/adequacy fixtures, with no changed frontier semantics until #263 ships. Second: evaluator integration and high-risk policy under opt-in settlement-aware planning, including stale/conflict handling and merge candidate basis. Third: targeted invalidation, approved remediation and periodic challenge. Mutation infrastructure is bounded to the evidence class used in the slice; broader fuzzing is separate work.

## Decisions formerly open

Independence is verified launcher provenance and separate context, not a self-asserted flag. Risk policy selects required challenges. The evaluator resolves machine-checkable conflicts; unresolved policy disputes go to an authorized adjudicator and stay held. Staleness has no arbitrary automatic expiry: it clears only when applicability is re-established or approved intent changes. Records are authoritative evidence; PR comments are projections. Retention follows referenced evidence roots (#262/RFC 0009), not receipt rotation alone.

## SENSEI WISDOM™

Verification asks whether a claim is supported. Falsification asks whether it survives contact with reality. Settlement answers neither by counting votes. It applies a contract to evidence on a particular basis. Yesterday's sound judgment and today's valid counterexample can coexist without contradiction when their subjects or knowledge differ.

## COOL IDEAS™

- **Moriarty receipts:** make Baker Street challenges portable, replayable evidence rather than review comments lost in a thread.
- **Proof mutation score:** measure which explicitly non-equivalent mutants a contract detects; report coverage gaps without claiming universal correctness.
- **Counterexample minimization:** reduce a failing trace to the smallest reproducible witness, then propose an appropriately scoped regression task.
- **Epistemic time travel:** reconstruct what was accepted before a counterexample appeared, then explain exactly how the new observation changes applicability.
