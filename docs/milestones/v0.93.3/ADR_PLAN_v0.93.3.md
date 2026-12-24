> **Where this milestone is delivered (2026-12-24):** Only #1352 is still delivered in this repository, and v0.93.3 closes here when it is done. The other packages are delivered in adl-polis, where they close in milestones of their own. [The status](STATUS_v0.93.3.md) lists each package with its issue, and [the record](REORGANIZATION_1439.md) says what moved and why. Acceptance, negative cases and dependencies of each package are unchanged in the plan, with one exception in delivery that the status names.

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

Planning template set: 1.1.0. Milestone: v0.93.3. Date: 2026-10-30. Setup amendment: [#1405](https://github.com/agent-logic/agent-design-language/issues/1405). Planning owner: Planning #12. Moved to adl-polis: [#1439](https://github.com/agent-logic/agent-design-language/issues/1439). Worker #48 owns #1352.

## Scope and acceptance

Propose only decisions needed by the assigned owners before dependent execution; reuse accepted existing decisions. ADRs are design evidence, not installed qualification.

ADRs record reviewed decisions, not installed proof.

## Validation

PVF planning_contract for this setup: registry headings, JSON/YAML mirrors, source/link validity, complete allocation and acyclic qualified dependencies. Product work must later prove each acceptance and negative case through the owning installed consumer; schema, source or CI alone is not live qualification. Reuse unchanged exact-input evidence; no broad local Rust or paid qualification campaign for planning.

## GHB relocation acceptance boundary

The GHB packages, with the standing and continuity packages that they need, are delivered in adl-polis through the issues that [the status](STATUS_v0.93.3.md) names. Real standing, continuity and an evaluator that nobody can influence come before activation. The proof of Gate A and Gate B on an installed node is still required. All negative cases, resource bounds and legitimate outcomes without an improvement stay as they are.
