> **Where this milestone is delivered (2026-12-24):** Only #1352 is still delivered in this repository, and v0.93.3 closes here when it is done. The other packages are delivered in adl-polis, and close there. [The status](STATUS_v0.93.3.md) lists each package with its issue, and [the record](REORGANIZATION_1439.md) says what moved and why. Acceptance, negative cases and dependencies of each package are unchanged in the plan, with one exception in delivery that the status names.

# v0.93.3 Next Milestone Handoff

## Metadata

Planning template set: 1.1.0. Milestone: v0.93.3. Date: 2026-10-30. Setup amendment: [#1405](https://github.com/agent-logic/agent-design-language/issues/1405). Planning owner: Planning #12. Moved to adl-polis: [#1439](https://github.com/agent-logic/agent-design-language/issues/1439). Worker #48 owns #1352.

## Status

Open. This repository still has to deliver #1352. The other packages are delivered in adl-polis, as [the status](STATUS_v0.93.3.md) lists. That a package is built or its issue is closed does not establish installed qualification or release acceptance. This plan grants no authority to implement, spend, deploy, restart, tag or release.

## Scope and acceptance

Hand off #1352 to [v0.93.4](../v0.93.4/README.md). The plan of v0.93.4 also names two inputs that adl-polis delivers now:

- FOUNDATION-CLOSE: the plugin foundations, accepted as a whole in [#233](https://github.com/agent-logic/adl-polis/issues/233), after [#155](https://github.com/agent-logic/adl-polis/issues/155), [#208](https://github.com/agent-logic/adl-polis/issues/208), [#209](https://github.com/agent-logic/adl-polis/issues/209), [#210](https://github.com/agent-logic/adl-polis/issues/210), [#214](https://github.com/agent-logic/adl-polis/issues/214), [#232](https://github.com/agent-logic/adl-polis/issues/232) and #1352
- CM-04: the proof of moves and descendants on installed nodes, in [#158](https://github.com/agent-logic/adl-polis/issues/158), [#215](https://github.com/agent-logic/adl-polis/issues/215)

v0.93.6 and v0.93.7 also depend on packages of v0.93.3. The record that [#233](https://github.com/agent-logic/adl-polis/issues/233) asks for says what they may rely on. For GHB, [#339](https://github.com/agent-logic/adl-polis/issues/339) completes that record.

The original setup authorized planning only. Subsequent issue-level delivery is recorded in the [current status ledger](STATUS_v0.93.3.md); this page adds no execution or release authority.

## Validation

PVF planning_contract for this setup: registry headings, JSON/YAML mirrors, source/link validity, complete allocation and acyclic qualified dependencies. Product work must later prove each acceptance and negative case through the owning installed consumer; schema, source or CI alone is not live qualification. Reuse unchanged exact-input evidence; no broad local Rust or paid qualification campaign for planning.

## GHB relocation acceptance boundary

The GHB packages, with the standing and continuity packages that they need, are delivered in adl-polis through the issues that [the status](STATUS_v0.93.3.md) names. Real standing, continuity and an evaluator that nobody can influence come before activation. The proof of Gate A and Gate B on an installed node is still required. All negative cases, resource bounds and legitimate outcomes without an improvement stay as they are.
