> **What is left (2026-12-25):** Secure execution, trace and mental time travel. Of the 8 planned work packages, 3 are built in adl-polis, 3 are open and 2 only coordinated or closed the others and are replaced. [The status](STATUS_v0.94.md) lists what is still missing, with its issues. Acceptance, negative cases and dependencies are unchanged, and [the record](../v0.93.4/REORGANIZATION_1450.md) says what changed.

# v0.94 Milestone README

> **Current planning boundary (#1407, 2026-10-31):** Follow the [feature acceptance crosswalk](../../planning/v095-reconciliation/FEATURE_CROSSWALK_1407.md) and [decision register](../../planning/v095-reconciliation/DECISIONS_AND_DEFERRALS_1407.md). Runtime v4 is v0.93.3; tooling/foundations v0.93.4; GHB v0.93.5; remaining governance v0.93.6; affect/humour v0.93.7. Private implementations remain in their owner repositories. Earlier milestone names, source paths and proposed operations in retained source inputs are historical, not current execution authority. No feature is accepted or scope changed by this candidate document.

## Metadata

- Milestone: `v0.94`
- Version: `v0.94`
- Owner: ADL maintainers
- Status: `forward_planning_candidate`
- Planning template set: `docs/templates/planning/1.0.0`

## Status

Forward planning. `v0.94` is not yet an active implementation milestone and has
a candidate issue-wave package but no final opened issue wave.

## Still missing

- Keys in a hardware module or a cloud key service, a signed list of parts for each release, and a record of reads (335).
- A signed trace that can be searched (334).
- The proof of secure execution and of mental time travel on an installed node (335).

[The status](STATUS_v0.94.md) has every package. The sections below describe the milestone as it was planned.

## Purpose

`v0.94` is the planned secure-execution, trust-convergence, and temporal
self-projection milestone.

It should bind together:

- secure execution model
- policy engine and capability-aware authorization convergence
- identity/auth and trust boundary closure
- isolation and secrets/data-governance architecture
- signed/queryable trace and reasoning/provenance closure
- bounded mental time travel / temporal self-projection

## Milestone Role

`v0.94` should establish:

- secure execution as a first-class runtime architecture band
- explicit policy, identity, and trust convergence beyond the `v0.93`
  governance layer
- runtime/provider isolation and secrets/data-governance boundaries
- trace as a queryable reasoning substrate rather than only an audit surface
- bounded temporal self-projection built on chronosense, identity continuity,
  memory, simulation, and inspectable counterfactual reasoning

`v0.94` should not absorb payments, settlement, or Lightning / `x402`
integration. Those belong to `v0.94.1`.

## Dependency Boundary

`v0.94` depends on:

- `v0.92` identity, continuity, and birthday evidence
- `v0.93` citizenship, governance, and enterprise-security foundations
- earlier trace, ObsMem, chronosense, and GHB reasoning surfaces

## Scope Summary

### In scope

- secure execution model
- policy engine architecture
- identity/auth convergence
- provider trust and isolation
- sandbox/runtime isolation
- secrets and data governance
- signed/queryable trace closure
- bounded mental time travel / temporal self-projection

### Out of scope

- payments, settlement, or Lightning rails
- production financial instruments
- replacing the `v0.93` governance milestone

## Document Map

- Vision: [VISION_v0.94.md](VISION_v0.94.md)
- Design: [DESIGN_v0.94.md](DESIGN_v0.94.md)
- WBS: [WBS_v0.94.md](WBS_v0.94.md)
- Sprint plan: [SPRINT_v0.94.md](SPRINT_v0.94.md)
- Decisions: [DECISIONS_v0.94.md](DECISIONS_v0.94.md)
- Demo matrix: [DEMO_MATRIX_v0.94.md](DEMO_MATRIX_v0.94.md)
- Milestone checklist: [MILESTONE_CHECKLIST_v0.94.md](MILESTONE_CHECKLIST_v0.94.md)
- Release plan: [RELEASE_PLAN_v0.94.md](RELEASE_PLAN_v0.94.md)
- Release notes: [RELEASE_NOTES_v0.94.md](RELEASE_NOTES_v0.94.md)
- Candidate issue wave: [WP_ISSUE_WAVE_v0.94.yaml](WP_ISSUE_WAVE_v0.94.yaml)
- Feature plans: [features/README.md](features/README.md)
- Reasoning graph baseline:
  [REASONING_GRAPH_BASELINE_v0.94.md](features/REASONING_GRAPH_BASELINE_v0.94.md)
- Secure execution and trust convergence:
  [SECURE_EXECUTION_AND_TRUST_CONVERGENCE_v0.94.md](features/SECURE_EXECUTION_AND_TRUST_CONVERGENCE_v0.94.md)
- Signed trace and trace query:
  [SIGNED_TRACE_AND_TRACE_QUERY_v0.94.md](features/SIGNED_TRACE_AND_TRACE_QUERY_v0.94.md)
- Mental time travel:
  [MENTAL_TIME_TRAVEL_v0.94.md](features/MENTAL_TIME_TRAVEL_v0.94.md)

## Success Criteria

- secure execution and trust boundaries are explicit and reviewable
- signed/queryable trace has a clear tracked home
- MTT is scheduled as a named feature rather than a floating research note
- payments remain downstream in `v0.94.1`
