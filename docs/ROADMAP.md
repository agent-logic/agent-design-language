# Roadmap and milestones

ADL's public repository owns language contracts, schemas and CLI dispatch.
Product implementations have [separate repository owners](REPOSITORIES.md).
For installation and a first local run, start with the [quickstart](../README.md).

## Published releases and current development

The latest published engineering milestone is [v0.93.1](https://github.com/agent-logic/agent-design-language/releases/tag/v0.93.1),
accepted ready to deploy, undeployed. The [release history](releases/milestones/README.md)
covers v0.92.0 through v0.93.1, including the administrative v0.92.2 record.
Current development/public CLI source is v0.93.2; it has no published release.

## Current work

The current delivery plan is [v0.93.2](milestones/v0.93.2/README.md):
CodeFriend Beta 1, enterprise security, and a separate GHB program Sprint 1 audit/spec/schema stream across the owning repositories.
Use its [created issue index](milestones/v0.93.2/ISSUES_v0.93.2.md) and
[execution graph](milestones/v0.93.2/EXECUTION_PLAN_v0.93.2.json) for scope and
ordering. Use the [December 11 delivery checkpoint](milestones/v0.93.2/STATUS_v0.93.2.md)
and [remaining closeout checklist](milestones/v0.93.2/MONDAY_CLOSEOUT_v0.93.2.md)
for present status. The [Sprint 2 preparation packet](milestones/v0.93.2/sprint-2-preparation/README.md)
records a newer checkpoint than the opening prose retained in the milestone
README. Planning pages and prepared cards do not establish delivered features.

[Public repository readiness #1318](https://github.com/agent-logic/agent-design-language/issues/1318)
is the separate cleanup wave for onboarding, safety, security intake and
controlled historical-material retention. Its seven children carry the work;
it is not a new product release or a replacement for the existing sprint plan.

## v0.93.3 delivery checkpoint — 2026-12-24

Only #1352 is still delivered in this repository, and v0.93.3 closes here when it is done. [The status](milestones/v0.93.3/STATUS_v0.93.3.md) lists where each of the 38 packages is delivered: 25 are open in adl-polis, 8 are built there with their installed proof still open, and 4 that only coordinated the others are replaced. This checkpoint does not activate work or approve a release.

## What is left of v0.93.4 to v0.94.1 — 2026-12-25

Much of these plans is built in adl-polis and csdlc now. Of their 66 packages, 21 are built, with nearly all their proof still open, 27 are open, 17 are replaced and 1 is not delivered. [The record](milestones/v0.93.4/REORGANIZATION_1450.md) has the numbers for each milestone. This opens no milestone and accepts nothing.

## Current allocation — 2026-11-04

| Milestone | Scope | Planned WPs |
| --- | --- | --- |
| [v0.93.2](milestones/v0.93.2/README.md) | Existing Beta Sprints 1–5 plus separate GHB program Sprint 1 | 36 |
| [v0.93.3](milestones/v0.93.3/README.md) | Interpreter-free public delivery (#1352). The Runtime v4, standing, continuity and GHB packages are delivered in adl-polis | 38 |
| [v0.93.4](milestones/v0.93.4/README.md) | C-SDLC v4 tooling. 2 built, 5 open. [What is left](milestones/v0.93.4/STATUS_v0.93.4.md) | 9 |
| [v0.93.5](milestones/v0.93.5/README.md) | Superseded/vacated GHB schedule; historical feature sources retained | 0 |
| [v0.93.6](milestones/v0.93.6/README.md) | Governance and social cognition. 8 built, 8 open. [What is left](milestones/v0.93.6/STATUS_v0.93.6.md) | 17 |
| [v0.93.7](milestones/v0.93.7/README.md) | Affect and humour. 6 built, 8 open. [What is left](milestones/v0.93.7/STATUS_v0.93.7.md) | 25 |

[Move of v0.93.3 to adl-polis](milestones/v0.93.3/REORGANIZATION_1439.md), and before it [the allocation of #1416](milestones/v0.93.3/REORGANIZATION_1416.md). Runtime #238 and its three GHB sprint umbrellas, #244/#245/#246, are closed. Existing Beta sprint numbering stays intact. Current GHB audit/spec work uses installed Runtime #232 without waiting for future foundation acceptance; later activation still requires actual accepted Runtime v4, standing/continuity and installed Gate A/B proof. Remaining governance and affect/humour retain their milestone boundaries. Counts include setup/review/release gates. Child issues/cards are created per activated sprint; planning authorizes no implementation or release.

## Milestone index

Milestones 1–5 were checked on **2026-12-11**. GitHub links show live scope and state;
tracked summaries retain dated planning and acceptance evidence. Counts are
omitted deliberately because they change independently of release acceptance.

| Milestone | GitHub state at check | Tracked scope and remaining outcome |
| --- | --- | --- |
| [v0.92.1](https://github.com/agent-logic/agent-design-language/milestone/1) | Closed, three retained backlog issues open | [Summary](archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.92.1/README.md"). Retained Runtime/Observatory backlog includes [#84](https://github.com/agent-logic/agent-design-language/issues/84) and [#251](https://github.com/agent-logic/agent-design-language/issues/251). The [published record](releases/milestones/v0.92.1.md) and historical backlog disposition remain distinct: milestone closure does not close retained backlog issues. Public ADL cleanup does not revive Unity work. |
| [v0.92.2](https://github.com/agent-logic/agent-design-language/milestone/2) | Closed | [Accepted handoff and explicit limitations](archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.92.2/NEXT_MILESTONE_HANDOFF_v0.92.2.md"). A closed milestone does not erase the retained deferrals. |
| [v0.93](https://github.com/agent-logic/agent-design-language/milestone/3) | Open, deferred planning | [Historical planning package](milestones/v0.93/README.md). Its original scope was subsequently split; follow the current [v0.93.2 allocation register](milestones/v0.93.2/REALLOCATION_1296.json) rather than treating the original candidate list as an active delivery commitment. Remaining scope needs explicit allocation and owner acceptance. |
| [v0.93.1](https://github.com/agent-logic/agent-design-language/milestone/4) | Closed | [Published engineering milestone record](releases/milestones/v0.93.1.md): accepted ready to deploy, undeployed. The older draft candidate remains historical evidence, not current publication status. No live Beta 1 launch is inferred. |
| [v0.93.2](https://github.com/agent-logic/agent-design-language/milestone/5) | Open | [Current plan](milestones/v0.93.2/README.md), [five sprint umbrellas](milestones/v0.93.2/ISSUES_v0.93.2.md), and [release criteria](milestones/v0.93.2/RELEASE_PLAN_v0.93.2.md). Integration, qualification, review and authorized launch remain distinct outcomes. |

No milestone was closed or issue reassigned by this documentation change.
Historical descriptions may predate the repository split or successor scope;
use the dated evidence and current issue links together. Do not infer that a
merged implementation, an empty issue list or a release tag proves deployment.

## What the versions mean

- **CLI/package version:** the version declared by that package and its release
  artifact. Read the matching manifest and release notes; packages need not
  share a milestone number.
- **Document/schema version:** the format or contract identified by that
  document/schema. It is not a promise that a similarly numbered CLI supports
  every historical or private-owner feature.
- **Milestone version:** a planning and acceptance grouping. It can include
  work across repositories and remain open after source changes merge.
- **Release:** an explicitly published, identified source or artifact set.
  [GitHub releases](https://github.com/agent-logic/agent-design-language/releases)
  are the publication record; a source-only release is not a prebuilt executable
  distribution or evidence of a deployed private product.

For older plans, use the [milestone directory](milestones/). Preserve their
historical claims as dated evidence rather than silently rewriting them into
current product promises.

## Forward MVP planning

[v0.94](milestones/v0.94/README.md), [v0.94.1](milestones/v0.94.1/README.md) and [v0.95](milestones/v0.95/README.md) remain candidate plans. The [127-feature crosswalk](planning/v095-reconciliation/FEATURE_CROSSWALK_1407.md) preserves each capability and its owner proof requirement. [Decisions and retained proposals](planning/v095-reconciliation/DECISIONS_AND_DEFERRALS_1407.md) distinguish unresolved MVP boundaries from independent/deferred products. No new allocation or execution is established by this reconciliation.
