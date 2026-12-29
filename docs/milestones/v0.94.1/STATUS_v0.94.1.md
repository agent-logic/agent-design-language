# v0.94.1 status — 2026-12-25

Payments, settlement and economic agency. Of the 7 planned work packages, 2 are built in adl-polis, 3 are open and 2 only coordinated or closed the others and are replaced. The milestone is not opened.

## Still missing

- An interface for payment rails (336).
- The decision whether to connect a real payment rail, x402 or Lightning. Nobody starts it before the owner decides (336).
- The proof with test credits on an installed node (337).

A bare number is an issue in adl-polis, which is a private repository.

## Open

| Package | Outcome | Issues |
| --- | --- | --- |
| WP-02 | Payment adapter boundary | [336](https://github.com/agent-logic/adl-polis/issues/336), [337](https://github.com/agent-logic/adl-polis/issues/337) |
| WP-03 | x402 and Lightning adapter surfaces | [336](https://github.com/agent-logic/adl-polis/issues/336) |
| WP-06 | Demo matrix and payment/economic proof candidates | [337](https://github.com/agent-logic/adl-polis/issues/337), [336](https://github.com/agent-logic/adl-polis/issues/336) |

## Built, with the proof still open

| Package | Outcome | Issues |
| --- | --- | --- |
| WP-04 | Settlement rules and accounting trace | [337](https://github.com/agent-logic/adl-polis/issues/337) |
| WP-05 | Economic agency boundary | [337](https://github.com/agent-logic/adl-polis/issues/337), [336](https://github.com/agent-logic/adl-polis/issues/336) |

“Built” means that the code and its document are on the main branch of adl-polis. They were read for this status, and not run. The proof on an installed node that the plan asks for is still open, and the issue has it.

## Replaced

WP-01 only coordinated the others. The milestones of adl-polis take its place.

WP-07 closed the milestone. The review in adl-polis issue 337 and the releases of adl-polis take its place. Whether an external or third-party review is wanted as well is for the owner to decide, in issue 337.

## A limit of what is built

The ledger, settlement and contract market work with test credits. They make no claim about real money. Of WP-05, the “performance-position surfaces” were not found, and issue 336 has them.

## What did not change

Outcomes, acceptance criteria, negative cases and dependencies stay as planned. This status opens no milestone and accepts nothing. Look at the issue before you act, because its state may have changed since. [The record](../v0.93.4/REORGANIZATION_1450.md) says why the plan was cut.
