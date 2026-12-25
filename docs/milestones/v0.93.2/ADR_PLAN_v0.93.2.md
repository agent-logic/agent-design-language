> Current closeout: the [1304 review packet](DOCUMENTATION_REVIEW_1304.md)
> reuses the 38-row v0.93.2 coverage matrix and the owner revisit register.
> Documentation coverage does not accept Proposed decisions or qualify products.
> External review is deferred to Daniel for reconsideration in v0.93.3.

> **Current #1416 routing (2026-11-04):** GHB program Sprint 1 is an additional stream (milestone index 6); the existing Beta Sprints 1–5 and release-tail order remain intact. GHB-PREP → GHB-WP00 → GHB-WP01 → GHB-WP02 must finish before TAIL-01 quality acceptance, without blocking unrelated active Beta Sprint 4. Audit/spec work uses current installed Runtime #232; future foundations are explicit gaps, never assumed accepted. See [lossless relocation register](../v0.93.3/REALLOCATION_1416.json) and [three-sprint decision](../v0.93.3/REORGANIZATION_1416.md). Planning is not execution, spend, installed qualification or release authority.

# v0.93.2 ADR Plan

## Status

ADR reconciliation under [ADL #1429](https://github.com/agent-logic/agent-design-language/issues/1429). Documentation audit delivered and issue closed; no milestone completeness, release or new architectural acceptance is claimed.

## Scope and denominator

[Decision coverage matrix](ADR_COVERAGE_v0.93.2.md) accounts for 38 identities (36 core work packages plus ADL-1275 and CSDLC-304 sidecars). The WBS, execution specifications, actual delivered owner changes and later operator scope revisions are the baseline, not the ADR index alone. Keep historical allocation identities and stopped Sprint 2D unchanged.

## Record ownership

Accepted decisions remain under `docs/adr/`. Proposed companion records and the audit index live in [issue-1429](../../architecture/adr/issue-1429/README.md). Runtime, CodeFriend, security and C-SDLC repositories remain the canonical detailed implementation owners. Use pinned links rather than restoring private source into ADL.

Reuse existing decisions only within their stated scope and status. A covered Proposed record documents a decision boundary without accepting it. A justified no-new-ADR disposition identifies a coordination/proof outcome whose underlying architecture is recorded elsewhere. Missing evidence is an explicit unresolved gap.

## Delivery and review gates

Inspect implementation and delivered PR/review evidence for each substantive family; preserve contrary, failed and pending outcomes. Validate package denominators, local/pinned source links, record headings, portability, supersession and status consistency. Independent documentation/architecture review must resolve actionable findings before publication.

All 76 current selected-decision identities are dispositioned in the cross-milestone matrices: 43 covered and 33 justified no-new-ADR outcomes. Implementation, installed qualification and future unselected choices remain explicit in the [owner revisit register](../../architecture/adr/issue-1429/REVISIT_REGISTER.md). A current documentation disposition does not accept implementation, a later design selection or release. Exact-candidate independent review and native validation remain separate mandatory delivery gates. C-SDLC #423 diagnosed the older package compatibility refusal. Normal preparation and binding succeeded under the qualified successor; original unknown-effect refusal evidence remains preserved. No required missing decision or unsupported no-new-ADR disposition may be hidden by a complete-looking index.

## Approval boundary

ADR documentation is separate from implementation, installed acceptance, cloud/provider authorization and release. Preserve original accepted historical text; a new successor remains Proposed until the authorized decision owner records acceptance. The website-only Beta 1 revision is documented explicitly rather than silently rewriting ADR0084. Current scoped GHB deferrals do not waive original Runtime package requirements.

## Metadata

Planning template set: 1.1.0. Target: v0.93.2. Setup issue: ADL #1296. Owner of planning: Planning #12. Product execution ownership remains with the separately tracked owner issues; original setup metadata does not override current assignments.

## Decision ownership

Record supported Runtime/CodeFriend/security consumer boundaries, identity and authorization inputs, incident evidence, retention/deletion and launch rollback choices.

## Compatibility

Preserve accepted consumer interfaces and identify migrations explicitly. Public ADL must remain independently usable.

## Acceptance

An ADR records a decision; it does not establish implemented or qualified behavior.

## GHB relocation acceptance boundary

GHB program Sprint 1 is an additional stream (milestone index 6); the existing Beta Sprints 1–5 and release-tail order remain intact. GHB-PREP → GHB-WP00 → GHB-WP01 → GHB-WP02 must finish before TAIL-01 quality acceptance, without blocking unrelated active Beta Sprint 4. Audit/spec work uses current installed Runtime #232; future foundations are explicit gaps, never assumed accepted. No new later-child issues or cards are authorized by this planning amendment. Preserve all existing negative cases, resource bounds and legitimate non-improvement outcomes.
