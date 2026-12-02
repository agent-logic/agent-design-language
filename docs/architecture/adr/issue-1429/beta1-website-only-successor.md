# Beta 1 website-only scope and separate operational acceptance

## Status

Proposed record under ADL #1429. Explicit source decisions and delivered implementations are identified below; this new record is not itself accepted. No release, runtime activation or qualification is inferred.

## Context

Accepted ADR 0084 required hosted and paired-local website journeys plus CLI. CodeFriend #139 records a later operator-approved website-only revision dated 2026-10-26. The November 19 replacement mini-sprint #272 preserves existing gates and completed work instead of declaring the unfinished qualification complete.

## Decision proposed for recording

Record website-only invited Beta 1, design for 10,000 registered accounts, and a cap of 100 concurrently active accounts with explicit 101st refusal. Active accounts are not tabs or simultaneous analyses; worker/provider/job concurrency has independent bounds. The complete journey catalogue remains 24 identities: 23 hosted journeys require actual final-candidate evidence; J11 CLI/paired-local customer use is explicitly deferred. Preserve #139 integration, #172 independent qualification and #92 release/audience/environment ownership. Source delivery, labelled samples and demo readiness do not close those gates.

## Alternatives and rationale

Keeping both modes in current Beta 1 contradicts the later recorded operator direction. Silently deleting J11 would lose its identity and history. Treating website-only as permission to weaken isolation, consent or recovery would change unrelated invariants. Explicit deferred identity and retained product gates preserve those distinctions. These are this record’s rationale, not invented historical deliberation.

## Consequences, compatibility and rollback

Retain accepted hosted components and exact identities; reuse proof only when inputs and behavior are unchanged. The scope change does not erase old local-agent evidence or turn it into current hosted qualification. Normal update/rollback and safe disablement remain required. Reintroducing J11 requires a separately scoped product decision and compatible consumer proof. Existing failed/uncertain provider operations cannot be replayed to improve acceptance counts.

## Supersession and ownership

Proposes superseding only ADR 0084’s Beta 1 execution-mode requirement for the later website-only scope. Do not modify ADR 0084’s original accepted wording or pretend this successor is accepted. CodeFriend and website owners retain their canonical implementation and operations contracts.

## Source evidence

- [CodeFriend #139](https://github.com/agent-logic/codefriend/issues/139), current issue body observed through gh 2026-12-01.
- [CodeFriend #172](https://github.com/agent-logic/codefriend/issues/172), full qualification denominator and deferred J11.
- [CodeFriend #272](https://github.com/agent-logic/codefriend/issues/272), replacement operational mini-sprint; closed tracker state alone is not gate acceptance.
- [Accepted ADR 0084](../../../adr/0084-cf-09.md).

## Validation and approval boundary

Read-only source, issue and delivery inventory inspection. No product tests, paid runs, infrastructure changes or runtime actions. Final cross-repository review and exact links remain required under #1429. Actual owner evidence must support each implementation claim; architectural acceptance and release acceptance are separate decisions.
