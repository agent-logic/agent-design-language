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

## Report/export and review-correctness correspondence

The website-only execution-mode revision does not replace the accepted report or review-pipeline decisions. [ADR0083](../../../adr/0083-cf-08.md) binds approval to the exact run/findings, manifests, renderer versions, claims and target; Markdown/HTML/PDF retain the same approved semantic claim set without making a rendered file another authority. Changes invalidate the applicable approval, and rendering is not external publication. The historical ADR's missing-PDF implementation statement remains true at its original pinned revision, not a claim that later PDF delivery never occurred.

[CodeFriend PR146 / issue121](https://github.com/agent-logic/codefriend/pull/146), final head `23772bbe01315a7bb027b6f632afaf91d926f12e`, merge `036be29f90ae6fc1d6e000fa03d8105c32dc0d9b`, implements the later report/export slice. Its [integration write set](https://github.com/agent-logic/codefriend/blob/23772bbe01315a7bb027b6f632afaf91d926f12e/docs/codefriend/121-production-integration-write-set.md) selects a separately versioned 1.1.0 template package, manifest-pinned source/styles/fonts/licenses and exact catalog format admission while preserving legacy-package verification. Customer fields map through validated presentation/template contracts rather than fictional sample prose. Missing or incompatible renderer/runtime members refuse; no system-browser or old-design fallback is a successful substitute. PDF normalization removes only nonsemantic volatility while retaining text, links, tags and fonts; exact readback and approval checks remain. The [export owner](https://github.com/agent-logic/codefriend/blob/23772bbe01315a7bb027b6f632afaf91d926f12e/crates/codefriend/src/codefriend/server/publication_export.rs) retains create-only reservations, authorization/binding/approval identity and ambiguous-effect non-replay. The producer reports 26 report kinds and 78 publication-format exports at its recorded candidate; this audit ran no exporter and does not generalize those counts into all-platform or release qualification.

[ADR0081](../../../adr/0081-cf-06.md) retains four information-isolated roles, lane commitment before peer exposure, attributed synthesis with disagreements/limitations, and separately usable advisory remediation/test plans. Missing or failed lanes cannot become a completed review. Vendor diversity is not the independence criterion. [CodeFriend PR134 / issue123](https://github.com/agent-logic/codefriend/pull/134), head `11e06ee04aa6b38412e0eeca15ae7963f40aa33d`, merge `dfade33d2ed87be7622cbf93b81b165b52a533c3`, reuses those review/evidence and durable recovery boundaries rather than introducing another pipeline. Its [proof plan](https://github.com/agent-logic/codefriend/blob/11e06ee04aa6b38412e0eeca15ae7963f40aa33d/docs/codefriend/beta1/recovery-123/PROOF_PLAN.md) maps same-run observation, restart/duplicate/unknown-effect refusal, unsupported-citation withholding and visible incomplete lanes. Six copied ADL/Vector snippet cases establish bounded citation/partial mechanics, not semantic model quality or full-repository analysis; historical 23-pass/1-fail evidence is not relabelled as a new execution.

The accepted [ADR0079 graph/explanation boundary](../../../adr/0079-cf-04.md), [ADR0080 fitness-runner boundary](../../../adr/0080-cf-05.md) and [ADR0082 compatible-history/Memory Palace boundary](../../../adr/0082-cf-07.md) remain independently scoped: inferred graph intent is not an accepted rationale; unevaluated or failed machine rules are not passes; partial history cannot prove resolution; Memory Palace context is not another evidence store. The two delivered slices above do not supersede those decisions or establish every associated capability. This explicit reuse avoids either duplicating accepted ADRs or treating website scope as sufficient renderer/reviewer architecture coverage.
