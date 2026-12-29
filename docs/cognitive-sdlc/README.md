# Cognitive SDLC — historical design

> **Which process:** the C-SDLC v3 commands and rules on this page are only for the issues that were
> started on v3 and finish there. Every other issue uses `tools/csdlc`.
> [AGENTS.md](../../AGENTS.md#which-process-an-issue-uses) says which issue uses which.

## Current operations

This directory preserves the v0.91.3/v0.91.4 design. Its Git-tracked workflow
namespace and source-time implementation statements below are historical.
Current lifecycle implementation belongs to
[Cognitive-SDLC](https://github.com/agent-logic/cognitive-sdlc), through its
authenticated installed owner package. Use [current authority](../csdlc-v3/CURRENT_AUTHORITY.md),
the [native workflow](../default_workflow.md) and
[paired package manuals](../csdlc-v3/man/README.md).
Preparation uses resolved Git metadata; native binding materializes cards in the
registered issue worktree. Do not recreate historical tracked record stores.

## Historical status

Tracked canonical documentation home for the Cognitive SDLC planning and
workflow-state decisions that support `v0.91.3` and `v0.91.4`.

These docs promote the C-SDLC material that previously lived only in local
`.adl/docs/TBD/cognitive-sdlc/` notes into public, inspectable repository
truth.

## Purpose

The Cognitive SDLC models software development as governed cognitive state
transition rather than as only a pull-request exchange.

Git, GitHub issues, branches, worktrees, pull requests, CI, protected branches,
and human review remain the transport and enforcement substrate. C-SDLC adds
structured intent, planning, review, evidence, trace, closeout, and memory
around that substrate.

The goal is not faster unchecked code generation. The goal is higher software
throughput while preserving reviewability, auditability, replay, and
governance.

## Implementation Framing

The general C-SDLC idea is portable, but this docs set describes the ADL
implementation being designed in `v0.91.3` and `v0.91.4`.

For this implementation:

- Git and GitHub provide the observable state substrate: branches, commits,
  diffs, pull requests, and merges expose the lifecycle transitions we can
  review.
- Structured prompts are the transition instructions for each bounded step:
  they bind role, intent, context, constraints, proof obligations, and stop
  conditions.
- Typed work packets such as issue cards, review packets, evidence bundles, and
  closeout records make coordination explicit and inspectable.
- Throughput work must track the serial coordination fraction, because more
  agents help only when work is bounded, parallelizable, reviewable, and
  mergeable.

## Canonical Lifecycle

Issue-local C-SDLC work uses this lifecycle:

```text
SIP -> STP -> SPP -> VPP -> SRP -> SOR
```

| Card | Meaning | Question |
| --- | --- | --- |
| `SIP` | Structured Issue Prompt | What issue, scope, context, and acceptance boundary are we addressing? |
| `STP` | Structured Task Prompt | What selected task or solution will resolve it? |
| `SPP` | Structured Plan Prompt | How will the selected solution be executed? |
| `VPP` | Validation Planning Prompt | What proof lanes, validation profile, and fail-closed rules apply? |
| `SRP` | Structured Review Prompt | What review applies, what did review find, and how were findings handled? |
| `SOR` | Structured Outcome Record | What changed, what was validated, and what is now true? |

`SPP` is issue-local operative plan truth. It must not become sprint
orchestration, review-result truth, or output truth.

## Durable Workflow Truth

C-SDLC requires durable, replayable workflow state when records are needed for
governance, review, closeout, release evidence, signed trace proof, or ObsMem
ingestion. The general model does not require a specific storage backend.

That historical ADL implementation proposed tracked Git state as the clearest substrate
for observable workflow transitions because it is public to the repo,
versioned, reviewable, and tied to the code and docs it governs.

Local `.adl/` state may remain for execution cache, staging, and machine-local
helper files. It is not sufficient as the only authoritative home for durable
C-SDLC truth.

The historical target namespace for durable workflow records was:

```text
docs/milestones/<version>/review/evidence/csdlc/
```

`v0.91.3` proves the namespace shape for the first slice.
`v0.91.4` makes it the default durable workflow-record home.

## Document Map

- [Architecture](architecture.md)
- [Card Lifecycle](card-lifecycle.md)
- [Transition Schema](transition-schema.md)
- [Metrics](metrics.md)
- [Five-Minute Sprint Demo](five-minute-sprint-demo.md)
- [Tracked Workflow State](tracked-workflow-state.md)
- [Source Map And Supersession](source-map.md)

## Milestone Relationship

- `v0.91.3` proves one bounded C-SDLC transition slice.
- `v0.91.4` hardens C-SDLC into ADL's default software-development path.

These docs are source material for both milestones. Milestone-specific plans
remain under `docs/milestones/v0.91.3/` and `docs/milestones/v0.91.4/`.

## Non-Claims

This tracked docs home does not claim:

- C-SDLC is already implemented as default operation.
- Signed trace verification is complete.
- ObsMem ingestion is fully wired.
- Sprint-scoped `SPP` is part of the live contract.
