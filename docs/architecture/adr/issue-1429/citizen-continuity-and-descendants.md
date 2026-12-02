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

Read-only contract and actual CM03 delivery inspection. CM02 same-identity migration and CM04 installed qualification remain unresolved source/decision correspondence; source delivery is not installed acceptance. Existing Proposed/Deferred records retain their statuses. No citizen action, Runtime restart, acceptance decision or release is authorized by this draft.

## Delivered CM03 descendant choices

The [native descendant contract](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/ghb/cm03/CONTRACT.md), delivered through [Runtime PR #318](https://github.com/agent-logic/agent-logic-runtime/pull/318), adds decisions beyond CM01. Parent consent is checked against current host parent evidence under the canonical descendant operation. One durable reservation allocates random child identity and credential bytes before exposure; changed intent cannot reset the parent debit or buy another child.

The child obtains its own signed checkpoint, root-authenticated fresh credential, challengeable lineage, selected state/grant and new standing genesis. A separately root-admitted standing issuer authorizes closed enrollment; enrollment and gate checkpoint commit together. Added standing subjects require exact authenticated receipts bound to bootstrap/generation/policy; signed genesis remains immutable. Parent credentials, standing and grants never become child authority. After completed birth, later parent revocation/rotation does not automatically revoke the child's independently current credential, standing, grant and budget.

Current inherited-data policy uses host-owned tombstones separate from immutable Birthday genesis. Historical parent identity remains valid history, not current export permission. Export denies tombstoned fields; governed reconciliation clears the canonical inherited copy without rebasing genesis. Missing data-policy custody denies access. Readback is a governed read with separate current-state observations; reconciliation is an explicit governed local write that can remove inherited data or abandon incomplete birth, retaining lineage and unknown parent receipts without granting authority.

The trusted local holder authenticates owner-issued cached task evidence binding credential, lineage, host, canonical payload, stable invocation and expiry before the normal resident pipeline. Task issuance is a signing capability, not an untrusted sign-for-child endpoint. Durable Active, serving/readiness and parent terminal receipt remain different facts. Observation hooks cannot grant authority or advance phases. Same-UID hostile filesystem mutation, retired-page secure erasure, external backups, live providers and full RV08 acceptance are not claimed.

These choices avoid either coupling child independence permanently to parent credentials or interpreting immutable lineage as irrevocable permission to inherited private data. Revocation and retention apply through their current owners. Actual installed scenarios and producer review remain separately scoped; this audit runs none.
