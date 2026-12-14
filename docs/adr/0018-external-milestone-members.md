---
title: External tasks in a home milestone
status: accepted
date: 2026-12-14
source: flyingrobots/taskalisk#533
---

# ADR 0018. External tasks in a home milestone

The maintainer’s decision permits a home milestone to count a verified task from another repository when the milestone explicitly lists it in `.children`. Only the home repository receives generated comments. The [current renderer](../views.md#roles-and-scope) still refuses cross-repository membership. This decision guides a separate implementation.

## Why membership matters

A product milestone can require work in two repositories even when the tasks can proceed independently. Adding a prerequisite just to show a task on the board would make the scheduler wait for a dependency that does not exist.

The alternative is to keep the current refusal. That gives the home repository a complete local inventory and a simpler read boundary. It leaves operators unable to see the contribution of independently scheduled external work in a single milestone.

## Membership rule

The ROADMAP and every milestone remain in the home repository. Only direct task children may be external. An external reference grants no new read permission. The existing trust, identity, topology and single-milestone checks still apply. A transfer requires reconciliation before the new address can contribute.

Count each admitted member once by its full repository and issue identity. A prerequisite contributes to member totals only if separately listed as a member. A member that is also a prerequisite still counts once. An external member follows the same open, completed, not-planned and estimate rules as a home member. The ROADMAP uses the same observations as its milestones.

If a listed child cannot be verified, report incomplete coverage for the affected milestone and ROADMAP. Show the verified subtotal and the number of unresolved references separately. Keep the complete total and completion state unknown. An unknown prerequisite may leave a member's readiness unknown without changing membership. A failure to verify scope, authority or topology must still prevent publication. Never publish a partial observation as a complete replacement.

## Worked case

Milestone `o/r#30` lists open task `o/r#31` (two hours), which waits on `o/x#6` (seven hours). A separate open task `o/x#5` (three hours) can deliver part of the same goal. Table 1 shows how the decision treats the three observations.

| Listed children | Verified open members | Verified open hours | Coverage |
| --- | ---: | ---: | --- |
| Home task alone | 1 | 2 | Complete |
| Home task and verified external task | 2 | 5 | Complete |
| Home task and unreadable external task | 1 | 2 | One unresolved child, total unknown |

_Table 1. The seven-hour prerequisite never contributes to the milestone estimate._

The [rendering fixture](../../crates/taskalisk/tests/views_render.rs) named `an_external_prerequisite_does_not_make_an_external_child_local` records today's behavior. The first case renders one member and two hours. The second produces `view.cross_repo` and no view. This change does not extend the renderer or the publisher.

## Publication boundary

Keep writes restricted to enrolled home targets. Recheck external observations and their permitted disclosure before publishing. Include the membership and observation identities in the home view's evidence so that changes invalidate stale output. If a home audience cannot receive the underlying information, withhold the affected publication. An external task's labels, comments, assignments and native relationships remain untouched.
