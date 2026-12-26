# v0.93.3 status — 2026-12-24

## Overall

Of the 38 work packages, 25 are open in adl-polis, 8 are built there, 1 stays in this repository, and 4 only coordinated the others and are replaced. v0.93.3 closes in this repository when #1352 is done. The rest closes in adl-polis. The record lists its milestones, and the three issues without one.

“Built” means that the code and its tests are on the main branch of adl-polis. The code was read for this status, and not run. The proof on an installed node that the plan asks for is still open.

A closed issue does not establish installed qualification, deployment or a release. The state is that of 2026-12-24, so look at the issue before you act on it. adl-polis is a private repository. [The record](REORGANIZATION_1439.md) says why the work moved.

## Stays in this repository

| Package | Outcome | Issue |
| --- | --- | --- |
| ADL-1352 | Finish interpreter-free public delivery carryover | [#1352](https://github.com/agent-logic/agent-design-language/issues/1352) |

## Open in adl-polis

| Package | Outcome | Issues |
| --- | --- | --- |
| RV-01 | Resolve plugin lifecycle design findings | [#208](https://github.com/agent-logic/adl-polis/issues/208), [#210](https://github.com/agent-logic/adl-polis/issues/210) |
| RV-03 | Implement recoverable plugin generation transitions | [#210](https://github.com/agent-logic/adl-polis/issues/210) |
| RV-09 | Migrate versioned plugin state | [#210](https://github.com/agent-logic/adl-polis/issues/210) |
| RV-10 | Reconfigure a plugin atomically | [#210](https://github.com/agent-logic/adl-polis/issues/210) |
| RV-11 | Remove a plugin without breaking dependents | [#210](https://github.com/agent-logic/adl-polis/issues/210) |
| RV-04 | Run a governed process plugin | [#208](https://github.com/agent-logic/adl-polis/issues/208) |
| RV-05 | Run a bounded WASM component plugin | [#209](https://github.com/agent-logic/adl-polis/issues/209) |
| RV-06 | Prove cross-adapter module equivalence | [#209](https://github.com/agent-logic/adl-polis/issues/209) |
| RV-08 | Qualify installed plugin recovery and operations | [#155](https://github.com/agent-logic/adl-polis/issues/155), [#214](https://github.com/agent-logic/adl-polis/issues/214) |
| GOV-11 | Enforce delegated action authority | [#207](https://github.com/agent-logic/adl-polis/issues/207) |
| CM-02 | Migrate one citizen without conflicting active identity | [#156](https://github.com/agent-logic/adl-polis/issues/156), [#157](https://github.com/agent-logic/adl-polis/issues/157) |
| CM-04 | Qualify citizen migration and reproduction recovery | [#158](https://github.com/agent-logic/adl-polis/issues/158), [#215](https://github.com/agent-logic/adl-polis/issues/215) |
| GHB-WP03 | [GHB][WP03] Belief update and experiment selection | [#211](https://github.com/agent-logic/adl-polis/issues/211) |
| GHB-WP04 | [GHB][WP04] Candidate generation and archive | [#211](https://github.com/agent-logic/adl-polis/issues/211) |
| GHB-WP05 | [GHB][WP05] Isolated body builder and experiment executor | [#212](https://github.com/agent-logic/adl-polis/issues/212) |
| GHB-WP06 | [GHB][WP06] Independent evaluator and promotion decision | [#212](https://github.com/agent-logic/adl-polis/issues/212), [#162](https://github.com/agent-logic/adl-polis/issues/162) |
| GHB-WP08 | [GHB][WP08] Successor activation and rollback | [#159](https://github.com/agent-logic/adl-polis/issues/159) |
| GHB-WP09 | [GHB][WP09] Live GHB resident loop and Gate A | [#160](https://github.com/agent-logic/adl-polis/issues/160) |
| GHB-WP10 | [GHB][WP10] Bounded recursive improvement | [#161](https://github.com/agent-logic/adl-polis/issues/161) |
| GHB-WP11 | [GHB][WP11] Longitudinal qualification, fleet adoption and Gate B | [#162](https://github.com/agent-logic/adl-polis/issues/162), [#213](https://github.com/agent-logic/adl-polis/issues/213), [#338](https://github.com/agent-logic/adl-polis/issues/338) |
| GHB-WP12 | [GHB][WP12] Research evidence and operator documentation | [#213](https://github.com/agent-logic/adl-polis/issues/213), [#338](https://github.com/agent-logic/adl-polis/issues/338) |
| FOUNDATION-REVIEW | Accept Runtime foundation evidence | [#233](https://github.com/agent-logic/adl-polis/issues/233) |
| FOUNDATION-CLOSE | Close foundations and hand off | [#233](https://github.com/agent-logic/adl-polis/issues/233) |
| GHB-REVIEW | Accept GHB and its prerequisites | [#339](https://github.com/agent-logic/adl-polis/issues/339) |
| GHB-CLOSE | Hand off the GHB baseline | [#339](https://github.com/agent-logic/adl-polis/issues/339) |

On 2026-12-25, #213 and #233 were split, so that work which can start now does not wait for Gate B. #338 has the final claims about GHB, and #339 the acceptance of GHB as a whole.

## Built in adl-polis, with the proof on an installed node still open

| Package | Outcome | Issues for the open proof |
| --- | --- | --- |
| RV-02 | Adapt built-in components to the native plugin contract | [#232](https://github.com/agent-logic/adl-polis/issues/232) |
| RV-07 | Move provider instances to plugin configuration | [#232](https://github.com/agent-logic/adl-polis/issues/232) |
| GOV-01 | Enforce citizen and guest actor boundaries | [#232](https://github.com/agent-logic/adl-polis/issues/232) |
| GOV-02 | Evaluate trace-grounded rights and duties | [#232](https://github.com/agent-logic/adl-polis/issues/232) |
| GOV-03 | Apply evidence-backed standing transitions | [#232](https://github.com/agent-logic/adl-polis/issues/232) |
| CM-01 | Accept citizen migration and descendant identity contracts | [#232](https://github.com/agent-logic/adl-polis/issues/232) |
| CM-03 | Create a governed descendant with distinct identity | [#232](https://github.com/agent-logic/adl-polis/issues/232), [#158](https://github.com/agent-logic/adl-polis/issues/158), [#215](https://github.com/agent-logic/adl-polis/issues/215) |
| GHB-WP07 | [P1] Complete the governed resident-to-birthday activation path | [#232](https://github.com/agent-logic/adl-polis/issues/232) |

For RV-07 and GOV-01, reading the code did not settle every negative case. [#232](https://github.com/agent-logic/adl-polis/issues/232) names what is left.

## Replaced

WP-01, GHB-PROGRAM, GHB-S2, GHB-S3 only coordinated the others. The milestones of adl-polis take their place. The condition of WP-01, that v0.93.2 is accepted first, still applies to #1352.

## An exception: one criterion of RV-08

RV-08 also asks to keep the CodeFriend API and artifact contract. adl-polis does not deliver that, by decision of the owner. The criterion stays in the plan as not delivered, and nobody works on it now.

## Outside the 38 packages

Runtime #241 and #242 carried the label of this milestone, but are not in its plan. They continue as adl-polis [#205](https://github.com/agent-logic/adl-polis/issues/205) (people in the conversations of residents) and [#206](https://github.com/agent-logic/adl-polis/issues/206) (exchange between two installed Polises).

## What is still required

- Gate A needs an installed resident that completes the whole loop: observation, hypothesis and candidate, authorized experiment, measured result, belief update, authorized activation and a useful later task. Identity and useful work must continue after a restart.
- Gate B needs an independent evaluation, with held-out cases, of a bounded change to the improvement process, and a later cycle that uses that change.
- Standing, continuity, the integrity of the evaluator, failure, retry and all negative cases stay as planned. Tests of the source, closed issues and CI do not replace proof on an installed node.
- This status accepts no release. Tags, deployments, restarts, package changes and spending keep their own approvals.

## Earlier states

The state of 2026-12-01, with the list of issues in agent-logic-runtime, is in [the earlier version of this file](https://github.com/agent-logic/agent-design-language/blob/940ad2f844e0afd3806700cfb693d2ba9588d9e1/docs/milestones/v0.93.3/STATUS_v0.93.3.md). The `REORGANIZATION_*.md` files, the `REALLOCATION_*.json` files and `sources/` keep the original scope.
