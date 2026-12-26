> **What is left (2026-12-25):** C-SDLC v4 tooling. Of the 9 planned work packages, 2 are built in csdlc, 5 are open, 1 only coordinated the others and is replaced and 1 is not delivered, by decision of the owner. [The status](STATUS_v0.93.4.md) lists what is still missing, with its issues. Acceptance, negative cases and dependencies are unchanged, and [the record](REORGANIZATION_1450.md) says what changed.

> **Current #1416 routing (2026-11-04):** Governance/continuity GOV-01/02/03/11 and CM-01..04 moved to v0.93.3 with unchanged acceptance, negative cases and resource limits. Only the nine C-SDLC v4 setup/tooling/review/release packages remain here. C-SDLC release is not a prerequisite for the current GHB audit/spec baseline. See [lossless relocation register](../v0.93.3/REALLOCATION_1416.json) and [three-sprint decision](../v0.93.3/REORGANIZATION_1416.md). Planning is not execution, spend, installed qualification or release authority.

> **Inputs from v0.93.3 (2026-12-24):** Two dependencies of this plan are delivered in adl-polis now: FOUNDATION-CLOSE by issue 233, which accepts 155, 208 to 210, 214 and 232 together with #1352, and CM-04 by issues 158 and 215. See [the record](../v0.93.3/REORGANIZATION_1439.md).

# v0.93.4 Readme

## Metadata

Planning template set: 1.1.0. Milestone: v0.93.4. Date: 2026-10-30. Setup amendment: [#1405](https://github.com/agent-logic/agent-design-language/issues/1405). Planning owner: Planning #12; implementation owners assigned at sprint activation.

## Status

First-pass successor plan; not opened for implementation or release. Planning only. No child implementation, provider/cloud spend, deployment, Runtime restart, shared-binary replacement, tag or release is authorized. Create child issues/cards per activated sprint; current authenticated C-SDLC remains authority until separately accepted cutover.

## Purpose

C-SDLC v4 tooling. Of the 9 planned work packages, 2 are built in csdlc, 5 are open, 1 only coordinated the others and is replaced and 1 is not delivered, by decision of the owner.

Still missing:

- The measurement of the overhead that this plan asks for, and an independent test of the whole path. A first pilot with 20 merged issues has run, and did not measure this (csdlc 5).
- The reuse of proof after a small change, and a check on macOS (csdlc 5).
- The switch of this repository to csdlc, after v0.93.2 closes (#1435).

## Document Map

- [Status](STATUS_v0.93.4.md)
- [Vision](VISION_v0.93.4.md)
- [Design](DESIGN_v0.93.4.md)
- [Decisions](DECISIONS_v0.93.4.md)
- [Wbs](WBS_v0.93.4.md)
- [Sprint](SPRINT_v0.93.4.md)
- [Demo Matrix](DEMO_MATRIX_v0.93.4.md)
- [Milestone Checklist](MILESTONE_CHECKLIST_v0.93.4.md)
- [Release Plan](RELEASE_PLAN_v0.93.4.md)
- [Release Notes](RELEASE_NOTES_v0.93.4.md)
- [QUALITY_GATE](QUALITY_GATE_v0.93.4.md)
- [FEATURE_PROOF_COVERAGE](FEATURE_PROOF_COVERAGE_v0.93.4.md)
- [WP_EXECUTION_READINESS](WP_EXECUTION_READINESS_v0.93.4.md)
- [ADR_PLAN](ADR_PLAN_v0.93.4.md)
- [NEXT_MILESTONE_HANDOFF](NEXT_MILESTONE_HANDOFF_v0.93.4.md)
- [Feature map](features/README.md)
- [Execution graph](EXECUTION_PLAN_v0.93.4.json)
- [Issue-wave input](WP_ISSUE_WAVE_v0.93.4.yaml)
- [Allocation decision](../v0.93.3/REORGANIZATION_1405.md)
