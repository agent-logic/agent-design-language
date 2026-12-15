# CodeFriend Beta 1 and enterprise security

## Metadata

Planning template set: 1.1.0. Target: v0.93.2. Setup issue: ADL #1296. Owner of planning: Planning #12. Product execution follows the owning repositories and the [dated delivery checkpoint](../STATUS_v0.93.2.md).

## Status

Opening and initial lifecycle work are closed; Beta 1 integration/qualification and launch acceptance remain open. See the [December 11 delivery checkpoint](../STATUS_v0.93.2.md) for the current owner/tracker boundary. No deployment, provider spend, release or Runtime restart is authorized by these documents.

## Purpose

Deliver useful reports, dependable reviews and first-use journeys with enforceable security. The gap assessment must distinguish observed defects from candidate improvements.

## Reference and acceptance

The operator supplied `ADL_v0.90.5_Comprehensive_Review_1.pdf` as the report-quality reference and approved Geist as the substitute font. Assess readability and usefulness with representative actual exports; do not infer customer acceptance from schema validity.

## Required work and proof

| Package | Acceptance evidence | Required adverse cases |
| --- | --- | --- |
| WP-01 | Reconcile the approved smaller milestones and losslessly route all prior identities without downstream activation. | Unaccepted predecessor; Missing opening approval; Duplicate issue identities |
| CF-B1-01 | Review actual outputs and end-to-end journeys on representative repositories; agree a prioritized gap register and measurable Beta 1 acceptance denominator with the operator. | Unreproduced defect claimed; Prior qualification substituted for user acceptance |
| WP-S1 | Define and enforce CodeFriend principal, tenant, repository, service and paired-agent trust boundaries against supported Runtime interfaces; identify any missing primitive as a bounded prerequisite. | Implicit internal trust; Connection treated as permission |
| CF-B1-02 | Resolve accepted report-quality gaps against the comprehensive-review PDF reference, using Geist; verify supported export formats, evidence links and human readability. | Unreadable export; Broken evidence link; Unsupported format claimed |
| CF-B1-03 | Resolve accepted review correctness, actionable-finding and recovery gaps using the agreed repository denominator. | Unsupported finding; Silent partial result; Retry duplicates work |
| WP-S2 | Enforce per-action and per-message least privilege, bounded delegation and revocation for CodeFriend using supported Runtime contracts; preserve denial reasons. | Stale/revoked grant; Malformed/replayed/out-of-order message |
| WP-S3 | Current scoped keys work and rotated/revoked keys fail in signed/encrypted message and checkpoint consumers. | Wrong-scope key; Secret in output; Revocation ignored |
| WP-S4 | Produce tamper-evident, linked and redacted CodeFriend incident evidence accepted by the operator-review consumer; preserve full constitutional-appeal integration for v0.93.3. | Tampered event; Raw private-state dump |
| WP-S5 | Enforce tenant/repository isolation, consent, retention, deletion and redacted CodeFriend exports; preserve citizen and social-memory integration for v0.93.3. | Cross-tenant or cross-repository leak; Unredacted private-data export; Deletion leaves accessible data |
| CF-B1-04 | Prove invited login, repository consent, agent pairing where enabled, first review and results, including revocation and recovery. | Consent bypass; Revoked pairing accepted; Login loop |
| CF-B1-05 | Resolve accepted resource, diagnostics, retention and support gaps; verify bounded execution and safe disablement on the supported deployment configuration. | Unbounded resource use; Secret in error; Deletion leaves accessible data |
| WP-S6 | One bounded red/blue/purple drill replays a seed per control area and produces mitigation, provenance, threat-board and release-risk evidence. | Undeclared target; Non-replayable finding; Unproven mitigation |
| DEMO-SEC | Execute D9-D12 plus per-message ACIP cases against the private provider and installed Runtime. | Synthetic mechanics claimed as enterprise qualification |
| INTEGRATE | Integrate the exact CodeFriend, site, supported Runtime and enterprise-security lockset; prove complete customer journeys and safe disablement without Runtime v4 or GHB. | Authority lost across product boundary |
| QUALIFY | Independently qualify the exact Beta 1 candidate against the accepted product and security denominator before launch; prior v0.93.1 evidence is reused only where still applicable. | Wrong artifact head; Missing negative scenario |
| CF-92 | Deploy and launch the separately authorized Beta 1 candidate; verify live onboarding, review/results, waiting list and rollback or safe disablement. | Planning allocation treated as deployment authorization; Unqualified candidate or missing predecessor; Public availability inferred from ready-to-deploy evidence |

## Security dependency replacements

[The approved allocation](../REALLOCATION_1296.json) names the four replaced broad governance edges and their required consumer contracts. Supported Runtime primitives remain prerequisites. Full standing, constitutional appeals and social-memory integration move to v0.93.3; no removal of an enforced invariant is permitted.

## Non-goals

Python reduction, affect and humour remain deferred outside both allocations. Existing historical evidence is retained. No repository split is repeated; no sibling checkout is required to validate public ADL.
