> **What is left (2026-12-25):** Payments, settlement and economic agency. Of the 7 planned work packages, 2 are built in adl-polis, 3 are open and 2 only coordinated or closed the others and are replaced. [The status](STATUS_v0.94.1.md) lists what is still missing, with its issues. The text below is the plan as it was made, and [the record](../v0.93.4/REORGANIZATION_1450.md) says what changed.

# v0.94.1 Candidate Work Breakdown Structure

> **Current planning boundary (#1407, 2026-10-31):** Follow the [feature acceptance crosswalk](../../planning/v095-reconciliation/FEATURE_CROSSWALK_1407.md) and [decision register](../../planning/v095-reconciliation/DECISIONS_AND_DEFERRALS_1407.md). Runtime v4 is v0.93.3; tooling/foundations v0.93.4; GHB v0.93.5; remaining governance v0.93.6; affect/humour v0.93.7. Private implementations remain in their owner repositories. Earlier milestone names, source paths and proposed operations in retained source inputs are historical, not current execution authority. No feature is accepted or scope changed by this candidate document.

## Status

Candidate allocation only. `v0.94.1` has no final issue wave yet.

## WBS Summary

`v0.94.1` should give payments, settlement, `x402`, Lightning adapters, and
economic-agency follow-on work a dedicated bounded milestone.

## Candidate Work Areas

| Candidate | Work Area | Description | Primary deliverable | Key dependencies |
| --- | --- | --- | --- | --- |
| A | Payment adapter boundary | Define the adapter interface and authority boundary. | adapter contract | `v0.94` secure execution |
| B | `x402` and Lightning adapters | Define the protocol-specific adapter surfaces. | adapter specs | A |
| C | Settlement rules | Define bounded settlement behavior and non-goals. | settlement contract | A, B |
| D | Economic accounting and trace | Define accounting, ledger, and economic trace artifacts. | accounting schema and trace surface | C |
| E | Economic agency | Define performance-position and economic-agency follow-on surfaces. | agency contract | D |
| F | Demo matrix and proofs | Build bounded payment/economic demo candidates. | demo matrix and proof candidates | A through E |
| G | Review and release tail | Align docs and review package. | release-ready planning package | All prior work |

## Acceptance Mapping

- payments work must be explicitly separate from `v0.93` and `v0.94`
- financial claims must remain bounded and non-production
- adapter, settlement, accounting, and demo surfaces must all have a tracked home
