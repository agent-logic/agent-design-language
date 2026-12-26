# v0.93.4 status — 2026-12-25

C-SDLC v4 tooling. Of the 9 planned work packages, 2 are built in csdlc, 5 are open, 1 only coordinated the others and is replaced and 1 is not delivered, by decision of the owner. The milestone is not opened.

## Still missing

- The measurement of the overhead that this plan asks for, and an independent test of the whole path. A first pilot with 20 merged issues has run, and did not measure this (csdlc 5).
- The reuse of proof after a small change, and a check on macOS (csdlc 5).
- The switch of this repository to csdlc, after v0.93.2 closes (#1435).

csdlc and adl-polis are private repositories.

## Open

| Package | Outcome | Issues |
| --- | --- | --- |
| CS4-01 | Measure and map the current workflow | [csdlc 5](https://github.com/agent-logic/csdlc/issues/5) |
| CS4-05 | Implement the accepted simplification | [csdlc 5](https://github.com/agent-logic/csdlc/issues/5) |
| CS4-06 | Qualify workflow overhead and failure recovery | [csdlc 5](https://github.com/agent-logic/csdlc/issues/5) |
| REVIEW | Review tooling and foundation candidates | [csdlc 5](https://github.com/agent-logic/csdlc/issues/5) |
| RELEASE | Accept compatibility cutover and handoff | [#1435](https://github.com/agent-logic/agent-design-language/issues/1435) |

## Built

| Package | Outcome | Issues |
| --- | --- | --- |
| CS4-02 | Review the simpler state and command design | none |
| CS4-03 | Prototype and measure the minimum path | [csdlc 5](https://github.com/agent-logic/csdlc/issues/5) |

“Built” means that code or a design, with its document, is on the main branch. It was read for this status, and not run. The issue has the proof that the plan asks for. A row without an issue has no proof of its own to give.

## Replaced

WP-01 only coordinated the others. The design of csdlc takes its place.

## Not delivered

CS4-04 asks to read the state of C-SDLC v3 and to migrate it. csdlc does not do that, by decision of the owner: issues that began on v3 finish there, and v4 takes new issues only. The criterion stays in the plan as not delivered.

RELEASE also asks to accept the standing and continuity packages of v0.93.3. [Their status](../v0.93.3/STATUS_v0.93.3.md) names the issues.

## What did not change

Outcomes, acceptance criteria, negative cases and dependencies stay as planned. This status opens no milestone and accepts nothing. Look at the issue before you act, because its state may have changed since. [The record](REORGANIZATION_1450.md) says why the plan was cut.
