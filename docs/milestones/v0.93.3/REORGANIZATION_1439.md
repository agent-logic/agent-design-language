# Move of v0.93.3 to adl-polis — ADL #1439

Date: 2026-12-24. Approved by the owner on that day. This is a change of the plan, and claims no implementation or acceptance.

## What moved

Until now, 32 of the 38 work packages belonged to agent-logic-runtime. The Runtime is now built anew in `agent-logic/adl-polis`. Work on the rest of v0.93.3 in the old repository would have to be done twice.

- 21 packages are open in adl-polis. Where no issue covered a package, a new one was made (#205 to #215), with the negative cases that adl-polis did not cover yet.
- 8 packages were already built in adl-polis. Their proof on an installed node is still open.
- 8 packages only coordinate or review the others: WP-01, FOUNDATION-REVIEW, FOUNDATION-CLOSE, GHB-PROGRAM, GHB-S2, GHB-S3, GHB-REVIEW and GHB-CLOSE. The four reviews of each change and the milestones of adl-polis replace them.
- #1352 stays here. v0.93.3 closes in this repository when it is done.

[The status](STATUS_v0.93.3.md) has the full list. In [the execution graph](EXECUTION_PLAN_v0.93.3.json) and its two mirrors, each package has a `delivery` field with its state and its issues.

## What did not change

Outcomes, acceptance criteria, negative cases, resource bounds and dependencies are word for word as before. The sprints stay in the documents as the order that was planned. The earlier registers [#1403](REORGANIZATION_1403.md), [#1405](REORGANIZATION_1405.md) and [#1416](REORGANIZATION_1416.md) stay as they are.

## The milestones in adl-polis

| Milestone | Issues |
| --- | --- |
| Cloud Polises live | 155 to 158, 206, 207, 214, 215 |
| GHB in a live resident | 159, 160, 211 to 213 |
| Plugins and rooms | 205, 208 to 210 |

#161 and #162, for GHB-WP10 and GHB-WP11, follow after Gate A and have no milestone yet.

## The old issues

Runtime #238, #241, #242, #245, #246, #313 and #315 were closed on 2026-12-24, each with links to the issues that continue it. No branch was deleted.

## What v0.93.4 needs from here

Its plan depends on FOUNDATION-CLOSE and CM-04. The first is delivered by adl-polis #208 to #210, the second by #158 and #215.
