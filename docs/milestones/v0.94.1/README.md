> **What is left (2026-12-25):** Payments, settlement and economic agency. Of the 7 planned work packages, 2 are built in adl-polis, 3 are open and 2 only coordinated or closed the others and are replaced. [The status](STATUS_v0.94.1.md) lists what is still missing, with its issues. Acceptance, negative cases and dependencies are unchanged, and [the record](../v0.93.4/REORGANIZATION_1450.md) says what changed.

# v0.94.1 Milestone README

> **Current planning boundary (#1407, 2026-10-31):** Follow the [feature acceptance crosswalk](../../planning/v095-reconciliation/FEATURE_CROSSWALK_1407.md) and [decision register](../../planning/v095-reconciliation/DECISIONS_AND_DEFERRALS_1407.md). Runtime v4 is v0.93.3; tooling/foundations v0.93.4; GHB v0.93.5; remaining governance v0.93.6; affect/humour v0.93.7. Private implementations remain in their owner repositories. Earlier milestone names, source paths and proposed operations in retained source inputs are historical, not current execution authority. No feature is accepted or scope changed by this candidate document.

## Metadata

- Milestone: `v0.94.1`
- Version: `v0.94.1`
- Owner: ADL maintainers
- Status: `forward_planning_candidate`
- Planning template set: `docs/templates/planning/1.0.0`

## Status

Forward planning. `v0.94.1` is not yet an active implementation milestone and
has a candidate issue-wave package but no final opened issue wave.

## Still missing

- An interface for payment rails (336).
- The decision whether to connect a real payment rail, x402 or Lightning. Nobody starts it before the owner decides (336).
- The proof with test credits on an installed node (337).

[The status](STATUS_v0.94.1.md) has every package. The sections below describe the milestone as it was planned.

## Purpose

`v0.94.1` is the planned payments, settlement, and economic-agency milestone.

It should give the previously deferred economic rails a dedicated home after
governance/security (`v0.93`) and secure execution/trust convergence (`v0.94`)
are in place.

## Milestone Role

`v0.94.1` should establish:

- payment adapter boundary
- `x402` and Lightning adapter planning surfaces
- settlement rules
- economic accounting and trace events
- economic-agency and performance-position surfaces
- bounded payment/economic demos

## Scope Summary

### In scope

- payments and settlement architecture
- `x402` and Lightning adapter boundaries
- accounting, ledger, and economic trace surfaces
- economic-agency follow-on and demos

### Out of scope

- silently pulling payments work into `v0.93` or `v0.94`
- claiming production financial compliance or live monetary deployment

## Document Map

- Vision: [VISION_v0.94.1.md](VISION_v0.94.1.md)
- Design: [DESIGN_v0.94.1.md](DESIGN_v0.94.1.md)
- WBS: [WBS_v0.94.1.md](WBS_v0.94.1.md)
- Sprint plan: [SPRINT_v0.94.1.md](SPRINT_v0.94.1.md)
- Decisions: [DECISIONS_v0.94.1.md](DECISIONS_v0.94.1.md)
- Demo matrix: [DEMO_MATRIX_v0.94.1.md](DEMO_MATRIX_v0.94.1.md)
- Milestone checklist: [MILESTONE_CHECKLIST_v0.94.1.md](MILESTONE_CHECKLIST_v0.94.1.md)
- Release plan: [RELEASE_PLAN_v0.94.1.md](RELEASE_PLAN_v0.94.1.md)
- Release notes: [RELEASE_NOTES_v0.94.1.md](RELEASE_NOTES_v0.94.1.md)
- Candidate issue wave: [WP_ISSUE_WAVE_v0.94.1.yaml](WP_ISSUE_WAVE_v0.94.1.yaml)
- Feature plans: [features/README.md](features/README.md)
- Payments, settlement, and `x402`:
  [PAYMENTS_SETTLEMENT_AND_X402_v0.94.1.md](features/PAYMENTS_SETTLEMENT_AND_X402_v0.94.1.md)
