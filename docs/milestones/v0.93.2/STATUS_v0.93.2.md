# v0.93.2 engineering checkpoint — December 24, 2026

The [scope amendment](SCOPE_AMENDMENT_v0.93.2.md) records the operator's decision
to close v0.93.2 as an ADL engineering milestone. The [1303 quality gate](QUALITY_GATE_v0.93.2.md)
and [carryover list](CARRYOVER_v0.93.2.md) are local closeout work, pending exact
validation/review and separately authorized publication. CodeFriend is being
replaced by codefriend-lite; #92/#172/#291 remain unfinished with original
acceptance preserved. No qualified or launched CodeFriend service is claimed.

Authenticated December 24 observation: #1302 closed as not planned; #1303–#1313
remain the eleven open ADL milestone issues. ADR #1429 and GHB #1413/#1414/#1415
are closed. Source/component evidence retains its original limits. No tag,
release, milestone closure or product requalification was performed by 1303.
The detailed documentation and release-tail refresh belongs to later issues.

The December 11 checkpoint below is historical and is superseded for current
status by this amendment and the dated evidence ledger.

---

# v0.93.2 delivery checkpoint — December 11, 2026

Current development milestone and public `adl` source version: **v0.93.2**.
The latest published engineering milestone is [v0.93.1](../../releases/milestones/v0.93.1.md),
accepted **ready to deploy, undeployed**. There is no v0.93.2 release publication
or whole-milestone acceptance in this update.

## Evidence and current state

This checkpoint uses authenticated issue observations on December 11, not a new
product qualification campaign. Closed components retain their original proof
limits; component closure is not integrated installed acceptance.

| Stream | Observed state | Remaining milestone outcome |
| --- | --- | --- |
| Opening and lifecycle simplification | ADL #1296/#1298 and C-SDLC #296–299 are closed | Reuse their accepted outcomes; do not repeat their implementation or green proof. |
| CI and installation sidecars | C-SDLC #205/#304 and ADL #1275 are closed | Preserve the existing exact-input evidence and current installation boundaries. |
| Enterprise security | Owner issues #9–17 are closed | Consume accepted component evidence in the actual Beta 1 integration; no broad requalification is implied. |
| Beta 1 | CodeFriend #139 integration, #128 qualification, #259 reporter defect and #92 launch are open; ADL #1302 remains open | Complete the exact combined candidate, installed/live scenarios, performance and launch evidence. |
| GHB program Sprint 1 | Runtime #239/#251/#244 and ADL #1413 are closed; ADL #1414 normative phases/invariants remains open | Finish the original normative specification and audit/contracts handoff before TAIL-01. Installed self-improvement in successor milestones is a separate scope. |
| ADR documentation | ADL #1429 is closed | Reuse its decision coverage and preserve proposed-versus-accepted decision boundaries. |
| Release tail | ADL #1303–1313 remain open | Quality, documentation/publication, independent reviews, findings disposition, successor handoff and authorized ceremony still require actual acceptance. |

The [Monday closeout checklist](MONDAY_CLOSEOUT_v0.93.2.md) orders the remaining
work. It does not activate stopped work, grant spend, waive a scenario or promise
that every gate will pass by a date.

## Planning and historical wording

The opening decision [#1296](OPENING_1296.md), allocation JSON, dependency graph,
original requirements and negative cases retain their identities. Opening-era
sentences such as “only C-SDLC is activated” no longer describe current delivery.
Use this checkpoint for status and the original source for acceptance criteria.
Successor component work can progress without making v0.93.3 the current released
version or silently removing unfinished v0.93.2 obligations.

## Observation sources

- [ADL v0.93.2 milestone](https://github.com/agent-logic/agent-design-language/milestone/5)
- [Original issue/sprint index](ISSUES_v0.93.2.md) and [current allocation](../v0.93.3/REORGANIZATION_1416.md)
- [CodeFriend integration](https://github.com/agent-logic/codefriend/issues/139), [qualification](https://github.com/agent-logic/codefriend/issues/128), [reporter defect](https://github.com/agent-logic/codefriend/issues/259), [launch](https://github.com/agent-logic/codefriend/issues/92)
- [GHB normative phases](https://github.com/agent-logic/agent-design-language/issues/1414)
- [Documentation/release refresh #1432](https://github.com/agent-logic/agent-design-language/issues/1432)
