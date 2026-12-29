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

# v0.93.2 closeout target — Monday, December 14, 2026

Current development remains v0.93.2. This is the remaining-work list checked on
December 11, not a milestone acceptance receipt or a change to its requirements.
Beta 1 is the main delivery path. Existing completed work should be consumed,
not rebuilt or repeatedly requalified.

## Remaining work in delivery order

| Priority | Outcome required to finish | Existing owner / tracker | Completion evidence |
| --- | --- | --- | --- |
| 1 | Finish the reporting/accounting repair and concurrent Website consumers, then integrate whole-repository autoscaling with the actual execution path. Preserve saved results and usage. | Existing CodeFriend delivery owners; [integration #139](https://github.com/agent-logic/codefriend/issues/139), [reporter #259](https://github.com/agent-logic/codefriend/issues/259) | Reviewed fixes, current required CI and one exact combined source/artifact lockset; no substitute packet-worker-only proof. |
| 2 | Qualify and deploy the combined Beta 1 candidate with its supported install, upgrade, rollback and replacement-boot path. | CodeFriend delivery owner; [qualification #128](https://github.com/agent-logic/codefriend/issues/128), ADL [Sprint 4 #1302](https://github.com/agent-logic/agent-design-language/issues/1302) | Exact installed pair and real boot/recovery evidence; integrate the already accepted enterprise-security components. |
| 3 | Complete live performance and product acceptance. | Existing Beta 1 qualification owner; [#128](https://github.com/agent-logic/codefriend/issues/128) | Whole ADL repository/all four reports meets the existing under-15-minute requirement; substantially faster unchanged/changed-source runs; the selected 10-repository results with timings, usage/costs and report quality; all 24 journeys, exports/diagrams, recovery and automation. Preserve failed or excluded outcomes explicitly. |
| 4 | Accept and launch the actual invited Beta 1 scope, with release/rollback package, operating notes and support readiness. | Existing launch owner; [CF #92](https://github.com/agent-logic/codefriend/issues/92) | Recorded launch decision and observed deployment for the accepted scope; reconcile unresolved operations/results/usage and stop unused CodeFriend instances through their owner. |
| Parallel | Finish GHB Sprint 1's normative phases/invariants and its audit/spec/contracts handoff. | Existing GHB specification owner; [ADL #1414](https://github.com/agent-logic/agent-design-language/issues/1414) | Required transitions, rejection/recovery, stop/replay, provenance and protected/mutable surfaces accepted against the baseline. Reuse closed Runtime #239/#251/#244 and ADL #1413. Installed successor Gate A/B work is not silently added to this milestone. |
| 5 | Assemble one consistent milestone quality/review packet from the exact accepted evidence. Resolve findings or record an explicitly accepted deferral without counting it as a pass. | Planning and existing review owners; ADL [#1303](https://github.com/agent-logic/agent-design-language/issues/1303), [#1304](https://github.com/agent-logic/agent-design-language/issues/1304), [#1305](https://github.com/agent-logic/agent-design-language/issues/1305), [#1306](https://github.com/agent-logic/agent-design-language/issues/1306), [#1307](https://github.com/agent-logic/agent-design-language/issues/1307), [#1308](https://github.com/agent-logic/agent-design-language/issues/1308) | Quality and documentation/publication acceptance; original internal and external/third-party review obligations; every finding disposition retained. Reuse applicable green proof instead of repeating ceremonies. |
| 6 | Reconcile successor planning already produced, accept the handoff, and complete the authorized v0.93.2 release ceremony. | Planning/release owners; ADL [#1309](https://github.com/agent-logic/agent-design-language/issues/1309), [#1310](https://github.com/agent-logic/agent-design-language/issues/1310), [#1311](https://github.com/agent-logic/agent-design-language/issues/1311), [#1312](https://github.com/agent-logic/agent-design-language/issues/1312), [#1313](https://github.com/agent-logic/agent-design-language/issues/1313) | Reuse closed setup #1403 and the approved allocation; retain unfinished work and exact owners. Observe the authorized release/tag/assets and close the milestone only after its required outcomes are accepted. |

## Already delivered inputs to reuse

- ADL opening/lifecycle umbrella #1296/#1298 and C-SDLC #296–299 are closed.
- C-SDLC CI #205, install-identity sidecar #304 and ADL adapter #1275 are closed.
- Enterprise-security issues #9–17 are closed; their component evidence still
  needs to be consumed in the integrated Beta 1 acceptance.
- ADR documentation #1429 and the successor setup #1403 are closed. Their
  proposed/accepted and installed-qualification boundaries remain unchanged.
- The public release/documentation refresh in [#1432](https://github.com/agent-logic/agent-design-language/issues/1432)
  is bookkeeping through v0.93.1, not a substitute for v0.93.2 product acceptance.

## Monday decision

The intended sequence is product repairs and integration, exact staging
qualification, acceptance and review, then launch/release. Keep the work moving
in parallel where ownership and dependencies allow. If a required gate remains
open, report its precise outcome and owner; do not declare the milestone complete
from a date, a source merge, a closed component issue or an empty queue.
