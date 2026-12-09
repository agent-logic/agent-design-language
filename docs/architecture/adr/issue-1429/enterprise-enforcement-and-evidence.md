# Enterprise enforcement, incident evidence and protected data lifecycle

## Status

Proposed documentation under ADL #1429; no retrospective architectural acceptance. Security and CodeFriend own canonical implementation and exact consumer qualification. Existing accepted ADRs 0077/0078/0084/0085 retain their historical scope.

## Context

Beta 1 crosses website/native/Runtime/provider boundaries. Authentication of a connection or a digest cannot alone authorize a protected action. The v0.93.2 security work implements narrower concrete guarantees than blanket zero trust, perfect redaction or universal deletion.

## Decision proposed for recording

Resolve immutable principal, tenant, repository and operation ownership from authenticated operator-controlled registry inputs. Construct Runtime authority context and constraints from one trusted snapshot. The enterprise adapter intersects its allowed grants with Runtime baseline grants and applies deny-first context revocation; it cannot enlarge Runtime authority. Service/paired-agent kinds and existing connections grant nothing implicitly.

Durably reserve request identity and sequence; serialize current generation checks with protected effects. Recheck credentials/grants after awaits and at dispatch. A previously admitted effect remains an original cancellation/reconciliation obligation, never retroactively zero or automatically replayable.

Bind keys to tenant/repository, generation and signing purpose. Retain immutable key IDs, rotation, revocation and tombstones. Redacted signed audit chains have an independently retained trusted head; admission audit commits before effects. Read access to audit requires its own current grant and operation ownership. Incident review preserves linked provenance and challenge evidence without interpreting source fixtures as universal operational acceptance.

Content deletion inventories the exact owned operation directory. An exclusive lease fences in-flight readers/renderers; durable deletion markers block ordinary content access after partial failures. Retain identity/deletion/security metadata and expose excluded provider copies, backups, absent paired-copy features and partial removal rather than claiming all external copies are gone. Supported restore must preserve current isolation and tombstones.

## Alternatives and rationale

Trust by service location bypasses identity. Adapter-owned baseline authority forks Runtime. Display hashes without authenticated context do not grant permission. Best-effort audit after effects loses fail-closed evidence. Deleting only a report file misses exports and retained snapshots; indiscriminate deletion loses security history. The selected ownership boundaries make each guarantee testable and preserve uncertainty.

## Consequences, compatibility and rollback

Configured provider/authority failures deny protected work; size bounds do not promise hard filesystem latency. Trust includes the private service OS account, not an attacker controlling that account. Rotation preserves chain verification without re-signing history into current authority. Rollback/restore must not re-enable revoked keys or deleted content. Legacy static-policy compatibility remains separately scoped. Installed matrix counts and source revisions are evidence for their exact consumer, not full Beta 1 release acceptance.

## Supersession and ownership

Complements accepted ADR 0078’s bounded omission/retention semantics and ADR 0077’s evidence identity. Does not supersede accepted records or change Runtime policy authority. Security #9/#10/#12/#14/#15 own bounded enforcement; #16/#17 are drill/demo consumers, not new policy engines.

## Source evidence

- [Security contract mapping](https://github.com/agent-logic/agent-logic-enterprise-security/blob/12770a03b9341a4d99efea1476b0f994177dcfae/docs/issue-9/CONTRACT_MAPPING.md), retained source may use pre-merge wording; current delivery was independently read through gh.
- [Security adapter](https://github.com/agent-logic/agent-logic-enterprise-security/blob/12770a03b9341a4d99efea1476b0f994177dcfae/src/lib.rs): exact contextual grant intersection and revocation.
- [CodeFriend policy construction](https://github.com/agent-logic/codefriend/blob/5f1ad43c7e9680747c7d87d1e5d4d2e317989bcf/crates/codefriend/src/codefriend/server/boundary/policy.rs).
- Security delivered PRs #18/#19/#22/#20/#24; original exact heads and merge identities are recorded in the #1429 evidence register.

## Validation and approval boundary

Read-only source and actual delivered PR inspection, no new security/product execution. The supplement below maps encrypted-message, checkpoint and managed-copy decisions from their distinct owner evidence; the #9 mapping alone does not establish them. Exact-candidate independent documentation/architecture review is retained separately through native issue1429. Architectural acceptance of this Proposed record remains with its decision owners.

## Message, checkpoint, incident and managed-copy correspondence

The [message-consumer contract and retained evidence map](https://github.com/agent-logic/agent-logic-enterprise-security/blob/12770a03b9341a4d99efea1476b0f994177dcfae/docs/issue-12/MESSAGE_VALIDATION_PLAN.md) records the later full contributions after its historical pending sections. Signing and recipient-encryption identities have distinct purposes. A shared packaged Rust codec, enrollment challenge and recipient-manifest binding prevent divergent verifiers; secure-required entrypoints refuse plaintext downgrade. Desired/applied key generations block dispatch during incomplete import. Sender reservation precedes nonce/sequence use; receiver durable admission and final pre-effect consume fence revocation. Missing/corrupt custody refuses bootstrap recreation. Update-before-consume denies; consume-before-update retains the admitted operation. Unknown acknowledgement preserves the original ciphertext/message/operation instead of generating a retry. Runtime67, CodeFriend11 and checkpoint8 are separate historical contribution denominators, never pooled as fresh runs.

Checkpoint signing uses current scoped keys while preserving old chain verification and rejecting revoked/wrong-purpose/tampered payloads. The [integrated #17 map](https://github.com/agent-logic/agent-logic-enterprise-security/blob/12770a03b9341a4d99efea1476b0f994177dcfae/docs/issue-17/INTEGRATED_ACCEPTANCE.md) binds actual incident consumer and rotation/checkpoint demonstrations, preserving each component identity and counting unit. Incident evidence links authenticated operations and owner dispositions; constitutional appeal integration remains a later milestone rather than an implied feature.

The initial owner-managed copy disposal boundary was explicitly rejected. [Product-managed deletion](https://github.com/agent-logic/agent-logic-enterprise-security/blob/12770a03b9341a4d99efea1476b0f994177dcfae/docs/issue-15/MANAGED_COPY_DELETION.md) requires crash-safe source-bound registration/publication, an access barrier before removal, reconciliation of every required input for multi-source copies, identity-safe removal that preserves foreign replacements, and durable partial/unresolved receipts. A tombstone must not short-circuit unfinished copy reconciliation. Unknown legacy provenance cannot be inferred from names; reviewed owner attestation binds the exact known bytes without authenticating their original provenance. Downloaded arbitrary bytes are not remotely erasable; supported delivery uses content-free managed references.

[Final #15 intake](https://github.com/agent-logic/agent-logic-enterprise-security/blob/12770a03b9341a4d99efea1476b0f994177dcfae/docs/issue-15/ACCEPTANCE_INTAKE.md) preserves the progression through managed CLI publication, website saved references, populated legacy/journey removal and restore after newer deletion. Restore reconciles the newer tombstone and registry before reads and cannot resurrect payloads. Website expiry does not imply upstream erasure; startup-triggered cleanup is not autonomous background cleanup. Native source comments saying delivery pending are pre-merge checkpoints; live merged-PR observations provide delivery identity separately. None of this claims live PITR, physical-media erasure or discovery of every historical copy.

These are proposed architectural documentation dispositions for WP-S3/S4/S5. Component evidence and later composition support the decisions; they do not turn this ADR into a unified current-release qualification receipt.
