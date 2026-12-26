> **What is left (2026-12-25):** Secure execution, trace and mental time travel. Of the 8 planned work packages, 3 are built in adl-polis, 3 are open and 2 only coordinated or closed the others and are replaced. [The status](STATUS_v0.94.md) lists what is still missing, with its issues. The text below is the plan as it was made, and [the record](../v0.93.4/REORGANIZATION_1450.md) says what changed.

# v0.94 Candidate Work Breakdown Structure

> **Current planning boundary (#1407, 2026-10-31):** Follow the [feature acceptance crosswalk](../../planning/v095-reconciliation/FEATURE_CROSSWALK_1407.md) and [decision register](../../planning/v095-reconciliation/DECISIONS_AND_DEFERRALS_1407.md). Runtime v4 is v0.93.3; tooling/foundations v0.93.4; GHB v0.93.5; remaining governance v0.93.6; affect/humour v0.93.7. Private implementations remain in their owner repositories. Earlier milestone names, source paths and proposed operations in retained source inputs are historical, not current execution authority. No feature is accepted or scope changed by this candidate document.

## Status

Candidate allocation only. `v0.94` has no final issue wave yet.

## WBS Summary

`v0.94` should complete the secure-execution, trust-convergence, and temporal
self-projection band without stealing payments work from `v0.94.1`.

## Candidate Work Areas

| Candidate | Work Area | Description | Primary deliverable | Key dependencies |
| --- | --- | --- | --- | --- |
| A | Secure execution model | Define the runtime authority and execution boundary. | Secure execution contract and negative cases. | `v0.93` governance and security. |
| B | Policy engine | Converge authorization and policy evaluation semantics. | Policy engine architecture and fixtures. | A, `v0.93` IAM. |
| C | Identity/auth and trust | Close runtime identity/auth and provider trust surfaces. | Identity/auth boundary and trust model. | `v0.92`, `v0.93`. |
| D | Isolation and secrets | Define sandbox/runtime isolation and secrets/data governance. | Isolation/data-governance contract. | A through C. |
| E | Signed/queryable trace closure | Turn trace into a queryable reasoning/provenance substrate. | Queryable trace design and proof surface. | earlier trace/ObsMem bands. |
| F | Mental time travel | Define bounded temporal self-projection over remembered and simulated time. | `MTT-v1` contract and reasoning artifact shape. | `v0.92`, chronosense, trace, ObsMem, GHB. |
| G | Demo matrix and proof demos | Build secure-execution and temporal-self-projection proof candidates. | Demo matrix and proof candidates. | A through F. |
| H | Review and release tail | Align docs, review, and release closure. | Review-ready milestone package. | All prior work. |

## Sequencing Pressure

1. Start with secure execution, policy, and trust boundaries.
2. Add isolation and signed/queryable trace closure.
3. Land MTT only after identity, trace, and simulation prerequisites are explicit.
4. Keep payments entirely out of this band.

## Acceptance Mapping

- `v0.94` must be visibly distinct from `v0.93` governance and `v0.94.1` payments.
- MTT must remain bounded, inspectable, and identity-bearing.
- Secure execution must remain trace-backed and fail closed.
