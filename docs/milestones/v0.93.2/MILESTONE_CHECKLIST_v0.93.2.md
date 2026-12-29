> **1311 internal planning review:** [Assessment](PLANNING_REVIEW_1311.md) passed
> 12 assertions over 23 source files, with no actionable findings. Original
> carryovers, proposed-only old planning and Daniel-owned deferrals remain intact.
> Internal planning review is not external review or product qualification.
> Stop before #1312, tags, releases and milestone closure for approval.

> **1310 proposal checkpoint:** [Old planning replacements](PLANNING_REPLACEMENT_PROPOSAL_1310.md)
> are documented only, pending Daniel. No old issue or historical plan is changed
> or closed. Original criteria/latest accepted owner routing remain; #1311 review
> and #1312 release/closure approval are separate.

> **1309 owner handoff:** [Repository-owned planning](REPOSITORY_HANDOFF_1309.md)
> preserves all original obligations and latest #1439 routing. Detailed successor
> milestones and unaccepted product mapping remain Daniel-owned decisions. No
> product qualification, launch or future activation; stop before #1312 and release.

> **1308 findings checkpoint:** the [scoped register](FINDINGS_AND_CARRYOVER_1308.md)
> records two historical accepted review findings and three delivery corrections,
> all resolved at their accepted source revisions. Product carryover remains
> unqualified with successor adoption pending; external review remains deferred
> to Daniel for v0.93.3, not passed or replaced. Later gates and release approval
> are still pending. Source proof/review/CI remain separate delivery gates for
> this register. 1309–1311 are authorized in order; stop before 1312, tags, releases or milestone closure.

> **1307 deferral checkpoint:** 1303–1306 are merged and closed. The
> [external-review disposition](EXTERNAL_REVIEW_DEFERRAL_1307.md) records
> **deferred**, owner **Daniel**, reconsideration **v0.93.3**. External review was
> not performed or passed; internal review is not a replacement. Closing 1307
> records that disposition only. Its source proof/review/CI remain separate
> delivery gates. Stop before 1308, tags, releases or milestone closure for approval.

> **1306 internal review checkpoint:** 1303–1305 are merged and closed.
> [1305 / PR1442](https://github.com/agent-logic/agent-design-language/pull/1442)
> merged at `fc2a7dc59459fb3822f6a11dd84d60a66b24b6d8`, after all eight CI jobs passed.
> The [actual internal review](INTERNAL_REVIEW_1306.md) accepts the pinned ADL
> engineering scope with explicit deferrals and no actionable findings. Its own
> source proof, pre-PR review and CI remain separate delivery gates. External
> review remains deferred to Daniel for v0.93.3; no release or milestone closure.

# Current ADL engineering closeout — December 24, 2026

The [approved scope amendment](SCOPE_AMENDMENT_v0.93.2.md) supersedes the
product-launch path below for current v0.93.2 closeout. [1303](QUALITY_GATE_v0.93.2.md)
is merged and closed through [PR 1438](https://github.com/agent-logic/agent-design-language/pull/1438),
merge `28475b7afd791e7461b23ffb9ed615785e40add6`, reviewed source
`1dd652deec47b60fed459d192898181eb99f298b`.

CodeFriend is not qualified or launched. Original CodeFriend #92/#172/#291
acceptance is preserved in the [carryover register](CARRYOVER_v0.93.2.md) for
codefriend-lite planning; destination issue acceptance remains pending. Each
repository will own its milestones. No new omnibus successor is activated.

1304 supplies the [documentation review and handoff](DOCUMENTATION_REVIEW_1304.md).
1305 finalizes release text; 1306 performs internal review; 1307 records Daniel's
external-review deferral for reconsideration in v0.93.3. Internal review does not
replace external review, and deferred does not mean passed. Those issues require
their own delivery evidence. 1308 and later work require a further operator decision.
Tags, release publication and milestone closure require separate explicit approval.

The text below is preserved historical planning, not current status or acceptance.

---

> **Current #1416 routing (2026-11-04):** GHB program Sprint 1 is an additional stream (milestone index 6); the existing Beta Sprints 1–5 and release-tail order remain intact. GHB-PREP → GHB-WP00 → GHB-WP01 → GHB-WP02 must finish before TAIL-01 quality acceptance, without blocking unrelated active Beta Sprint 4. Audit/spec work uses current installed Runtime #232; future foundations are explicit gaps, never assumed accepted. See [lossless relocation register](../v0.93.3/REALLOCATION_1416.json) and [three-sprint decision](../v0.93.3/REORGANIZATION_1416.md). Planning is not execution, spend, installed qualification or release authority.

# v0.93.2 Milestone Checklist

## Metadata

Planning template set: 1.1.0. Target: v0.93.2. Setup issue: ADL #1296. Owner of planning: Planning #12. Product execution follows the owning repositories and the [dated delivery checkpoint](STATUS_v0.93.2.md).

## Status

Opening and initial lifecycle work are closed; Beta 1 integration/qualification, GHB normative specification and milestone review/release gates remain open. See the [December 11 delivery checkpoint](STATUS_v0.93.2.md) for actual issue observations. No deployment, provider spend, release or Runtime restart is authorized by these documents.

## Planning

- [ ] Reconciled graphs and allocation independently reviewed.
- [ ] Concrete issue identities and owners assigned before execution.
- [ ] Acceptance denominator and supported contracts agreed.

## Execution Discipline

- [ ] All required package outcomes and adverse cases accepted.
- [ ] No duplicate work, unsupported platform claims or unintended deployment.

## Quality Gates

- [ ] INTEGRATE and QUALIFY accepted.
- [ ] Findings resolved or explicitly dispositioned.

## Release Packaging

- [ ] Exact candidate and separate release/launch approval recorded.
- [ ] Release-tail obligations complete.

## Post-Release

- [ ] Successor handoff retains unresolved/deferred work and truthful evidence.

## Exit Criteria

Unchecked items are not completed by this planning update.

## Approved sidecars

The operator explicitly included these two existing issues in v0.93.2. They remain outside the 31 core work packages and numbered sprint counts; total tracked scope is 33 identities. Reuse both issues without duplication. Current sidecar disposition is recorded in the [dated checkpoint](STATUS_v0.93.2.md); inclusion in this original plan is not a completion claim. Record each sidecar disposition at milestone review.

- [ADL-1275](https://github.com/agent-logic/agent-design-language/issues/1275): Reconcile post-split repository adapters and native lifecycle admission.
- [CSDLC-304](https://github.com/agent-logic/cognitive-sdlc/issues/304): Preserve C-SDLC installation identity across filesystem remounts.

## GHB relocation acceptance boundary

GHB program Sprint 1 is an additional stream (milestone index 6); the existing Beta Sprints 1–5 and release-tail order remain intact. GHB-PREP → GHB-WP00 → GHB-WP01 → GHB-WP02 must finish before TAIL-01 quality acceptance, without blocking unrelated active Beta Sprint 4. Audit/spec work uses current installed Runtime #232; future foundations are explicit gaps, never assumed accepted. No new later-child issues or cards are authorized by this planning amendment. Preserve all existing negative cases, resource bounds and legitimate non-improvement outcomes.
