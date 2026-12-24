> **Where this milestone is delivered (2026-12-24):** Only #1352 is still delivered in this repository, and v0.93.3 closes here when it is done. The other packages are delivered in adl-polis, where they close in milestones of their own. [The status](STATUS_v0.93.3.md) lists each package with its issue, and [the record](REORGANIZATION_1439.md) says what moved and why. Acceptance, negative cases and dependencies of each package are unchanged in the plan, with one exception in delivery that the status names.

# v0.93.3 Milestone Checklist

## Metadata

Planning template set: 1.1.0. Milestone: v0.93.3. Date: 2026-10-30. Setup amendment: [#1405](https://github.com/agent-logic/agent-design-language/issues/1405). Planning owner: Planning #12. Moved to adl-polis: [#1439](https://github.com/agent-logic/agent-design-language/issues/1439). Worker #48 owns #1352.

## Purpose

38 planned work packages. Of these, 25 are open in adl-polis, 8 are built there with their installed proof still open, 1 (#1352) stays in this repository, and 4 that only coordinate the others are replaced by the milestones of adl-polis. The five sprints below are the order that was planned before, and are kept as a record. See [the status](STATUS_v0.93.3.md).

## Planning

- [ ] Review the complete scope and qualified dependency graph.
- [ ] Assign only the next sprint; reuse existing issues and preserve planned successors.
- [ ] #1352 is accepted. It is the only package that this repository still delivers.
- [x] Every other package has an issue in adl-polis, also for a proof that is still open, or only coordinated the others and is replaced.

## Execution Discipline

One accountable owner per admitted issue; native bind/start and issue-bound goal precede implementation. Independent review precedes a PR; merge only green at the reviewed head. Preserve source and evidence; administrative reconciliation and optional cleanup may run asynchronously. Do not create a second closeout PR or repeat tests/reviews merely to update records.

## Quality Gates

[Quality gate](QUALITY_GATE_v0.93.3.md) and PVF planning_contract for this setup: registry headings, JSON/YAML mirrors, source/link validity, complete allocation and acyclic qualified dependencies. Product work must later prove each acceptance and negative case through the owning installed consumer; schema, source or CI alone is not live qualification. Reuse unchanged exact-input evidence; no broad local Rust or paid qualification campaign for planning.

## Release Packaging

Prepare source/artifact lockset, public-safe notes and accepted limitations. No tags, releases, deployments or visibility changes are performed by planning.

## Post-Release

Optional reconciliation and safe cleanup preserve evidence; successor implementation requires activation.

## Exit Criteria

For this repository, this applies to #1352 only. The other packages meet it in adl-polis. Every assigned outcome and required adverse case is accepted at exact input/candidate identities; review findings are resolved or explicitly dispositioned. No source/CI-only substitution for installed/live proof. Administrative cleanup is optional and asynchronous.

## GHB relocation acceptance boundary

The GHB packages, with the standing and continuity packages that they need, are delivered in adl-polis through the issues that [the status](STATUS_v0.93.3.md) names. Real standing, continuity and an evaluator that nobody can influence come before activation. The proof of Gate A and Gate B on an installed node is still required. All negative cases, resource bounds and legitimate outcomes without an improvement stay as they are.
