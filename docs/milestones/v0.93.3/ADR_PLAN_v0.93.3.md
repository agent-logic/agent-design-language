> **Delivery checkpoint — 2026-12-01:** [Current status, owners and remaining acceptance gates](STATUS_v0.93.3.md). The requirements below remain the acceptance baseline; planning prose is not evidence that work has not started or that qualification passed.

> **Current #1416 routing (2026-11-04):** Runtime v4 foundations remain in Sprints 1–3. GHB program Sprint 2 is milestone Sprint 4, including GOV-01/02/03/11 and CM-01..04 unchanged requirements; GHB program Sprint 3 is milestone Sprint 5. Runtime #238 remains the whole-program parent and closes after all three sprints. Containment never makes a child depend on parent completion. Actual Runtime v4, standing, continuity and protected evaluator integrity precede activation; installed Gate A/B proof remains required. See [lossless relocation register](../v0.93.3/REALLOCATION_1416.json) and [three-sprint decision](../v0.93.3/REORGANIZATION_1416.md). Planning is not execution, spend, installed qualification or release authority.

# v0.93.3 ADR Plan

## Status

ADR reconciliation under [ADL #1429](https://github.com/agent-logic/agent-design-language/issues/1429). Documentation audit in progress; no milestone completeness, release or new architectural acceptance is claimed.

See [current delivery status](STATUS_v0.93.3.md), maintained by #1428. Its status refresh does not accept these ADRs.

## Scope and denominator

[Decision coverage matrix](ADR_COVERAGE_v0.93.3.md) accounts for 38 identities (38 current work packages). The WBS, execution specifications, actual delivered owner changes and later operator scope revisions are the baseline, not the ADR index alone. Keep historical allocation identities and stopped Sprint 2D unchanged.

## Record ownership

Accepted decisions remain under `docs/adr/`. Proposed companion records and the audit index live in [issue-1429](../../architecture/adr/issue-1429/README.md). Runtime, CodeFriend, security and C-SDLC repositories remain the canonical detailed implementation owners. Use pinned links rather than restoring private source into ADL.

Reuse existing decisions only within their stated scope and status. A covered Proposed record documents a decision boundary without accepting it. A justified no-new-ADR disposition identifies a coordination/proof outcome whose underlying architecture is recorded elsewhere. Missing evidence is an explicit unresolved gap.

## Delivery and review gates

Inspect implementation and delivered PR/review evidence for each substantive family; preserve contrary, failed and pending outcomes. Validate package denominators, local/pinned source links, record headings, portability, supersession and status consistency. Independent documentation/architecture review must resolve actionable findings before publication.

All 76 current selected-decision identities are dispositioned in the cross-milestone matrices: 43 covered and 33 justified no-new-ADR outcomes. Implementation, installed qualification and future unselected choices remain explicit in the [owner revisit register](../../architecture/adr/issue-1429/REVISIT_REGISTER.md). A current documentation disposition does not accept implementation, a later design selection or release. Exact-candidate independent review and native validation remain separate mandatory delivery gates. C-SDLC #423 diagnosed the older package compatibility refusal. Normal preparation and binding succeeded under the qualified successor; original unknown-effect refusal evidence remains preserved. No required missing decision or unsupported no-new-ADR disposition may be hidden by a complete-looking index.

## Approval boundary

ADR documentation is separate from implementation, installed acceptance, cloud/provider authorization and release. Preserve original accepted historical text; a new successor remains Proposed until the authorized decision owner records acceptance. The website-only Beta 1 revision is documented explicitly rather than silently rewriting ADR0084. Current scoped GHB deferrals do not waive original Runtime package requirements.

## Metadata

Planning template set: 1.1.0. Milestone: v0.93.3. Date: 2026-10-30. Setup amendment: [#1405](https://github.com/agent-logic/agent-design-language/issues/1405). Planning owner: Planning #12. Current retained assignments: Worker #19 owns Runtime #302; Worker #48 owns ADL #1352. Other ownership follows the existing owner issues.

## Scope and acceptance

Propose only decisions needed by the assigned owners before dependent execution; reuse accepted existing decisions. ADRs are design evidence, not installed qualification.

ADRs record reviewed decisions, not installed proof.

## Validation

PVF planning_contract for this setup: registry headings, JSON/YAML mirrors, source/link validity, complete allocation and acyclic qualified dependencies. Product work must later prove each acceptance and negative case through the owning installed consumer; schema, source or CI alone is not live qualification. Reuse unchanged exact-input evidence; no broad local Rust or paid qualification campaign for planning.

## GHB relocation acceptance boundary

Runtime v4 foundations remain in Sprints 1–3. GHB program Sprint 2 is milestone Sprint 4, including GOV-01/02/03/11 and CM-01..04 unchanged requirements; GHB program Sprint 3 is milestone Sprint 5. Runtime #238 remains the whole-program parent and closes after all three sprints. Containment never makes a child depend on parent completion. Actual Runtime v4, standing, continuity and protected evaluator integrity precede activation; installed Gate A/B proof remains required. No new later-child issues or cards are authorized by this planning amendment. Preserve all existing negative cases, resource bounds and legitimate non-improvement outcomes.
