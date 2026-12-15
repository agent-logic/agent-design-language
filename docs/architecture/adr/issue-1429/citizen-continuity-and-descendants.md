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

Read-only contract and actual CM03 delivery inspection. The later supplements map CM02 selected draft architecture and identify CM04 as qualification-only. Complete installed migration and its qualification remain unproved; source documentation is not installed acceptance. Existing Proposed/Deferred records retain their statuses. No citizen action, Runtime restart, acceptance decision or release is authorized by this draft.

## Delivered CM03 descendant choices

The [native descendant contract](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/ghb/cm03/CONTRACT.md), delivered through [Runtime PR #318](https://github.com/agent-logic/agent-logic-runtime/pull/318), adds decisions beyond CM01. Parent consent is checked against current host parent evidence under the canonical descendant operation. One durable reservation allocates random child identity and credential bytes before exposure; changed intent cannot reset the parent debit or buy another child.

The child obtains its own signed checkpoint, root-authenticated fresh credential, challengeable lineage, selected state/grant and new standing genesis. A separately root-admitted standing issuer authorizes closed enrollment; enrollment and gate checkpoint commit together. Added standing subjects require exact authenticated receipts bound to bootstrap/generation/policy; signed genesis remains immutable. Parent credentials, standing and grants never become child authority. After completed birth, later parent revocation/rotation does not automatically revoke the child's independently current credential, standing, grant and budget.

Current inherited-data policy uses host-owned tombstones separate from immutable Birthday genesis. Historical parent identity remains valid history, not current export permission. Export denies tombstoned fields; governed reconciliation clears the canonical inherited copy without rebasing genesis. Missing data-policy custody denies access. Readback is a governed read with separate current-state observations; reconciliation is an explicit governed local write that can remove inherited data or abandon incomplete birth, retaining lineage and unknown parent receipts without granting authority.

The trusted local holder authenticates owner-issued cached task evidence binding credential, lineage, host, canonical payload, stable invocation and expiry before the normal resident pipeline. Task issuance is a signing capability, not an untrusted sign-for-child endpoint. Durable Active, serving/readiness and parent terminal receipt remain different facts. Observation hooks cannot grant authority or advance phases. Same-UID hostile filesystem mutation, retired-page secure erasure, external backups, live providers and full RV08 acceptance are not claimed.

These choices avoid either coupling child independence permanently to parent credentials or interpreting immutable lineage as irrevocable permission to inherited private data. Revocation and retention apply through their current owners. Actual installed scenarios and producer review remain separately scoped; this audit runs none.

## Open CM02 migration design and source correspondence

Open [Runtime PR #319](https://github.com/agent-logic/agent-logic-runtime/pull/319), source `91dafa01bdd337c5e7c66654b89ade88f3b7b7c4`, supplies partial migration implementation and reviewed design. This is stopped Sprint2D source evidence, not permission to resume it, a delivered implementation or installed acceptance. The [implementation design](https://github.com/agent-logic/agent-logic-runtime/blob/91dafa01bdd337c5e7c66654b89ade88f3b7b7c4/docs/ghb/cm02/IMPLEMENTATION_DESIGN.md) keeps MigrationStore, checkpoint CAS, authenticated private continuity transport, ActorResolver and current Gate/key owners authoritative. Serialized identity/phase evidence cannot construct the opaque execution capability. A possession/transfer receipt is insufficient for activation or serving.

The reviewed target-publication design addresses the crash window between roster persistence and physical publication. Pending checkpoint/activation bytes remain in the existing stage. The exact governed request and operation are retained with Activating; a private owner-verified publication port binds local Runtime/ingress rather than accepting an authorization boolean. Provider prerequisites resolve before the admission transaction, with current authority rechecked inside it. Stage locks do not span callbacks that can inspect target state.

Migration-restored dynamic-store entries carry versioned provenance binding declaration/history, stage/root/catalog, resident/decision/request/operation and target Runtime. Startup reserves identity/name but keeps pending entries inactive: no executor, history, greeting or probe publication until current target authority and custody reconcile. Ordinary admission/replacement/removal cannot strip provenance or exploit a generic absent-ID restore path. Exact retries reconcile the original operation. Publication-before-terminal-receipt failure remains uncertain in the existing stage, never an unrelated new admission.

The [governed designation contract](https://github.com/agent-logic/agent-logic-runtime/blob/91dafa01bdd337c5e7c66654b89ade88f3b7b7c4/docs/ghb/cm02/GOVERNED_DESIGNATION.md) separates legacy ranked placement V1 from a closed exact-target V2. Both use the same preparation identity tuple; changing mode under that identity conflicts. V2 cannot fabricate slots, capability/weather sequences or ranking evidence and makes no generic capacity promise. Destination membership is resolved under existing committed source custody; a caller's target restricts destination but does not establish readiness. New designation evidence has its own digest domain and binds the original admitted request, citizen/continuity, endpoint/operation, committed roster cut, source lease/fence and timeout. Legacy serialization/digest/reopen remains unchanged; mixed, null and unknown-mode representations refuse.

Pre-fence recovery first retains a distinct recovery intent through existing CAS and refreshes current source lease/fence and time before the effect. It does not extend the original deadline. Post-fence recovery requires authenticated successor authority rather than unfencing the old source. Completed serving authority is not retroactively revoked solely because an old transfer timeout expires. The design retains the original interrupted resume address and receipt correspondence; unknown custody cannot be replaced by a new stage or invocation.

The inspected design records local component progress and historical findings separately from planned installed proof: 38 scenarios, 45 mandatory executions and physical cut observations remain their own owner requirements. Its earlier pending CM03 references are dated history, not an override of the separately delivered CM03 mapping above. The complete implemented coordinator/activation/serving/recovery path and its whole-package qualification remain unproved; that execution state alone does not imply a missing ADR decision. The selected design inventory below supplies the remaining documentation correspondence for CM02. No migration, source resume, target restore, physical probe or qualification was executed here.

## CM02 selected custody, cut and journal decisions

The same pinned [CM02 design](https://github.com/agent-logic/agent-logic-runtime/blob/91dafa01bdd337c5e7c66654b89ade88f3b7b7c4/docs/ghb/cm02/IMPLEMENTATION_DESIGN.md) separately selects initial source-lease entitlement. Configured control-signer restoration checks exact local member, voter purpose, trust domain, Polis and boot mapping; it creates neither a node key nor learner enrollment. Independent host-operator-signed policy binds the original citizen/source, lineage, source holder, epoch-one lease policy/duration and activation public key. The stable operation namespace excludes mutable holder/policy/time so expiry or policy changes cannot buy a second INITIAL entitlement. Only the source holder supplies the matching protected activation seed; non-holders must omit it. Policy authoring types remain unverified data. Issuance requires actual committed/finalized quorum evidence, current source custody and activation possession, not merely loading a policy. Every post-admission roster entry invalidates the retained full signing roster, including learner-only changes or a change away and back.

Governed quiescence selects a different cut mode from legacy exact-prefix capture. The original reserved plan is a lower bound; current citizen-phase mediation closes/drains ingress and captures one physical cut before participant preparation. Both the mode and actual cut are persisted. Catalogs, receipts, recovery and resume reuse that exact captured cut and original command. Missing/inconsistent cut requires recovery, never resampling a later prefix or falling back to legacy mode. A bare drained-cut command refuses; legacy QuiesceAndExport retains exact-prefix semantics. Migration timeout does not become quiesce duration, and current authority/deadline checks remain unchanged.

[KernelTransferJournal](https://github.com/agent-logic/agent-logic-runtime/blob/91dafa01bdd337c5e7c66654b89ade88f3b7b7c4/adl-runtime/src/distributed/migration_transfer_journal.rs) keeps the complete transfer journal in the existing authenticated Kernel checkpoint owner. A dedicated hashed namespace binds Runtime/Polis/node and canonical migration/transfer identity. Exact expected/candidate CAS preserves monotonic generation and immutable transfer digest; a Guardian sidecar is not authoritative. The writer marks itself uncertain before remote CAS. Any error forbids further cached reads/writes until a new authenticated open; the transfer session must restore against its committed grant before effects. Pending write/abort intents survive restore/checkpoint/errors and clear only after acknowledged terminal persistence. Pending abort blocks new frames/completion; pending write blocks cleanup/completion until exact retry reconciles it.

These explicit choices exclude reset-by-expiry, caller-supplied lease authority, late cut resampling and cached continuation after an uncertain durable write. Together with the target publication, designation and recovery sections, they document current selected CM02 architecture as Proposed. They do not assert completion, merge, installed migration or physical interruption coverage. [CM04 / Runtime315](https://github.com/agent-logic/agent-logic-runtime/issues/315), observed 2026-12-02, explicitly owns independent qualification rather than implementation absorption. It introduces no separate product architecture in its scope: reuse CM01/02/03 and the security/privacy decisions, freeze its exact scenario denominator, and route any implementation defect back to its owner. Its unrun scenarios are qualification gates, not grounds to manufacture another ADR.
