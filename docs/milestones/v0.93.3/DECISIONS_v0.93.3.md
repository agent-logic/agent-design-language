> **Where this milestone is delivered (2026-12-24):** Only #1352 is still delivered in this repository, and v0.93.3 closes here when it is done. The other packages are delivered in adl-polis, where they close in milestones of their own. [The status](STATUS_v0.93.3.md) lists each package with its issue, and [the record](REORGANIZATION_1439.md) says what moved and why. Acceptance, negative cases and dependencies of each package are unchanged in the plan, with one exception in delivery that the status names.

# v0.93.3 Decisions

## Metadata

Planning template set: 1.1.0. Milestone: v0.93.3. Date: 2026-10-30. Setup amendment: [#1405](https://github.com/agent-logic/agent-design-language/issues/1405). Planning owner: Planning #12. Moved to adl-polis: [#1439](https://github.com/agent-logic/agent-design-language/issues/1439). Worker #48 owns #1352.

## Purpose

38 planned work packages. Of these, 25 are open in adl-polis, 8 are built there with their installed proof still open, 1 (#1352) stays in this repository, and 4 that only coordinate the others are replaced by the milestones of adl-polis. The five sprints of the plan are the order that was planned before, and are kept as a record. See [the status](STATUS_v0.93.3.md).

## How To Use

Read the WBS and execution graph together; qualified milestone/ID pairs are identities. Preserve dependencies and adverse cases; reuse existing owner issues. Plan review does not establish product proof.

## Decision Log

2026-10-30: operator approved #1405 balancing amendment. [Current lossless register](../v0.93.3/REALLOCATION_1405.json). Original #1296 and #1403 registers remain provenance. Scope approved; implementation, installed acceptance and release are not.

## Open Questions

Assign owners and exact accepted inputs at sprint activation. Measure C-SDLC removals/compatibility before implementation; retain existing privacy and recovery acceptance.

## Exit Criteria

For this repository, this applies to #1352 only. The other packages meet it in adl-polis. Every assigned outcome and required adverse case is accepted at exact input/candidate identities; review findings are resolved or explicitly dispositioned. No source/CI-only substitution for installed/live proof. Administrative cleanup is optional and asynchronous.
