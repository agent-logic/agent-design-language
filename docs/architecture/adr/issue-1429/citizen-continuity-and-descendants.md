# Citizen continuity, migration and descendant identity

## Status

Proposed source-grounded record under ADL #1429. Contract publication and source merges do not establish complete installed CM-04 acceptance. Sprint 2D remains stopped. Runtime and security owners retain implementation and qualification authority.

## Context

The CM-01 contract distinguishes moving an existing citizen from creating another citizen. Treating a checkpoint copy as an identity or grant would permit concurrent holders, inherited excess authority and private-state disclosure. Earlier stable-identity and cross-Polis ADR candidates must be reused where applicable, with their original Proposed/Deferred statuses intact.

## Decision proposed for recording

Use explicit operation identities and source/destination admissions for same-identity migration. Source custody is fenced before destination activation. Retain checkpoint, lineage, authorization, consent and interruption outcomes; retry reconciles the original operation rather than starting an unrelated transfer. A failed destination does not grant permission for two active holders.

A descendant receives a distinct identity, explicit parent lineage and newly scoped authority. Selected state inheritance requires an auditable manifest and privacy/consent disposition; it is not a blanket copy of parent secrets, grants or private memory. Preserve the parent. A crash after identity reservation must resolve the same descendant reservation or retain its failure; retry cannot allocate an extra child. Replicas remain inactive until an admitted recovery protocol; independent clones require fresh identities and grants.

## Alternatives and rationale

Reusing parent identity for an active child obscures lineage and concurrent authority. Blind checkpoint copying conflates data custody with permission. Fresh child allocation on every retry hides unknown outcomes. These alternatives conflict with the delivered CM-01 contract. The rationale is this audit's explanation of source invariants, not an invented historical approval.

## Consequences, compatibility and rollback

Migration can remain unavailable when continuity, keys or effect fencing cannot be proved. Restore must honor current schema and grant boundaries. Reconciliation retains original failed reservations and staging cleanup/quarantine records. Rollback is an authorized custody transition, not automatic old-state activation or erasure of observed effects. Security WP-S3/WP-S5 consumer correspondence remains a separate evidence requirement.

## Supersession

No historical accepted record is replaced. Compare with ADR 0013 and candidates 0060, 0062, 0068 and 0070 during final matrix reconciliation; do not promote those candidates by citation. Runtime's CM contracts remain the canonical detailed implementation contract.

## Source evidence

- [CM-01 contract](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/ghb/cm01/CONTRACT.md), inspected at `f49241ef523a139567b584f01d6d07c7590ba841`; delivered by merge `2a13be203aeccd3f4e1b20265b37c4bbfe690084` / PR #310.
- [CM-01 prerequisites](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/ghb/cm01/PREREQUISITES.json) distinguishes scoped governance inputs from missing continuity qualification.
- ADL v0.93.3 WBS CM-01–04 and GOV-11 retain the original success, privacy, interruption, retry and fencing obligations.

## Validation and approval boundary

Source contract inspection only. Actual migration/descendant implementations, independent reviews, installed scenarios and complete supersession comparison remain matrix work. No citizen action, Runtime restart, acceptance decision or release is authorized by this draft.
