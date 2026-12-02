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
