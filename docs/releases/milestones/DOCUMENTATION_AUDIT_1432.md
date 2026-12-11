# Release documentation audit — issue #1432

Audit date: December 11, 2026. Source snapshot: `c50328cab195b941d94b79f739da55357c65e817`.

## Scope and result

Read all **1216 tracked text documents** (`.md`, `.rst`, `.adoc`, `.txt`) at the
source snapshot and scanned them for release/version/current-status references.
**169 documents** contained candidate references for scope triage. This is a
release-consistency audit, not a claim of line-by-line technical requalification
of every historical document, product or acceptance record.

- Published history runs through **v0.93.1**; its acceptance is ready to deploy,
  undeployed. v0.93.2 is current development/public CLI source, not published.
- Updated README, changelog, roadmap, docs/planning/release indexes, compatibility
  guidance and current milestone status. Replaced stale opening-era status in
  the active v0.93.2 planning packet; retained its requirements and negative cases.
- Added the dated delivery checkpoint and Monday closeout checklist. Used exact
  tracker reads and the existing Beta 1 owner's delivery plan; performed no new
  product/provider/installed qualification.
- Preserved original release notes, tag/source identities, assets, historical
  opening/allocation records, archived proofs and independent package/schema
  versions. Corrected historical examples that were presented as current routes.
- No new tag, release, package version, product launch or milestone acceptance
  is established by documentation changes. The separate existing-release Latest
  update checks provenance before and after changing that display marker.

## Reference triage

Every release-reference candidate document is listed below. Historical and
successor records remain dated; current entrypoints link to the active checkpoint.
A retained historical claim is not silently changed into a present-day promise.

| Document | Disposition |
| --- | --- |
| [AGENTS.md](../../../AGENTS.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [CHANGELOG.md](../../../CHANGELOG.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [README.md](../../../README.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [adl/tools/skills/repo-packet-builder/tests/fixtures/issue-520-changed-paths.txt](../../../adl/tools/skills/repo-packet-builder/tests/fixtures/issue-520-changed-paths.txt) | Historical planning, example or fixture context; preserve original evidence |
| [demos/v0.85/v085_demo_program.md](../../../demos/v0.85/v085_demo_program.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/REPOSITORIES.md](../../../docs/REPOSITORIES.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/ROADMAP.md](../../../docs/ROADMAP.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/adr/0010-chronosense-substrate.md](../../../docs/adr/0010-chronosense-substrate.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/adr/0016-moral-evidence-and-cognitive-being-substrate.md](../../../docs/adr/0016-moral-evidence-and-cognitive-being-substrate.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/architecture/ADL_PLATFORM_CLI_BINARY_TAXONOMY.md](../../../docs/architecture/ADL_PLATFORM_CLI_BINARY_TAXONOMY.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/architecture/adr/issue-1429/EVIDENCE_REGISTER.md](../../../docs/architecture/adr/issue-1429/EVIDENCE_REGISTER.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/architecture/adr/issue-1429/enterprise-enforcement-and-evidence.md](../../../docs/architecture/adr/issue-1429/enterprise-enforcement-and-evidence.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/architecture/adr/issue-911/README.md](../../../docs/architecture/adr/issue-911/README.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/cognitive-sdlc/source-map.md](../../../docs/cognitive-sdlc/source-map.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/csdlc-v3/RELEASE_PREFLIGHT.md](../../../docs/csdlc-v3/RELEASE_PREFLIGHT.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/language-cleanup/PYTHON_USAGE_ASSESSMENT.md](../../../docs/language-cleanup/PYTHON_USAGE_ASSESSMENT.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/language-cleanup/UTILITY_DELIVERY.md](../../../docs/language-cleanup/UTILITY_DELIVERY.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.8/README.md](../../../docs/milestones/v0.8/README.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.89.1/README.md](../../../docs/milestones/v0.89.1/README.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.89/RELEASE_NOTES_v0.89.md](../../../docs/milestones/v0.89/RELEASE_NOTES_v0.89.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.91.3/review/CSDLC_PROMPT_TEMPLATE_DOGFOOD_FINDINGS_2026-05-23.md](../../../docs/milestones/v0.91.3/review/CSDLC_PROMPT_TEMPLATE_DOGFOOD_FINDINGS_2026-05-23.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.91.3/review/PLANNING_TEMPLATE_V0914_PILOT_COMPARISON_2026-05-24.md](../../../docs/milestones/v0.91.3/review/PLANNING_TEMPLATE_V0914_PILOT_COMPARISON_2026-05-24.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.91.3/review/SECOND_INTERNAL_REVIEW_HANDOFF_2026-05-24.md](../../../docs/milestones/v0.91.3/review/SECOND_INTERNAL_REVIEW_HANDOFF_2026-05-24.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.91.3/review/demo_coverage/DEMO_COVERAGE_PACKET_v0.91.3.md](../../../docs/milestones/v0.91.3/review/demo_coverage/DEMO_COVERAGE_PACKET_v0.91.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.91.3/review/demo_coverage/README.md](../../../docs/milestones/v0.91.3/review/demo_coverage/README.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.91.3/review/demo_coverage/ct_demo_006_feature_demo_map.md](../../../docs/milestones/v0.91.3/review/demo_coverage/ct_demo_006_feature_demo_map.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.91.3/review/evidence/csdlc/issues/issue-3200-card-schema-proof/cards/spp.md](../../../docs/milestones/v0.91.3/review/evidence/csdlc/issues/issue-3200-card-schema-proof/cards/spp.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.91.5/CLI_SHIM_DEPRECATION_POLICY_3615.md](../../../docs/milestones/v0.91.5/CLI_SHIM_DEPRECATION_POLICY_3615.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.91.6/README.md](../../../docs/milestones/v0.91.6/README.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.91.6/RELEASE_PLAN_v0.91.6.md](../../../docs/milestones/v0.91.6/RELEASE_PLAN_v0.91.6.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.92/FEATURE_PROOF_COVERAGE_v0.92.md](../../../docs/milestones/v0.92/FEATURE_PROOF_COVERAGE_v0.92.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.92/V092_ACTIVATION_BRIDGE_LEDGER_v0.92.md](../../../docs/milestones/v0.92/V092_ACTIVATION_BRIDGE_LEDGER_v0.92.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.1/README.md](../../../docs/milestones/v0.93.1/README.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/ADR_PLAN_v0.93.2.md](../../../docs/milestones/v0.93.2/ADR_PLAN_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/OPENING_1296.md](../../../docs/milestones/v0.93.2/OPENING_1296.md) | Immutable opening/allocation context; link from current checkpoint |
| [docs/milestones/v0.93.2/REORGANIZATION_1296.md](../../../docs/milestones/v0.93.2/REORGANIZATION_1296.md) | Immutable opening/allocation context; link from current checkpoint |
| [docs/milestones/v0.93.2/baseline-before-reorganization/features/SECURITY_WP_S6_SECURITY_OPERATIONS_ADVERSARIAL_PROVENANCE_v0.93.2.md](../../../docs/milestones/v0.93.2/baseline-before-reorganization/features/SECURITY_WP_S6_SECURITY_OPERATIONS_ADVERSARIAL_PROVENANCE_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/baseline-before-reorganization/sources/ghb/DESIGN_AND_RESEARCH.md](../../../docs/milestones/v0.93.2/baseline-before-reorganization/sources/ghb/DESIGN_AND_RESEARCH.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/baseline-before-reorganization/sources/ghb/IMPLEMENTATION_PLAN.md](../../../docs/milestones/v0.93.2/baseline-before-reorganization/sources/ghb/IMPLEMENTATION_PLAN.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/baseline-before-reorganization/sources/ghb/ISSUE_LIST.md](../../../docs/milestones/v0.93.2/baseline-before-reorganization/sources/ghb/ISSUE_LIST.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/baseline-before-reorganization/tail08-1243/CLOSEOUT_PLAN.md](../../../docs/milestones/v0.93.2/baseline-before-reorganization/tail08-1243/CLOSEOUT_PLAN.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/CITIZENSHIP_RIGHTS_DUTIES_AND_SOCIAL_CONTRACT_v0.93.2.md](../../../docs/milestones/v0.93.2/features/CITIZENSHIP_RIGHTS_DUTIES_AND_SOCIAL_CONTRACT_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/CITIZEN_REPRODUCTION_AND_MIGRATION_v0.93.2.md](../../../docs/milestones/v0.93.2/features/CITIZEN_REPRODUCTION_AND_MIGRATION_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/CODEFRIEND_LAUNCH_v0.93.2.md](../../../docs/milestones/v0.93.2/features/CODEFRIEND_LAUNCH_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/DELEGATION_IAM_STANDING_AND_APPEAL_GOVERNANCE_v0.93.2.md](../../../docs/milestones/v0.93.2/features/DELEGATION_IAM_STANDING_AND_APPEAL_GOVERNANCE_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/ENTERPRISE_SECURITY_v0.93.2.md](../../../docs/milestones/v0.93.2/features/ENTERPRISE_SECURITY_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/GODEL_HADAMARD_BAYES_v0.93.2.md](../../../docs/milestones/v0.93.2/features/GODEL_HADAMARD_BAYES_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/GUILDS_AND_COLLECTIVE_ORGANIZATION_v0.93.2.md](../../../docs/milestones/v0.93.2/features/GUILDS_AND_COLLECTIVE_ORGANIZATION_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/INTEGRATED_DEMONSTRATIONS_v0.93.2.md](../../../docs/milestones/v0.93.2/features/INTEGRATED_DEMONSTRATIONS_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/PYTHON_REDUCTION_v0.93.2.md](../../../docs/milestones/v0.93.2/features/PYTHON_REDUCTION_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/README.md](../../../docs/milestones/v0.93.2/features/README.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/RUNTIME_V4_PLUGIN_SYSTEM_v0.93.2.md](../../../docs/milestones/v0.93.2/features/RUNTIME_V4_PLUGIN_SYSTEM_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/SECURITY_WP_S1_ZERO_TRUST_ARCHITECTURE_v0.93.2.md](../../../docs/milestones/v0.93.2/features/SECURITY_WP_S1_ZERO_TRUST_ARCHITECTURE_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/SECURITY_WP_S2_POLICY_ENFORCEMENT_AUTHORIZATION_v0.93.2.md](../../../docs/milestones/v0.93.2/features/SECURITY_WP_S2_POLICY_ENFORCEMENT_AUTHORIZATION_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/SECURITY_WP_S3_SECRETS_KEYS_CRYPTOGRAPHIC_TRUST_v0.93.2.md](../../../docs/milestones/v0.93.2/features/SECURITY_WP_S3_SECRETS_KEYS_CRYPTOGRAPHIC_TRUST_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/SECURITY_WP_S4_AUDIT_COMPLIANCE_INCIDENT_EVIDENCE_v0.93.2.md](../../../docs/milestones/v0.93.2/features/SECURITY_WP_S4_AUDIT_COMPLIANCE_INCIDENT_EVIDENCE_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/SECURITY_WP_S5_ISOLATION_DATA_GOVERNANCE_PRIVACY_v0.93.2.md](../../../docs/milestones/v0.93.2/features/SECURITY_WP_S5_ISOLATION_DATA_GOVERNANCE_PRIVACY_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/SECURITY_WP_S6_SECURITY_OPERATIONS_ADVERSARIAL_PROVENANCE_v0.93.2.md](../../../docs/milestones/v0.93.2/features/SECURITY_WP_S6_SECURITY_OPERATIONS_ADVERSARIAL_PROVENANCE_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/SOCIAL_RELATIONSHIP_REPUTATION_AND_SHARED_MEMORY_v0.93.2.md](../../../docs/milestones/v0.93.2/features/SOCIAL_RELATIONSHIP_REPUTATION_AND_SHARED_MEMORY_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/features/THEORY_OF_MIND_AND_SOCIAL_COGNITION_v0.93.2.md](../../../docs/milestones/v0.93.2/features/THEORY_OF_MIND_AND_SOCIAL_COGNITION_v0.93.2.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/sources/ghb/DESIGN_AND_RESEARCH.md](../../../docs/milestones/v0.93.2/sources/ghb/DESIGN_AND_RESEARCH.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/sources/ghb/IMPLEMENTATION_PLAN.md](../../../docs/milestones/v0.93.2/sources/ghb/IMPLEMENTATION_PLAN.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/sources/ghb/ISSUE_LIST.md](../../../docs/milestones/v0.93.2/sources/ghb/ISSUE_LIST.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.2/tail08-1243/CLOSEOUT_PLAN.md](../../../docs/milestones/v0.93.2/tail08-1243/CLOSEOUT_PLAN.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/milestones/v0.93.3/ADR_PLAN_v0.93.3.md](../../../docs/milestones/v0.93.3/ADR_PLAN_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/DECISIONS_v0.93.3.md](../../../docs/milestones/v0.93.3/DECISIONS_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/DEMO_MATRIX_v0.93.3.md](../../../docs/milestones/v0.93.3/DEMO_MATRIX_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/DESIGN_v0.93.3.md](../../../docs/milestones/v0.93.3/DESIGN_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/FEATURE_PROOF_COVERAGE_v0.93.3.md](../../../docs/milestones/v0.93.3/FEATURE_PROOF_COVERAGE_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/MILESTONE_CHECKLIST_v0.93.3.md](../../../docs/milestones/v0.93.3/MILESTONE_CHECKLIST_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/NEXT_MILESTONE_HANDOFF_v0.93.3.md](../../../docs/milestones/v0.93.3/NEXT_MILESTONE_HANDOFF_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/QUALITY_GATE_v0.93.3.md](../../../docs/milestones/v0.93.3/QUALITY_GATE_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/README.md](../../../docs/milestones/v0.93.3/README.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/RELEASE_NOTES_v0.93.3.md](../../../docs/milestones/v0.93.3/RELEASE_NOTES_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/RELEASE_PLAN_v0.93.3.md](../../../docs/milestones/v0.93.3/RELEASE_PLAN_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/SPRINT_v0.93.3.md](../../../docs/milestones/v0.93.3/SPRINT_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/STATUS_v0.93.3.md](../../../docs/milestones/v0.93.3/STATUS_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/VISION_v0.93.3.md](../../../docs/milestones/v0.93.3/VISION_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/WBS_v0.93.3.md](../../../docs/milestones/v0.93.3/WBS_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/WP_EXECUTION_READINESS_v0.93.3.md](../../../docs/milestones/v0.93.3/WP_EXECUTION_READINESS_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/CITIZENSHIP_RIGHTS_DUTIES_AND_SOCIAL_CONTRACT_v0.93.2.md](../../../docs/milestones/v0.93.3/features/CITIZENSHIP_RIGHTS_DUTIES_AND_SOCIAL_CONTRACT_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/CITIZEN_REPRODUCTION_AND_MIGRATION_v0.93.2.md](../../../docs/milestones/v0.93.3/features/CITIZEN_REPRODUCTION_AND_MIGRATION_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/CODEFRIEND_LAUNCH_v0.93.2.md](../../../docs/milestones/v0.93.3/features/CODEFRIEND_LAUNCH_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/DELEGATION_IAM_STANDING_AND_APPEAL_GOVERNANCE_v0.93.2.md](../../../docs/milestones/v0.93.3/features/DELEGATION_IAM_STANDING_AND_APPEAL_GOVERNANCE_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/ENTERPRISE_SECURITY_v0.93.2.md](../../../docs/milestones/v0.93.3/features/ENTERPRISE_SECURITY_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/GODEL_HADAMARD_BAYES_v0.93.2.md](../../../docs/milestones/v0.93.3/features/GODEL_HADAMARD_BAYES_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/GUILDS_AND_COLLECTIVE_ORGANIZATION_v0.93.2.md](../../../docs/milestones/v0.93.3/features/GUILDS_AND_COLLECTIVE_ORGANIZATION_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/INTEGRATED_DEMONSTRATIONS_v0.93.2.md](../../../docs/milestones/v0.93.3/features/INTEGRATED_DEMONSTRATIONS_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/INTERPRETER_FREE_DELIVERY_v0.93.3.md](../../../docs/milestones/v0.93.3/features/INTERPRETER_FREE_DELIVERY_v0.93.3.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/PYTHON_REDUCTION_v0.93.2.md](../../../docs/milestones/v0.93.3/features/PYTHON_REDUCTION_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/README.md](../../../docs/milestones/v0.93.3/features/README.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/RUNTIME_V4_PLUGIN_SYSTEM_v0.93.2.md](../../../docs/milestones/v0.93.3/features/RUNTIME_V4_PLUGIN_SYSTEM_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/SECURITY_WP_S1_ZERO_TRUST_ARCHITECTURE_v0.93.2.md](../../../docs/milestones/v0.93.3/features/SECURITY_WP_S1_ZERO_TRUST_ARCHITECTURE_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/SECURITY_WP_S2_POLICY_ENFORCEMENT_AUTHORIZATION_v0.93.2.md](../../../docs/milestones/v0.93.3/features/SECURITY_WP_S2_POLICY_ENFORCEMENT_AUTHORIZATION_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/SECURITY_WP_S3_SECRETS_KEYS_CRYPTOGRAPHIC_TRUST_v0.93.2.md](../../../docs/milestones/v0.93.3/features/SECURITY_WP_S3_SECRETS_KEYS_CRYPTOGRAPHIC_TRUST_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/SECURITY_WP_S4_AUDIT_COMPLIANCE_INCIDENT_EVIDENCE_v0.93.2.md](../../../docs/milestones/v0.93.3/features/SECURITY_WP_S4_AUDIT_COMPLIANCE_INCIDENT_EVIDENCE_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/SECURITY_WP_S5_ISOLATION_DATA_GOVERNANCE_PRIVACY_v0.93.2.md](../../../docs/milestones/v0.93.3/features/SECURITY_WP_S5_ISOLATION_DATA_GOVERNANCE_PRIVACY_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/SECURITY_WP_S6_SECURITY_OPERATIONS_ADVERSARIAL_PROVENANCE_v0.93.2.md](../../../docs/milestones/v0.93.3/features/SECURITY_WP_S6_SECURITY_OPERATIONS_ADVERSARIAL_PROVENANCE_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/SOCIAL_RELATIONSHIP_REPUTATION_AND_SHARED_MEMORY_v0.93.2.md](../../../docs/milestones/v0.93.3/features/SOCIAL_RELATIONSHIP_REPUTATION_AND_SHARED_MEMORY_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/features/THEORY_OF_MIND_AND_SOCIAL_COGNITION_v0.93.2.md](../../../docs/milestones/v0.93.3/features/THEORY_OF_MIND_AND_SOCIAL_COGNITION_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/sources/ghb/DESIGN_AND_RESEARCH.md](../../../docs/milestones/v0.93.3/sources/ghb/DESIGN_AND_RESEARCH.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/sources/ghb/IMPLEMENTATION_PLAN.md](../../../docs/milestones/v0.93.3/sources/ghb/IMPLEMENTATION_PLAN.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.3/sources/ghb/ISSUE_LIST.md](../../../docs/milestones/v0.93.3/sources/ghb/ISSUE_LIST.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/ADR_PLAN_v0.93.4.md](../../../docs/milestones/v0.93.4/ADR_PLAN_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/DECISIONS_v0.93.4.md](../../../docs/milestones/v0.93.4/DECISIONS_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/DEMO_MATRIX_v0.93.4.md](../../../docs/milestones/v0.93.4/DEMO_MATRIX_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/DESIGN_v0.93.4.md](../../../docs/milestones/v0.93.4/DESIGN_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/FEATURE_PROOF_COVERAGE_v0.93.4.md](../../../docs/milestones/v0.93.4/FEATURE_PROOF_COVERAGE_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/MILESTONE_CHECKLIST_v0.93.4.md](../../../docs/milestones/v0.93.4/MILESTONE_CHECKLIST_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/NEXT_MILESTONE_HANDOFF_v0.93.4.md](../../../docs/milestones/v0.93.4/NEXT_MILESTONE_HANDOFF_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/QUALITY_GATE_v0.93.4.md](../../../docs/milestones/v0.93.4/QUALITY_GATE_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/README.md](../../../docs/milestones/v0.93.4/README.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/RELEASE_NOTES_v0.93.4.md](../../../docs/milestones/v0.93.4/RELEASE_NOTES_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/RELEASE_PLAN_v0.93.4.md](../../../docs/milestones/v0.93.4/RELEASE_PLAN_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/SPRINT_v0.93.4.md](../../../docs/milestones/v0.93.4/SPRINT_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/VISION_v0.93.4.md](../../../docs/milestones/v0.93.4/VISION_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/WBS_v0.93.4.md](../../../docs/milestones/v0.93.4/WBS_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/WP_EXECUTION_READINESS_v0.93.4.md](../../../docs/milestones/v0.93.4/WP_EXECUTION_READINESS_v0.93.4.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/features/CITIZENSHIP_RIGHTS_DUTIES_AND_SOCIAL_CONTRACT_v0.93.2.md](../../../docs/milestones/v0.93.4/features/CITIZENSHIP_RIGHTS_DUTIES_AND_SOCIAL_CONTRACT_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/features/CITIZEN_REPRODUCTION_AND_MIGRATION_v0.93.2.md](../../../docs/milestones/v0.93.4/features/CITIZEN_REPRODUCTION_AND_MIGRATION_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/features/DELEGATION_IAM_STANDING_AND_APPEAL_GOVERNANCE_v0.93.2.md](../../../docs/milestones/v0.93.4/features/DELEGATION_IAM_STANDING_AND_APPEAL_GOVERNANCE_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.4/features/README.md](../../../docs/milestones/v0.93.4/features/README.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.5/DECISIONS_v0.93.5.md](../../../docs/milestones/v0.93.5/DECISIONS_v0.93.5.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.5/SPRINT_v0.93.5.md](../../../docs/milestones/v0.93.5/SPRINT_v0.93.5.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.5/VISION_v0.93.5.md](../../../docs/milestones/v0.93.5/VISION_v0.93.5.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.5/features/CITIZENSHIP_RIGHTS_DUTIES_AND_SOCIAL_CONTRACT_v0.93.2.md](../../../docs/milestones/v0.93.5/features/CITIZENSHIP_RIGHTS_DUTIES_AND_SOCIAL_CONTRACT_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.5/features/CITIZEN_REPRODUCTION_AND_MIGRATION_v0.93.2.md](../../../docs/milestones/v0.93.5/features/CITIZEN_REPRODUCTION_AND_MIGRATION_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.5/features/DELEGATION_IAM_STANDING_AND_APPEAL_GOVERNANCE_v0.93.2.md](../../../docs/milestones/v0.93.5/features/DELEGATION_IAM_STANDING_AND_APPEAL_GOVERNANCE_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.5/features/GODEL_HADAMARD_BAYES_v0.93.2.md](../../../docs/milestones/v0.93.5/features/GODEL_HADAMARD_BAYES_v0.93.2.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.6/DECISIONS_v0.93.6.md](../../../docs/milestones/v0.93.6/DECISIONS_v0.93.6.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.6/sources/affect-humour/AFFECTIVE_REASONING_V2_PLAN.md](../../../docs/milestones/v0.93.6/sources/affect-humour/AFFECTIVE_REASONING_V2_PLAN.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.6/sources/affect-humour/AFFECT_AND_HUMOUR_DELIVERY_PLAN.md](../../../docs/milestones/v0.93.6/sources/affect-humour/AFFECT_AND_HUMOUR_DELIVERY_PLAN.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.6/sources/affect-humour/HUMOR_AND_ABSURDITY_IMPLEMENTATION_REVIEW_AND_OPERATIONAL_REFRAMING_PLAN.md](../../../docs/milestones/v0.93.6/sources/affect-humour/HUMOR_AND_ABSURDITY_IMPLEMENTATION_REVIEW_AND_OPERATIONAL_REFRAMING_PLAN.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.7/DECISIONS_v0.93.7.md](../../../docs/milestones/v0.93.7/DECISIONS_v0.93.7.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.7/sources/affect-humour/AFFECTIVE_REASONING_V2_PLAN.md](../../../docs/milestones/v0.93.7/sources/affect-humour/AFFECTIVE_REASONING_V2_PLAN.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.7/sources/affect-humour/AFFECT_AND_HUMOUR_DELIVERY_PLAN.md](../../../docs/milestones/v0.93.7/sources/affect-humour/AFFECT_AND_HUMOUR_DELIVERY_PLAN.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93.7/sources/affect-humour/HUMOR_AND_ABSURDITY_IMPLEMENTATION_REVIEW_AND_OPERATIONAL_REFRAMING_PLAN.md](../../../docs/milestones/v0.93.7/sources/affect-humour/HUMOR_AND_ABSURDITY_IMPLEMENTATION_REVIEW_AND_OPERATIONAL_REFRAMING_PLAN.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93/DEMO_MATRIX_v0.93.md](../../../docs/milestones/v0.93/DEMO_MATRIX_v0.93.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93/DESIGN_v0.93.md](../../../docs/milestones/v0.93/DESIGN_v0.93.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93/README.md](../../../docs/milestones/v0.93/README.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93/RELEASE_PLAN_v0.93.md](../../../docs/milestones/v0.93/RELEASE_PLAN_v0.93.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93/features/CODEFRIEND_LAUNCH_v0.93.md](../../../docs/milestones/v0.93/features/CODEFRIEND_LAUNCH_v0.93.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.93/features/SECURITY_WP_S6_SECURITY_OPERATIONS_ADVERSARIAL_PROVENANCE_v0.93.md](../../../docs/milestones/v0.93/features/SECURITY_WP_S6_SECURITY_OPERATIONS_ADVERSARIAL_PROVENANCE_v0.93.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/milestones/v0.95/features/CONTROL_PLANE_RUST_MIGRATION_AND_TOOLING_HARDENING_v0.95.md](../../../docs/milestones/v0.95/features/CONTROL_PLANE_RUST_MIGRATION_AND_TOOLING_HARDENING_v0.95.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/planning/ACCOUNT_SWITCH_HANDOFF_2026-05-22.md](../../../docs/planning/ACCOUNT_SWITCH_HANDOFF_2026-05-22.md) | Historical planning, example or fixture context; preserve original evidence |
| [docs/planning/ADL_FEATURE_LIST.md](../../../docs/planning/ADL_FEATURE_LIST.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/planning/FEATURE_DOC_PRODUCTION_MINI_SPRINT_v0.91.5.md](../../../docs/planning/FEATURE_DOC_PRODUCTION_MINI_SPRINT_v0.91.5.md) | Historical planning, example or fixture context; preserve original evidence |
| [docs/planning/NEXT_MILESTONE_POSITIONING_CANDIDATES.md](../../../docs/planning/NEXT_MILESTONE_POSITIONING_CANDIDATES.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/planning/POST_V095_ADL_CSM_LOGISTIC_SPLIT_PLAN.md](../../../docs/planning/POST_V095_ADL_CSM_LOGISTIC_SPLIT_PLAN.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/planning/README.md](../../../docs/planning/README.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/planning/TBD_PLAN_ALLOCATION_v0.91.2_TO_v0.95.md](../../../docs/planning/TBD_PLAN_ALLOCATION_v0.91.2_TO_v0.95.md) | Historical planning, example or fixture context; preserve original evidence |
| [docs/planning/V093_V095_MVP_FEATURE_DOC_PLAN_v0.91.5.md](../../../docs/planning/V093_V095_MVP_FEATURE_DOC_PLAN_v0.91.5.md) | Historical planning, example or fixture context; preserve original evidence |
| [docs/planning/codefriend/CODEFRIEND_PRE_ALPHA_REPO_AND_S3_WELCOME_MINI_SPRINT.md](../../../docs/planning/codefriend/CODEFRIEND_PRE_ALPHA_REPO_AND_S3_WELCOME_MINI_SPRINT.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/planning/codefriend/README.md](../../../docs/planning/codefriend/README.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/reviews/PUBLIC_READINESS_2026_10_20.md](../../../docs/reviews/PUBLIC_READINESS_2026_10_20.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/reviews/v0.91.7/remaining-sprints-5403/DESIGN.md](../../../docs/reviews/v0.91.7/remaining-sprints-5403/DESIGN.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/reviews/v0.91.7/remaining-sprints-5403/FINDINGS_SYNTHESIS.md](../../../docs/reviews/v0.91.7/remaining-sprints-5403/FINDINGS_SYNTHESIS.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/reviews/v0.91.7/remaining-sprints-5403/WP12_REVIEW_4639.md](../../../docs/reviews/v0.91.7/remaining-sprints-5403/WP12_REVIEW_4639.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/reviews/v0.91.7/remaining-sprints-5403/WP21_REVIEW_4648.md](../../../docs/reviews/v0.91.7/remaining-sprints-5403/WP21_REVIEW_4648.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/reviews/v0.91.8/internal-review-5356/SYNTHESIS.md](../../../docs/reviews/v0.91.8/internal-review-5356/SYNTHESIS.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/reviews/v0.91.8/internal-review-5356/VALIDATION.md](../../../docs/reviews/v0.91.8/internal-review-5356/VALIDATION.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/reviews/v0.92/quality-gate-311/blocker-report.md](../../../docs/reviews/v0.92/quality-gate-311/blocker-report.md) | Dated historical, successor or template context; preserve original evidence |
| [docs/runtime-contracts/ENGINE_RECORDS_DELIVERY.md](../../../docs/runtime-contracts/ENGINE_RECORDS_DELIVERY.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/tooling/C_SDLC_RESCUE_SPRINT_OPERATING_CONTRACT.md](../../../docs/tooling/C_SDLC_RESCUE_SPRINT_OPERATING_CONTRACT.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/tooling/PROMPT_TEMPLATE_VALUES_RENDERER_PLAN_v0.91.5.md](../../../docs/tooling/PROMPT_TEMPLATE_VALUES_RENDERER_PLAN_v0.91.5.md) | Historical planning, example or fixture context; preserve original evidence |
| [docs/tooling/WP_ISSUE_WAVE_GENERATION.md](../../../docs/tooling/WP_ISSUE_WAVE_GENERATION.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [docs/tooling/active-card-lifecycle-migration-readiness-v0.91.2.md](../../../docs/tooling/active-card-lifecycle-migration-readiness-v0.91.2.md) | Historical planning, example or fixture context; preserve original evidence |
| [tools/groupd_validation/README.md](../../../tools/groupd_validation/README.md) | Current reference inspected; update stale wording or retain valid independent scope |
| [tools/source_retirement/README.md](../../../tools/source_retirement/README.md) | Current reference inspected; update stale wording or retain valid independent scope |

## Validation boundary

Check modified Markdown links/anchors, JSON syntax, diff hygiene and exact
candidate review; require the repository's applicable docs CI. Existing green
product proof is reused rather than rerun. Public release metadata observations
and the current-document inventory are separate from software acceptance.
