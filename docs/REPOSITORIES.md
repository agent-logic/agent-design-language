# Agent Logic repositories

This map describes ownership after the repository split. Repository access may
require authorization. An ownership entry is not a release, deployment or installed
qualification claim. Each repository owns its current setup and validation guide.

| Repository | Responsibility |
| --- | --- |
| [agent-design-language](https://github.com/agent-logic/agent-design-language) | Public ADL language, contracts and CLI; coordinates the split. |
| [cognitive-sdlc](https://github.com/agent-logic/cognitive-sdlc) | C-SDLC v3, for issues that were started on it: native issue lifecycle, package admission, review/publication and terminal reconciliation. |
| [csdlc](https://github.com/agent-logic/csdlc) | C-SDLC v4, for new issues: plan, checks, four reviews and merge. Run it through `tools/csdlc`. |
| [agent-logic-runtime](https://github.com/agent-logic/agent-logic-runtime) | Runtime kernel, execution, Guardian, CSM and Observatory; versioned shared product library. |
| [universal-tool-schema](https://github.com/agent-logic/universal-tool-schema) | Provider-neutral descriptive tool schema; validity does not grant execution authority. |
| [codefriend](https://github.com/agent-logic/codefriend) | CodeFriend, the current product. Called codefriend-lite until December 25, 2026. |
| [codefriend-archive](https://github.com/agent-logic/codefriend-archive) | The earlier CodeFriend product CLI, agent and server, kept for its history. Called codefriend until December 25, 2026. |
| [agent-logic-infrastructure](https://github.com/agent-logic/agent-logic-infrastructure) | Cloud, build and deployment infrastructure; consumes reviewed product artifacts. |
| [agent-logic-enterprise-security](https://github.com/agent-logic/agent-logic-enterprise-security) | Optional enterprise policy adapter; Runtime retains enforcement authority. |
| [the-cognitive-stack](https://github.com/agent-logic/the-cognitive-stack) | Private podcast editorial, production, media and feed sources; existing public feed URL and publication approvals remain unchanged. |
| [agent-logic.ai](https://github.com/agent-logic/agent-logic.ai) | Agent Logic website and its infrastructure. |
| [codefriend.ai](https://github.com/agent-logic/codefriend.ai) | CodeFriend website and site-specific services; separate from the product repository. |
| [strategic-cognitive-reserve](https://github.com/agent-logic/strategic-cognitive-reserve) | Open-weight asset preservation, inventory and continuity operations. |
| [general-intelligence-paper-private](https://github.com/agent-logic/general-intelligence-paper-private) | General intelligence manuscript, citations, figures and review records. |
| [godel-hadamard-bayes-paper](https://github.com/agent-logic/godel-hadamard-bayes-paper) | Gödel-Hadamard-Bayes manuscript and supporting research artifacts. |
| [cognitive-sdlc-paper](https://github.com/agent-logic/cognitive-sdlc-paper) | Cognitive software development lifecycle manuscript and supporting research artifacts. |

## Links to CodeFriend in older records

In the evening of December 25, 2026 (Pacific time), codefriend was renamed to
codefriend-archive, and codefriend-lite, its replacement, took the name codefriend.
In everything written before the rename, a link to agent-logic/codefriend, and a CodeFriend
issue or pull request number, means agent-logic/codefriend-archive. This includes all records
of milestones up to v0.93.2, whatever their date. Links with the old name open the new
repository, where the same number can be something else.

## Dependency and workflow boundaries

Public ADL builds its retained public packages. Private owners build and qualify
their own products. A consumer uses the reviewed versioned package/interface and
its authenticated identity; sibling checkouts and mutable latest artifacts are
not substitutes. Runtime produces the shared product library and policy interface;
the earlier CodeFriend and Enterprise Security document their respective acquisition contracts.

For issues that finish on C-SDLC v3, Cognitive-SDLC supplies the lifecycle executable and
matching manuals. Use the
exact executable admitted for the target repository. A source checkout, downloaded
ZIP or successful manual lookup alone establishes no operational authority.
See [package manual lookup](csdlc-v3/man/README.md).

Websites and papers have their own deployment/publication boundaries. Reading or
editing their documentation grants no deployment, data collection, model download,
cloud spend or manuscript submission authority.

The [#1269 refresh](https://github.com/agent-logic/agent-design-language/issues/1269)
tracks per-repository documentation changes and no-change decisions. Historical
ADL milestones, ADRs and custody records remain evidence of their original state.

The [document inventory](repository-split/DOCUMENTATION_INVENTORY_1269.md) lists
the primary documents and related candidates by reviewed repository revision.
It is an audit scope, not a claim that every candidate needs a change.

See the [delivery checklist](repository-split/DOCUMENTATION_DELIVERY_1269.md) for
all 13 PRs, retained-document decisions, validation and adapter follow-up.

## Independent evaluation and new-owner planning boundary

[ATEC](https://github.com/agent-logic/atec) and [AVP](https://github.com/agent-logic/avp) have independent evaluation/proof work; their names here establish neither delivered qualification nor inclusion in ADL MVP. The v0.95 D03 decision must verify the selected repository/interface/revision and evidence or explicitly record non-consumption. UTS owns its descriptive specification and SDKs; Runtime retains ACC execution/authorization and benchmark ownership. Read current owner release/adoption evidence before asserting UTS1.1 or Python/TypeScript SDK readiness. No new grants, binary activation or product publication follows from this owner map.

## v0.93.2 carryover

The ADL engineering closeout
preserves the earlier CodeFriend's #92/#172/#291 in the [carryover register](milestones/v0.93.2/CARRYOVER_v0.93.2.md)
with their original criteria; destination issue assignment and acceptance are
pending. This direction does not qualify or launch either product. Subsequent
milestones belong to each repository rather than a shared omnibus milestone.
