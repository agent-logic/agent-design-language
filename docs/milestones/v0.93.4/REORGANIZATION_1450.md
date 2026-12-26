# The plans v0.93.4 to v0.94.1 shrink to what is missing — ADL #1450

Date: 2026-12-25. Approved by the owner on that day. This is a change of the plan, and claims no implementation or acceptance.

## Why

These plans were made before adl-polis and csdlc existed. Much of what they describe is built there now, and the plans still asked to build it. Only what is missing should be planned.

## What the match found

| Milestone | Packages | Built | Open | Replaced | Not delivered |
| --- | --- | --- | --- | --- | --- |
| [v0.93.4](../v0.93.4/STATUS_v0.93.4.md) | 9 | 2 | 5 | 1 | 1 |
| [v0.93.6](../v0.93.6/STATUS_v0.93.6.md) | 17 | 8 | 8 | 1 | 0 |
| [v0.93.7](../v0.93.7/STATUS_v0.93.7.md) | 25 | 6 | 8 | 11 | 0 |
| [v0.94](../v0.94/STATUS_v0.94.md) | 8 | 3 | 3 | 2 | 0 |
| [v0.94.1](../v0.94.1/STATUS_v0.94.1.md) | 7 | 2 | 3 | 2 | 0 |
| All | 66 | 21 | 27 | 17 | 1 |

v0.93.5 has no packages, and does not change.

The code and documents on the main branches of adl-polis and csdlc were read for this, and nothing was run. A package with a material part missing counts as open. An independent review compared the packages with the code, and five moved from built to open because of it. “Built” is not “accepted”. The proof that the plan asks for stays open, and has an issue.

## What changed

- Each milestone has a status that begins with what is still missing.
- Each package has a `delivery` field in the plan data, with its state, repository and issues.
- Eight new issues in adl-polis, 330 to 337, take what no issue covered. The criteria of the C-SDLC packages that are still open are on csdlc issue 5 and #1435.
- The packages that only coordinated or closed a milestone are replaced. Issue 337 has the criteria of those that closed one.
- In v0.93.3, two issues of adl-polis were split, so that work which can start now does not wait for Gate B: 213 (now also 338) and 233 (now also 339).

## What did not change

Every outcome, acceptance criterion, negative case and dependency is word for word as before. The number of packages is the same, and none is removed. The registers #1403, #1405, #1407 and #1416 stay as they are.

## What is not delivered

- CS4-04, reading and migrating the state of C-SDLC v3, by decision of the owner.
- The CodeFriend interface in QUALIFY, by the decision that the status of v0.93.3 records for RV-08.

## Left to the owner

- Whether to connect a real payment rail (336).
- Whether an external or third-party review is wanted besides the independent one (337).
- When each of the new issues is done. None has a milestone yet.
