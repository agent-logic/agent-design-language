# v0.93.2 ADL engineering quality gate — issue 1303

## Current scope and result boundary

The operator-approved [scope amendment](SCOPE_AMENDMENT_v0.93.2.md) closes this
milestone as ADL engineering work. **CodeFriend is not qualified or launched by
this gate.** Product acceptance is retained in the [carryover list](CARRYOVER_v0.93.2.md).
This local candidate is prepared for focused validation and independent review;
publication, merge, release and milestone closure remain unperformed. Gate
execution receipts and review must identify the actual candidate revision.

Authenticated observation: `2026-12-24T17:58:26.766923+00:00`. ADL milestone 5 remains open
with exactly eleven issues, 1303–1313. #1302 is closed as `NOT_PLANNED`.
CodeFriend #128/#139/#259/#273 are also `NOT_PLANNED`; #92/#172/#291 remain open.
These are tracker dispositions, not actual launch or qualification outcomes.
No CodeFriend/Runtime qualification, provider, cloud, deployment or load checks are claimed by 1303. Public ADL library validation is recorded separately below.

## Engineering denominator and evidence

All **38** original package identities are retained: **25 retained source or
documentation outcomes, 3 carried product gates, 10 pending tail gates**.
The 50-issue authenticated observation includes umbrellas, sidecars and
successor owner issues; it is an observation count, not a passed-scenario count.
The [machine-readable ledger](evidence/1303-engineering-ledger.json) preserves
original acceptance/adverse cases, tracker reasons and actual closing PR head
and merge identities where surfaced. A missing closing PR is recorded without
inventing delivery evidence. The existing [pinned owner evidence register](../../architecture/adr/issue-1429/EVIDENCE_REGISTER.md)
retains attributed review and source limits; its historical dates remain explicit.

| Package | Engineering disposition | Owner evidence / remaining obligation |
| --- | --- | --- |
| WP-01 | retained_source | [issue #1296](https://github.com/agent-logic/agent-design-language/issues/1296) closed/completed; [PR #1297](https://github.com/agent-logic/agent-design-language/pull/1297) head `1c5f164ca8d2eac35b9d1b16a98e136f5021f4b7` merge `74c5431062974e410e41d315088beb68b18a63d1` |
| CSDLC-296 | retained_source | [issue #296](https://github.com/agent-logic/cognitive-sdlc/issues/296) closed/completed; [PR #306](https://github.com/agent-logic/cognitive-sdlc/pull/306) head `0597970e2ee05cc303e2e0e213e9f2b134622e14` merge `87519cede76206612641ee03fc18f9b5bdd5efe0` |
| CSDLC-297 | retained_source | [issue #297](https://github.com/agent-logic/cognitive-sdlc/issues/297) closed/completed; [PR #305](https://github.com/agent-logic/cognitive-sdlc/pull/305) head `1ec0f8cfd626f208e7c1e93c837e94a22077a4c3` merge `a78581b2a7760b316a15bbcad130e4692114211a` |
| CSDLC-298 | retained_source | [issue #298](https://github.com/agent-logic/cognitive-sdlc/issues/298) closed/completed; [PR #307](https://github.com/agent-logic/cognitive-sdlc/pull/307) head `be2cafab932682364c5012be304be701f88b5ecb` merge `5d22802faf055921bfe2ac56b1c0ef94252d1341` |
| CSDLC-299 | retained_source | [issue #299](https://github.com/agent-logic/cognitive-sdlc/issues/299) closed/completed; [PR #308](https://github.com/agent-logic/cognitive-sdlc/pull/308) head `d951a7cefb2dd2fd81d2de99964045f4cbf1e349` merge `007f84b4a98ba2c38767f67dadc88a142e1cfa88` |
| CF-B1-01 | retained_source | [issue #120](https://github.com/agent-logic/codefriend/issues/120) closed/completed; [PR #131](https://github.com/agent-logic/codefriend/pull/131) head `5fce8b307827cea4560ee8193887f83e89144b1a` merge `5a60074b61a023e8aae5de1879675200c6ef2c15` |
| WP-S1 | retained_source | [issue #9](https://github.com/agent-logic/agent-logic-enterprise-security/issues/9) closed/completed; [PR #18](https://github.com/agent-logic/agent-logic-enterprise-security/pull/18) head `da372408a1035ea4c71d975bf862fe3f1a8bc1f5` merge `644454c87ff8fdd1597168e654fc02950f021448` |
| CF-B1-02 | retained_source | [issue #121](https://github.com/agent-logic/codefriend/issues/121) closed/completed; [PR #146](https://github.com/agent-logic/codefriend/pull/146) head `23772bbe01315a7bb027b6f632afaf91d926f12e` merge `036be29f90ae6fc1d6e000fa03d8105c32dc0d9b` |
| CF-B1-03 | retained_source | [issue #123](https://github.com/agent-logic/codefriend/issues/123) closed/completed; [PR #134](https://github.com/agent-logic/codefriend/pull/134) head `11e06ee04aa6b38412e0eeca15ae7963f40aa33d` merge `dfade33d2ed87be7622cbf93b81b165b52a533c3` |
| WP-S2 | retained_source | [issue #10](https://github.com/agent-logic/agent-logic-enterprise-security/issues/10) closed/completed; [PR #19](https://github.com/agent-logic/agent-logic-enterprise-security/pull/19) head `9bc4778d9a3eebff0682844d4a2e2311d5eb05e4` merge `06cd3e80d32610f2e360d0824a3195c7f43eb8e5` |
| WP-S3 | retained_source | [issue #12](https://github.com/agent-logic/agent-logic-enterprise-security/issues/12) closed/completed; [PR #22](https://github.com/agent-logic/agent-logic-enterprise-security/pull/22) head `b810e1cfff3b8ffa95eec23a28260a11de73bfe7` merge `ee544fa29ec1a123b6d6ee1e0d7a6253ace39191` |
| WP-S4 | retained_source | [issue #14](https://github.com/agent-logic/agent-logic-enterprise-security/issues/14) closed/completed; [PR #20](https://github.com/agent-logic/agent-logic-enterprise-security/pull/20) head `b9d35ba5b28b508e75e50051eca6a535157cf0b3` merge `6b0bd11ba7afbdc4e7792aa6c4b900fb5d7cf1e2` |
| WP-S5 | retained_source | [issue #15](https://github.com/agent-logic/agent-logic-enterprise-security/issues/15) closed/completed; [PR #24](https://github.com/agent-logic/agent-logic-enterprise-security/pull/24) head `811163913864ee4a4302beafe0370a3b40167a41` merge `23714930af6a98a3d9b23d758054a986c3afb377` |
| CF-B1-04 | retained_source | [issue #125](https://github.com/agent-logic/codefriend/issues/125) closed/completed; [PR #147](https://github.com/agent-logic/codefriend/pull/147) head `f357dff63c3edfe3e90b69ef2105d2d6f50228fe` merge `b9352ce97ad67fe472d96b53c2359e93b42ad2c8` |
| CF-B1-05 | retained_source | [issue #126](https://github.com/agent-logic/codefriend/issues/126) closed/completed; [PR #149](https://github.com/agent-logic/codefriend/pull/149) head `3fcfa94c481b4fe566a1fb5b8aada2fda2200275` merge `4550e2f98bf88a18d9766d8c2b5cef3051de808b` |
| WP-S6 | retained_source | [issue #16](https://github.com/agent-logic/agent-logic-enterprise-security/issues/16) closed/completed; [PR #21](https://github.com/agent-logic/agent-logic-enterprise-security/pull/21) head `56b9905d015c2e1f193415f9d72e9424616c8eae` merge `b0c1bf439e6641b831f08f79b8e4368b16591b5f` |
| DEMO-SEC | retained_source | [issue #17](https://github.com/agent-logic/agent-logic-enterprise-security/issues/17) closed/completed; [PR #23](https://github.com/agent-logic/agent-logic-enterprise-security/pull/23) head `a55ed0ae8ec4f6de9aad5bb311b84a9041e87e71` merge `4b507ea4eade391120d028240686cde4db3644da` |
| CI-205 | retained_source | [issue #205](https://github.com/agent-logic/cognitive-sdlc/issues/205) closed/completed; [PR #225](https://github.com/agent-logic/cognitive-sdlc/pull/225) head `55093af84f5796fb852c51722982596883b4d552` merge `d81f0ed68779e0966ffa54d76a80bd3ffa4eccd1` |
| INTEGRATE | carried_product | [agent-logic/codefriend#172](https://github.com/agent-logic/codefriend/issues/172); original product acceptance remains deferred. |
| QUALIFY | carried_product | [agent-logic/codefriend#172](https://github.com/agent-logic/codefriend/issues/172); original product acceptance remains deferred. |
| CF-92 | carried_product | [agent-logic/codefriend#92](https://github.com/agent-logic/codefriend/issues/92); original product acceptance remains deferred. |
| TAIL-01 | pending_tail | [issue #1303](https://github.com/agent-logic/agent-design-language/issues/1303) remains open; no completion credit. |
| TAIL-02 | pending_tail | [issue #1304](https://github.com/agent-logic/agent-design-language/issues/1304) remains open; no completion credit. |
| TAIL-03 | pending_tail | [issue #1305](https://github.com/agent-logic/agent-design-language/issues/1305) remains open; no completion credit. |
| TAIL-04 | pending_tail | [issue #1306](https://github.com/agent-logic/agent-design-language/issues/1306) remains open; no completion credit. |
| TAIL-05 | pending_tail | [issue #1307](https://github.com/agent-logic/agent-design-language/issues/1307) remains open; no completion credit. |
| TAIL-06 | pending_tail | [issue #1308](https://github.com/agent-logic/agent-design-language/issues/1308) remains open; no completion credit. |
| TAIL-07 | pending_tail | [issue #1309](https://github.com/agent-logic/agent-design-language/issues/1309) remains open; no completion credit. |
| TAIL-08 | pending_tail | [issue #1310](https://github.com/agent-logic/agent-design-language/issues/1310) remains open; no completion credit. |
| TAIL-09 | pending_tail | [issue #1311](https://github.com/agent-logic/agent-design-language/issues/1311) remains open; no completion credit. |
| TAIL-10 | pending_tail | [issue #1312](https://github.com/agent-logic/agent-design-language/issues/1312) remains open; no completion credit. |
| GHB-PREP | retained_source | [issue #1413](https://github.com/agent-logic/agent-design-language/issues/1413) closed/completed; [PR #1417](https://github.com/agent-logic/agent-design-language/pull/1417) head `cee9038e02640077d976dbf0a7d16daf681c27dd` merge `c43cb02c492cbcfbd8c4c53e5dd59ff5b30e82e8` |
| GHB-WP00 | retained_source | [issue #239](https://github.com/agent-logic/agent-logic-runtime/issues/239) closed/completed; [PR #248](https://github.com/agent-logic/agent-logic-runtime/pull/248) head `8d451e0881da062e0485d557e0ee604d5ad7ffe1` merge `3a3cdf22d9749870925d15b85137e25e08fb0124` |
| GHB-WP01 | retained_source | [issue #1414](https://github.com/agent-logic/agent-design-language/issues/1414) closed/completed; no closing PR surfaced in the observed timeline; retained tracked source is identified in the ledger. |
| GHB-WP02 | retained_source | [issue #1415](https://github.com/agent-logic/agent-design-language/issues/1415) closed/completed; [PR #1420](https://github.com/agent-logic/agent-design-language/pull/1420) head `693c49deb9397d3ab2540fcff381046a63403552` merge `268feb0667e50fe2d69d59900ad6526c7249f9c8` |
| GHB-S1 | retained_source | [issue #244](https://github.com/agent-logic/agent-logic-runtime/issues/244) closed/completed; [PR #255](https://github.com/agent-logic/agent-logic-runtime/pull/255) head `5f4e6afa9fb09bde0aacf2f33de8eb722e98a3e4` merge `e674ff1ac89f0d237ddc10221dbb0cf06d4aa891` |
| ADL-1275 | retained_source | [issue #1275](https://github.com/agent-logic/agent-design-language/issues/1275) closed/completed; [PR #1354](https://github.com/agent-logic/agent-design-language/pull/1354) head `9a4f917d233ea04d2d4fcd816c32148157c38bd3` merge `8bdfd51f7ac6bef1701019b22b6cba4e7d5095bd` |
| CSDLC-304 | retained_source | [issue #304](https://github.com/agent-logic/cognitive-sdlc/issues/304) closed/completed; [PR #311](https://github.com/agent-logic/cognitive-sdlc/pull/311) head `fe2b80788b1a6edf640fe549482e6f15177f14ea` merge `7429dbacf6a5442d92762f291c0c27f273175edb` |

## Supplemental local execution

The focused checker passed over all 38 identities, 3 preserved carryovers and
22 local links, with 10 adverse controls, including false product acceptance,
lost obligations, foreign source substitution and wrong closing-PR identity.
Native card validation completed successfully. These are documentation-contract
results; zero CodeFriend/Runtime qualification or launch scenarios are claimed.
The subsequent native proof and independent exact-head review must retain the
committed candidate identity separately before publication is considered.

## Operator-added public CI dependency repair

The operator added this bounded repair to #1303 after the documentation review.
[CI run 51643444351](https://github.com/agent-logic/agent-design-language/actions/runs/51643444351)
failed in `public-adl-validation` at the fresh independent consumer. Its retained
qualification artifact reports `serde = "=1.0.229"` cannot resolve because that
version is yanked. Existing producer lockfiles can still build the yanked version;
that does not prove a fresh consumer can resolve the public packages.

The crates.io sparse index was observed with 1.0.229 yanked and 1.0.230 not
yanked. Both `adl-language` and `adl-compiler` pins now select exactly 1.0.230.
Cargo updated the workspace and two standalone locks, including serde_core and
serde_derive. Standalone locks also refresh stale self-package entries to the
already-declared 0.92.1 version; the manifests' crate versions are unchanged.
No public API, Runtime source, sandbox denial, CI gate or account privacy setting
is changed by the dependency repair. The historical 38-identity ledger remains
unchanged; this is remediation within TAIL-01, not a new historical package.

This repair requires new exact-candidate proof and independent review. Native
proof covers the ledger and candidate diff. The separately retained, exact-head
`tools/public_adl/run_ci.sh` execution covers the required public CLI script, both
ADL v2 packages, all five public packages and the fresh installed consumer with
the original macOS sandbox and negative cases. Independent review joins those
results rather than repeating the same tests under a second harness. Build/cache output is isolated from source. Public library consumption is
not CodeFriend qualification or a launch claim. Actual execution results remain
separately bound to the final source revision; changing a pin alone is not PASS.

## ADR and GHB evidence limits

The [ADR coverage matrix](ADR_COVERAGE_v0.93.2.md) retains 38 identities:
18 `covered`, 20 `documented_no_new_adr`, zero unresolved documentation gaps.
ADL #1429 closed with PR1431, head `5e78e31c6f13566c0cdb67c6c9b12bafba198e03`,
merge `c50328cab195b941d94b79f739da55357c65e817`. Coverage does not accept a
proposed ADR or prove its implementation. The owner revisit register remains live.
GHB #1413/#1414/#1415 and Runtime #239/#244 are closed as completed; their actual
source/documentation limits remain. The local normative specification and
migration document are hashed in the ledger. No new installed improvement,
Gate A/B empirical success or future Runtime architecture is claimed here.

## Validation and review contract

Lanes: `docs_only` for the ledger and `local_contract` for the public dependency repair; documentation proof role: deterministic contract and claim
hygiene; local low-resource execution; release gate: ADL engineering closeout
only. Run `python3 tools/check_v0932_closeout.py --self-test` for denominator,
disposition, source identity, carryover integrity, documentation links and private
path checks, plus `git diff --check`. Native proof executes the tracked validator
and candidate diff check. Independent exact-candidate review is separately
required before publication. These checks cannot establish product performance,
installed parity or live launch; no existing product suite is rerun.

The original network, malformed-query and mixed amendment-class failures are
retained in private execution custody. Their later corrected outcomes do not
relabel the originals. No private logs, credentials or workstation paths belong
in this report. Later 1304–1313 work and publication await the operator report.

---

## Historical product quality plan (preserved original scope)

The following pre-amendment plan remains provenance. Its product launch and
qualification prerequisites apply to the owner product gates, not to the amended
ADL engineering gate above. It is not a current PASS or an instruction to execute
product work from this repository.

> **Current #1416 routing (2026-11-04):** GHB program Sprint 1 is an additional stream (milestone index 6); the existing Beta Sprints 1–5 and release-tail order remain intact. GHB-PREP → GHB-WP00 → GHB-WP01 → GHB-WP02 must finish before TAIL-01 quality acceptance, without blocking unrelated active Beta Sprint 4. Audit/spec work uses current installed Runtime #232; future foundations are explicit gaps, never assumed accepted. See [lossless relocation register](../v0.93.3/REALLOCATION_1416.json) and [three-sprint decision](../v0.93.3/REORGANIZATION_1416.md). Planning is not execution, spend, installed qualification or release authority.

# v0.93.2 Quality Gate

## Metadata

Planning template set: 1.1.0. Target: v0.93.2. Setup issue: ADL #1296. Owner of planning: Planning #12. Product execution follows the owning repositories and the [dated delivery checkpoint](STATUS_v0.93.2.md).

## Status

Opening and initial lifecycle work are closed; Beta 1 integration/qualification, GHB normative specification and milestone review/release gates remain open. See the [December 11 delivery checkpoint](STATUS_v0.93.2.md) for actual issue observations. No deployment, provider spend, release or Runtime restart is authorized by these documents.

## Required denominator

| Package | Acceptance evidence | Required adverse cases |
| --- | --- | --- |
| WP-01 | Reconcile the approved smaller milestones and losslessly route all prior identities without downstream activation.; Record exact consumer versions, scenario counts, failures and review dispositions. | Unaccepted predecessor; Missing opening approval; Duplicate issue identities |
| CSDLC-296 | Preserve edits and historical compatibility while ensuring derived-view drift cannot block valid source publication.; Preserve the full acceptance and adverse cases of existing agent-logic/cognitive-sdlc#296; this planning summary does not narrow its scope.; Measure affected-operation owned overhead and external calls; no duplicate builds, reviews or remote writes. | Required proof bypassed; Existing work or historical evidence lost; Uncertain operation repeated |
| CSDLC-297 | Preserve applicable proof/review for title/body-only changes; source, head, configuration and linkage changes retain correct freshness and identity checks.; Preserve the full acceptance and adverse cases of existing agent-logic/cognitive-sdlc#297; this planning summary does not narrow its scope.; Measure affected-operation owned overhead and external calls; no duplicate builds, reviews or remote writes. | Required proof bypassed; Existing work or historical evidence lost; Uncertain operation repeated |
| CSDLC-298 | Use ordinary independent candidate review and authenticated package provenance without mutable PR-body attestation or unrelated lifecycle gates.; Preserve the full acceptance and adverse cases of existing agent-logic/cognitive-sdlc#298; this planning summary does not narrow its scope.; Measure affected-operation owned overhead and external calls; no duplicate builds, reviews or remote writes. | Required proof bypassed; Existing work or historical evidence lost; Uncertain operation repeated |
| CSDLC-299 | Provide optional safe worktree start and coherent expected-head delivery; confirmed merge is delivery, issue closure is reported separately and cleanup stays optional.; Preserve the full acceptance and adverse cases of existing agent-logic/cognitive-sdlc#299; this planning summary does not narrow its scope.; Measure affected-operation owned overhead and external calls; no duplicate builds, reviews or remote writes. | Required proof bypassed; Existing work or historical evidence lost; Uncertain operation repeated |
| CF-B1-01 | Review actual outputs and end-to-end journeys on representative repositories; agree a prioritized gap register and measurable Beta 1 acceptance denominator with the operator.; Record exact candidate, exercised cases, failures and user-visible evidence; no completion from scaffolding. | Unreproduced defect claimed; Prior qualification substituted for user acceptance |
| WP-S1 | Define and enforce CodeFriend principal, tenant, repository, service and paired-agent trust boundaries against supported Runtime interfaces; identify any missing primitive as a bounded prerequisite.; Record exact consumer versions, scenario counts, failures and review dispositions.; Preserve least privilege, revocation, secret redaction, audit integrity, tenant isolation and supported-consumer failure behavior; do not silently remove an invariant to eliminate a dependency. | Implicit internal trust; Connection treated as permission |
| CF-B1-02 | Resolve accepted report-quality gaps against the comprehensive-review PDF reference, using Geist; verify supported export formats, evidence links and human readability.; Record exact candidate, exercised cases, failures and user-visible evidence; no completion from scaffolding. | Unreadable export; Broken evidence link; Unsupported format claimed |
| CF-B1-03 | Resolve accepted review correctness, actionable-finding and recovery gaps using the agreed repository denominator.; Record exact candidate, exercised cases, failures and user-visible evidence; no completion from scaffolding. | Unsupported finding; Silent partial result; Retry duplicates work |
| WP-S2 | Enforce per-action and per-message least privilege, bounded delegation and revocation for CodeFriend using supported Runtime contracts; preserve denial reasons.; Record exact consumer versions, scenario counts, failures and review dispositions.; Preserve least privilege, revocation, secret redaction, audit integrity, tenant isolation and supported-consumer failure behavior; do not silently remove an invariant to eliminate a dependency. | Stale/revoked grant; Malformed/replayed/out-of-order message |
| WP-S3 | Current scoped keys work and rotated/revoked keys fail in signed/encrypted message and checkpoint consumers.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings.; Preserve least privilege, revocation, secret redaction, audit integrity, tenant isolation and supported-consumer failure behavior; do not silently remove an invariant to eliminate a dependency. | Wrong-scope key; Secret in output; Revocation ignored |
| WP-S4 | Produce tamper-evident, linked and redacted CodeFriend incident evidence accepted by the operator-review consumer; preserve full constitutional-appeal integration for v0.93.3.; Record exact consumer versions, scenario counts, failures and review dispositions.; Preserve least privilege, revocation, secret redaction, audit integrity, tenant isolation and supported-consumer failure behavior; do not silently remove an invariant to eliminate a dependency. | Tampered event; Raw private-state dump |
| WP-S5 | Enforce tenant/repository isolation, consent, retention, deletion and redacted CodeFriend exports; preserve citizen and social-memory integration for v0.93.3.; Record exact consumer versions, scenario counts, failures and review dispositions.; Preserve least privilege, revocation, secret redaction, audit integrity, tenant isolation and supported-consumer failure behavior; do not silently remove an invariant to eliminate a dependency. | Cross-tenant or cross-repository leak; Unredacted private-data export; Deletion leaves accessible data |
| CF-B1-04 | Prove invited login, repository consent, agent pairing where enabled, first review and results, including revocation and recovery.; Record exact candidate, exercised cases, failures and user-visible evidence; no completion from scaffolding. | Consent bypass; Revoked pairing accepted; Login loop |
| CF-B1-05 | Resolve accepted resource, diagnostics, retention and support gaps; verify bounded execution and safe disablement on the supported deployment configuration.; Record exact candidate, exercised cases, failures and user-visible evidence; no completion from scaffolding. | Unbounded resource use; Secret in error; Deletion leaves accessible data |
| WP-S6 | One bounded red/blue/purple drill replays a seed per control area and produces mitigation, provenance, threat-board and release-risk evidence.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings.; Preserve least privilege, revocation, secret redaction, audit integrity, tenant isolation and supported-consumer failure behavior; do not silently remove an invariant to eliminate a dependency. | Undeclared target; Non-replayable finding; Unproven mitigation |
| DEMO-SEC | Execute D9-D12 plus per-message ACIP cases against the private provider and installed Runtime.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings. | Synthetic mechanics claimed as enterprise qualification |
| CI-205 | Preserve the full repository coverage, shared-contract, required-check and measured-budget acceptance criteria in existing C-SDLC #205.; Code and non-paper documentation repositories use appropriate distinct lanes; paper workflows remain unchanged.; No duplicate builds or tests, no missing required checks, and no blanket cancellation or restart of paid runs. | Required checks remain pending; Unexecuted proof reported green; Coverage removed without rationale |
| INTEGRATE | Integrate the exact CodeFriend, site, supported Runtime and enterprise-security lockset; prove complete customer journeys and safe disablement without Runtime v4 or GHB.; Record exact consumer versions, scenario counts, failures and review dispositions. | Authority lost across product boundary |
| QUALIFY | Independently qualify the exact Beta 1 candidate against the accepted product and security denominator before launch; prior v0.93.1 evidence is reused only where still applicable.; Record exact consumer versions, scenario counts, failures and review dispositions. | Wrong artifact head; Missing negative scenario |
| CF-92 | Deploy and launch the separately authorized Beta 1 candidate; verify live onboarding, review/results, waiting list and rollback or safe disablement.; Record exact consumer versions, scenario counts, failures and review dispositions. | Planning allocation treated as deployment authorization; Unqualified candidate or missing predecessor; Public availability inferred from ready-to-deploy evidence |
| TAIL-01 | Verify launch outcomes and all required release evidence before the milestone review tail.; Record exact consumer versions, scenario counts, failures and review dispositions.; GHB Sprint 1 audit/spec/schema baseline accepted before milestone quality/release acceptance; unrelated active Beta Sprint 4 remains independently executable. | Missing predecessor acceptance; Private evidence in public report |
| TAIL-02 | Deliver the complete documentation review and external-review handoff result over the qualified product lockset, with exact artifact links and truthful approval/deferral status.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings. | Missing predecessor acceptance; Private evidence in public report |
| TAIL-03 | Deliver the complete publication finalization result over the qualified product lockset, with exact artifact links and truthful approval/deferral status.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings. | Missing predecessor acceptance; Private evidence in public report |
| TAIL-04 | Deliver the complete internal milestone review result over the qualified product lockset, with exact artifact links and truthful approval/deferral status.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings. | Missing predecessor acceptance; Private evidence in public report |
| TAIL-05 | Deliver the complete external or third-party review result over the qualified product lockset, with exact artifact links and truthful approval/deferral status.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings. | Missing predecessor acceptance; Private evidence in public report |
| TAIL-06 | Deliver the complete accepted-findings remediation or explicit deferral capture result over the qualified product lockset, with exact artifact links and truthful approval/deferral status.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings. | Missing predecessor acceptance; Private evidence in public report |
| TAIL-07 | Deliver the complete next-milestone planning result over the qualified product lockset, with exact artifact links and truthful approval/deferral status.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings. | Missing predecessor acceptance; Private evidence in public report |
| TAIL-08 | Deliver the complete next-milestone closeout planning result over the qualified product lockset, with exact artifact links and truthful approval/deferral status.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings. | Missing predecessor acceptance; Private evidence in public report |
| TAIL-09 | Deliver the complete next-milestone planning review result over the qualified product lockset, with exact artifact links and truthful approval/deferral status.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings. | Missing predecessor acceptance; Private evidence in public report |
| TAIL-10 | Deliver the complete release ceremony and milestone close result over the qualified product lockset, with exact artifact links and truthful approval/deferral status.; Installed consumer evidence identifies exact source/artifact versions and actual scenario counts; review resolves actionable findings. | Missing predecessor acceptance; Private evidence in public report |
| GHB-PREP | Verify actual current installed interfaces and missing capabilities without claiming future Runtime v4, standing, continuity or evaluator integrity accepted.; Reuse ADL #1413; audit/specification work may proceed without future v0.93.3 foundations or v0.93.4 release; activation remains separately gated. | Missing predecessor acceptance; Unsupported completion claim |
| GHB-WP00 | source-to-caller matrix at pinned revisions; no duplicated owner planned; runnable unchanged-agent baseline; measurable Gate A scenario; approved evaluation protocol and task/data licenses. A missing existing owner is an explicit gap rather than assumed absence. | Planning status treated as execution authority; Duplicate owner or issue identity; Fixture evidence substituted for installed behavior |
| GHB-WP01 | every transition has inputs, outputs, authority, side effects and stop conditions; fresh inference versus replay is explicit; historical docs link to the normative successor after review; conformance labels remain proposed until accepted. | Planning status treated as execution authority; Duplicate owner or issue identity; Fixture evidence substituted for installed behavior |
| GHB-WP02 | canonical digest/round-trip tests, malformed and stale-reference rejection, schema examples, installed Runtime compatibility test, and a migration policy for existing artifacts. New tests are classified in the validation inventory when authored. | Planning status treated as execution authority; Duplicate owner or issue identity; Fixture evidence substituted for installed behavior |
| GHB-S1 | All assigned GHB Sprint 1 results and adverse cases accepted; no completion from planning or closure status. | Planning status treated as execution authority; Duplicate owner or issue identity; Fixture evidence substituted for installed behavior |

## Opening gate

Opening and initial lifecycle work are closed; Beta 1 integration/qualification, GHB normative specification and milestone review/release gates remain open. See the [December 11 delivery checkpoint](STATUS_v0.93.2.md) for actual issue observations.

## Product gates

CF-B1-01 must establish the accepted Beta 1 denominator; report quality and customer journeys must be assessed directly. WP-S1–S6 must exercise both allow and deny behavior.

## Independent qualification

QUALIFY consumes INTEGRATE and must pass before launch or release. Resolve actionable findings with focused proof.

## Blocking conditions

Missing scenarios, wrong candidate, unsupported quality claims, unredacted private data or unaccepted security interfaces block product acceptance.

## Evidence and resources

Pin candidate versions and configurations; use the smallest proving checks. No broad build or paid-run authorization follows from planning.

## GHB relocation acceptance boundary

GHB program Sprint 1 is an additional stream (milestone index 6); the existing Beta Sprints 1–5 and release-tail order remain intact. GHB-PREP → GHB-WP00 → GHB-WP01 → GHB-WP02 must finish before TAIL-01 quality acceptance, without blocking unrelated active Beta Sprint 4. Audit/spec work uses current installed Runtime #232; future foundations are explicit gaps, never assumed accepted. No new later-child issues or cards are authorized by this planning amendment. Preserve all existing negative cases, resource bounds and legitimate non-improvement outcomes.
