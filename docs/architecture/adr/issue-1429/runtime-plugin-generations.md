# Runtime plugin lifecycle and fenced generation decisions

## Status

Proposed documentation under ADL #1429. No architectural acceptance, implementation completion, installed qualification or release is asserted. The Runtime repository retains canonical implementation authority. ADR 0074 remains unchanged and explicitly excludes Runtime v4.

## Context

The delivered RV-01 contract separates a discovered package from activation authority. Native adaptation, durable generation transitions and CheckpointStore state migration subsequently consume this contract. Existing ADR 0054 describes the guardian/kernel boundary and ADR 0074 describes older generation source topology; neither records these v4 transaction decisions.

## Decision proposed for recording

Keep CSM/topology, host policy and existing governance authoritative. Package capabilities are requests; effective grants and maxima are bounded intersections. Native components are rebuilt per generation, without a stable Rust shared-library ABI promise. Process/WASM transports project the same semantic contract and do not create a scheduler or authority owner.

Bind every operation and physical effect to logical instance and monotonic epoch. Serialize reservation/dispatch with the effect-owner fence or use a destination fence. Retain dispatched uncertain effects; cancellation or process exit cannot turn them into never-dispatched work. Refuse transitions that cannot preserve exclusivity.

Stage and quiesce before one durable active-head CAS comparing the exact parent digest/epoch. Routing, grants and checkpoint ownership project that committed head. A committed head wins over a missing journal tail; corrupt authority makes the service unavailable rather than selecting a convenient surviving process. Rollback allocates a fresh epoch and does not reuse stale authority.

Version state/configuration and migrate into staging. RV-09 uses the registered compiled CheckpointStore metadata transformation, leaves caller payload bytes opaque, and selects the current same-epoch cursor through existing generation ownership. Interrupted Started transformations remain Unknown and cannot be redispatched under a new caller-ID alias. Configuration participants and dependency-safe removal retain the same transaction and explicit queued/running/unknown dispositions; their normative contract is not proof that deferred implementation exists.

## Alternatives and rationale

Independent route/config/state selectors would simplify local updates but permit mixed authoritative generations. Selecting by process liveness or largest observed epoch discards transaction identity. In-place checkpoint migration loses the last-known-good input. Generic retries after dispatched effects can duplicate operations. These are rejected alternatives derived from the contract's invariants, not newly attributed operator deliberations.

## Consequences and compatibility

Admission can refuse unsafe adapters or unavailable recovery inputs. Native cooperative work budgets do not promise hard interruption. State metadata migration preserves payload meaning but still needs exact schema/provenance compatibility. Forward-only policy can refuse rollback requirements. Process/WASM parity, provider plugins and installed recovery each retain their own acceptance denominator.

## Rollback and supersession

No accepted ADR is superseded by this proposal. Refines ADR 0054 and complements proposed ADR 0074 without extending its scope retrospectively. New transactions retain original effects, selected state and compatibility evidence. A previous snapshot alone is insufficient after intervening writes.

## Source evidence

Pinned Runtime inspection revision: `f49241ef523a139567b584f01d6d07c7590ba841`.

- [RV-01 normative contract](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/runtime-v4/plugin-contract-v1.md); delivered contract merge `43f600c38227dac69cd59e7c001cd969fb39bbe7` / PR #293.
- [RV-09 migration contract](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/runtime-v4/state-migration-rv09.md); merge `9f2bc575a717a36b4408656a2665a964e6e11987` / PR #301.
- [RV-10 current issue](https://github.com/agent-logic/agent-logic-runtime/issues/302): observed 2026-12-01; broader live configuration work deferred by GHB-only direction. Its original acceptance is not waived.

## Validation and approval boundary

This packet inspected normative contracts and delivered change paths; it ran no Runtime tests, services or qualification. RV-01/02/03/09 correspondence is supplemented below. RV-04/05/07/11 current normative choices are mapped below; RV-06/08 are proof outcomes reusing those choices. Future implementation choices must be recorded when selected; this ADR does not pretend they already exist. Human/owner acceptance of this proposed ADR remains unresolved.

## Delivered native adaptation and generation correspondence

RV-02 retains the original 27 built-in registrations, component IDs, ports, service-contract v2 and Kernel scheduler. The host projection must match before construction; declarations do not grant new host calls or quotas. Artifact archive, receipt, executable and projection hashes remain different identity units. The bridge explicitly lacks new plugin epochs and quotas; RV-03 supplies generation ownership. These decisions are recorded in the [native adapter contract](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/runtime-v4/native-adapter-rv02.md), delivered through [PR #297](https://github.com/agent-logic/agent-logic-runtime/pull/297).

RV-03 extends the existing Kernel database rather than introducing a transaction service. One immediate-durability database transaction changes the head and commit record; the shared generation fence surrounds reservation, synchronous physical effect and outcome. Missing outcome after a crash remains unknown and nonreplayable. Async effects without an owner fence refuse before reservation. CheckpointStore/Lifelog retain immutable state references; legitimate later writes do not rewrite those snapshots. Frame intent is distinct from actual acknowledged publication. See the [generation contract](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/runtime-v4/native-generations-rv03.md), delivered through [PR #299](https://github.com/agent-logic/agent-logic-runtime/pull/299). Its declared 26 scenarios are not new executions by this audit.

RV-10's broader live reconfiguration remains explicitly deferred by the current GHB-only direction in #302. This record preserves its normative transaction requirement without claiming an implementation-selected configuration protocol. New removal, transport, engine or provider design choices require renewed source/ADR correspondence when selected; unexecuted implementation and installed proof remain their own gates.

## Current normative choices and future selection triggers

The pinned RV-01 contract already selects constraints for later packages; their absence from an implemented adapter is not absence of architecture:

| Package | Inherited selected constraint | Future implementation / selection revisit trigger |
| --- | --- | --- |
| RV-04 | Authenticated scoped IPC, closed inherited authority, bounded streams, deadlines, reaped owned descendants and retained uncertainty after termination. | Actual non-core plugin/transport/supervisor choices and owner review. Existing Shepherd is not declared a generic authenticated adapter. |
| RV-05 | WIT is a generated semantic projection; imports grant nothing, fuel/memory/host-call bounds and interruption required, dispatched host effects remain owned. | Actual engine, generated WIT/conformance and hard-limit enforcement choices and review. |
| RV-06 | Identical CSM schemas, queue/full policies, grants/epochs/call IDs, deadlines, error/recovery/evidence semantics across native/process/WASM; unsupported semantics refuse admission. | Actual parity module and permitted timing/transport differences. |
| RV-07 | Existing provider registry/preparation/cancellation/capacity owners remain owners; manifests cannot grant credentials or override host policy. | Actual host-owned credential/config projection and common inference adapter correspondence. |
| RV-08 | Verify package identity/signature before staging without activation; validate checkpoint integrity/freshness/source epoch; rollback needs tested compatibility and a new governed epoch. | Exact signing/install/recovery/Observatory and known-good rollback design, source and consumer evidence. |
| RV-11 | Compute reverse dependencies and mandatory users before quiesce; require replacement or explicit stopped dependents; fence routes/handles, dispose queued/unknown work and release only owned resources. | Actual graph/removal transaction/recovery integration and review. |

These are the currently selected normative choices, supported by the row-specific source comparison. Future unselected choices are not asserted to exist and missing execution alone is not an ADR omission. Existing `component.rs`, `contract.rs`, `continuity.rs`, `config_reload.rs`, `provider_registry.rs` and `shepherd.rs` have narrower responsibilities in RV-01's owner map. No generic compliance is inferred from their names or presence. The revisit trigger is the responsible package's first additional design selection or a changed owner boundary, before claiming conformance. Runtime #302 explicitly defers broader reload/process/WASM/provider-plugin work under the current GHB-only direction; that scheduling decision does not waive any original implementation or installed obligation.

## Later delivered TLS/checkpoint lineage: partial RV08 correspondence

[Runtime PR #332](https://github.com/agent-logic/agent-logic-runtime/pull/332) delivered transport TLS renewal at final head `f3019d91f8c14af2ce7b72a6dc02c05662b39148`, merge `9d09a642bac74de8780a486ea837fbdcb53527c4`. The [renewal contract](https://github.com/agent-logic/agent-logic-runtime/blob/f3019d91f8c14af2ce7b72a6dc02c05662b39148/docs/runtime/TLS_IDENTITY_RENEWAL.md) preserves existing authority roots, actor/grants, leaf keys, configured paths, state and logical history. A reviewed policy selects complete transport-CA replacement or the exact retained same-CA signer; no signer-directory discovery or expired-certificate verification exception exists. Complete configured certificate/trust coverage and chain/SAN/EKU/private-key checks precede publication. Certificate validity horizons are not process deadlines.

The [signed TLS edge verifier](https://github.com/agent-logic/agent-logic-runtime/blob/f3019d91f8c14af2ce7b72a6dc02c05662b39148/adl-runtime-kernel/src/tls_identity_transition/sequence.rs) permits only the serving TLS identity field to change in the binding, checks consecutive generations and exact old/new file-key sets, and retains strict continuity signatures. Serving identity uses the existing BLAKE3 certificate-chain hash; SHA-256 pins file/artifact custody and cannot replace that identity unit. Composed TLS/INITIAL edge sequences preserve original history; pending or incomplete custody refuses startup and same-operation recovery cannot regenerate roots or blindly restore an old binary. This supplies specific recovery/identity architecture evidence, not the complete signing/plugin/Observatory/rollback qualification required by RV08. The row has a no-new-ADR disposition for its qualification-only scope; its actual installed acceptance remains unproved. No renewal, service action, key access or installed proof ran here.

## Qualification dispositions

RV-06 proves cross-adapter equivalence against the same selected CSM semantics; a test module or unexecuted parity matrix does not create another authority or ABI. RV-08's execution specification explicitly assigns installed qualification and returns implementation defects to their owners rather than absorbing implementation. Its signing, checkpoint, generation, Observatory and known-good rollback constraints reuse this record and existing owner contracts. Both therefore have no-new-ADR dispositions at the current selected scope. Actual future implementation or compatibility changes must revisit the owner record; these dispositions certify no passing execution.
