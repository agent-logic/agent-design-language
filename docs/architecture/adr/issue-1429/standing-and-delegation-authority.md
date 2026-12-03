# Evidence-bound standing and delegated action

## Status

Proposed record under ADL #1429. Explicit source decisions and delivered implementations are identified below; this new record is not itself accepted. No release, runtime activation or qualification is inferred.

## Context

Citizen identity, standing, grants and current delegated authority are distinct owners. A captured signature or historical receipt must not become a current permission.

## Decision proposed for recording

Keep standing in existing governance checkpoint and durable CAS. Authenticated finite policy binds exact subject, policy hashes, revision/history and operator permissions. Restriction narrows scope; restoration names the current restriction’s predecessor; revoked is terminal in the bounded profile. Preserve operator-attested evidence/challenge context without calling it machine-proven misconduct. History lookup requires separate current permission and never falls through to mutation. Delegated invocation binds stable sender identity, original permit/digest, current challenge/response and recipient physical guard; pending/uncertain replay never redispatches. Credential/session generation does not mint a new subject or original invocation.

## Alternatives and rationale

Connection or actor class alone cannot grant authority. Restoring an arbitrary old restriction loses intervening lineage. Re-signing old evidence as current authority hides revocation. Treating credential rotation as a new identity duplicates accounted work.

## Consequences, compatibility and rollback

Existing grant/commitment revocations remain independent of standing transitions. Same-database receipt/checkpoint atomicity detects partial loss, not total erasure of trusted anchors. Delegation’s finite connection/transport limits are not a global zero-queue guarantee. Source authorization when signing a response does not promise instantaneous retroactive cancellation of already admitted remote work. Rollback cannot delete historical requests, evidence or physical outcomes.

## Supersession and ownership

Refines the governance scope of ADR 0015 and complements citizen-continuity candidates. It does not supersede security-owner key/authorization decisions or claim general appeals/remote policy completeness. Runtime remains the enforcement owner.

## Source evidence

- [Runtime standing contract](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/ghb/gov03/STANDING_CONTRACT.md).
- [Runtime delegated action contract](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/ghb/gov11/CONTRACT.md).
- Runtime #305/#306 and corresponding source/review/installed records retain distinct acceptance facts.

## Validation and approval boundary

Read-only source, issue and delivery inventory inspection. No product tests, paid runs, infrastructure changes or runtime actions. Final cross-repository review and exact links remain required under #1429. Actual owner evidence must support each implementation claim; architectural acceptance and release acceptance are separate decisions.

## GOV01 actor admission and physical-effect mediation

The [GOV01 actor/action contract](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/ghb/gov01/ACTOR_ACTION_CONTRACT.md) binds host-selected actors, trust roots, origin, destination and credential generation. Citizen admission consumes signed identity/checkpoint/private-history evidence; guest/operator records acquire no citizen continuity identity. Proposal actor strings and catalog visibility grant nothing. The dedicated Freedom Gate permit key is independently root-pinned and cannot alias operation, continuity, private-state, policy, authority or operator keys. Its bootstrap digest binds the existing durable gate checkpoint; file changes cannot reset consumed allowances. Failed checkpoint persistence poisons the host.

The common path verifies current actor admission, normalizes UTS arguments, compiles the existing move-only ACC/live permit, reserves the durable invocation, mediates/checkpoints Freedom Gate and retains the signed trace before effects. Dispatch and physical guard recheck current host/authority/time/cancellation/constraints. Gate authority and live permit are both required; serialized trace alone is inert. Stable replay excludes observation time while retaining actual provider/response evidence. Completed readback revalidates without mediating again; pending/unknown work never gains retry permission. The host-selected malformed-response reflex does not let model text select an execution rule, recurse on errors or convert cancellation into an action. These choices reject model-selected trust roots, duplicate effect ledgers and trace-as-permit shortcuts.

## GOV02 finite rights/duties policy and retained-action queries

The [GOV02 contract](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/ghb/gov02/RIGHTS_DUTIES_CONTRACT.md) adds an optional finite policy document whose canonical digest equals the existing signed bootstrap policy hash, commitment and trace binding. Unique actor-class/origin/action/resource rules narrow action units and list concrete duties; executable policy expressions and a parallel policy engine are excluded. Absence preserves prior signed bootstrap compatibility and GOV01 behavior but produces no rights/duties verdict. Policy replacement uses explicit bootstrap migration, never a file edit alone.

Evaluation records original action/resource/units, actor class/origin, exact policy/grant/request/permit/trace identities and time. Duties remain required obligations; a trace does not prove fulfillment, success, standing or reusable capacity. The result hash is neither signature nor permit. Retained-action queries reconstruct current admission and the original completed action, refuse stale/revoked/mismatched evidence, and permit only a later evaluation time. They never actuate, mediate, reserve, debit resources or initialize a missing checkpoint. This keeps inspection distinct from authority and preserves restart compatibility without replaying effects.

GOV01/02 implementation, controlled installed profiles and independent producer reviews remain separately attributed in the evidence register; this record adds no fresh execution or full RV08 acceptance. Neither contract implements general constitutional appeals or replaces GOV03/11.

## Later delivered INITIAL custody and exact-base signed revisions

The resumed audit inspected later delivered [Runtime PR #330](https://github.com/agent-logic/agent-logic-runtime/pull/330), final head `45f42a67c8a3deb016d78598613b7956c6fd657f`, merge `3de1542bb4a6d4bd6c9c84fff36b1558ce183022`. Its [INITIAL contract](https://github.com/agent-logic/agent-logic-runtime/blob/45f42a67c8a3deb016d78598613b7956c6fd657f/docs/runtime/INITIAL_GOVERNANCE.md) permits explicit operator-reviewed installation only for affected operation/projection authorities with zero known consumers. The live physical owner census includes historical governed effects; missing tables, unknown coverage, pending declarations and uninspected optional sites refuse rather than count as zero. A continuity signature authenticates census facts, not GOV issuance authority. Resident class is explicitly newly admitted, never inferred retrospectively from a model roster or old conversations.

The existing database is acquired exclusively after supported stop; post-stop checkpoint facts are rechecked. New signer custody is create-only and fsynced before success. The [typed signed edge](https://github.com/agent-logic/agent-logic-runtime/blob/45f42a67c8a3deb016d78598613b7956c6fd657f/adl-runtime-kernel/src/initial_governance/transition.rs) permits exactly the previously unused operation/projection roles to differ, binds six distinct retained issuer roles and preserves control/continuity keys and logical history. Pending publication blocks startup. Same-operation reconcile advances captured attributable effects with retained signers; it cannot reset a bound authority or recover a lost seed from a public key. This explicit installation route does not contradict GOV01's prohibition on ordinary startup manufacturing a signer or grants.

[Runtime PR #336](https://github.com/agent-logic/agent-logic-runtime/pull/336), final head `860c13be59f1ca0b8bad05d039e4d0155f9faf7e`, merge `9876a64da86389d4d95e9164759c262e82ec7e85`, adds a narrower [contained-tool risk revision](https://github.com/agent-logic/agent-logic-runtime/blob/860c13be59f1ca0b8bad05d039e4d0155f9faf7e/docs/runtime/CONTAINED_TOOL_RISK_REVISION.md). It signs an exact-base correction of selected existing ContainerWorkspace grants from high to medium after completed INITIAL, without new grants/scopes/actors/keys/expiry or an override of a HIGH Gate result. Actual compiler and current Citizen/GOV preflight must be explicitly Allowed without issuing an execution permit. The installed owner captures the complete signed operation before publication; reconciliation reuses it and never re-signs or performs another INITIAL. Startup verifies public completion, not private signer seeds. A policy's signing-time validity is not a later Runtime shutdown deadline; ordinary grant expiry and current execution checks remain effective.

Alternatives that reset consumed allowances, infer absence from unclassified records, or treat a correction as permission to bypass normal dispatch are excluded by these exact-owner boundaries. Source code and delivered PR identities were inspected; retained installed/CI assertions remain attributed producer evidence. This audit performed no census, installation, signer access, revision, service action or qualification. These supplements add proposed documentation, not retrospective acceptance.
