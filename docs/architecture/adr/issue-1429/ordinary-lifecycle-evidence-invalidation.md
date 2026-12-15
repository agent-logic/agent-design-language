# Ordinary lifecycle evidence invalidation and delivery

## Status

Proposed reconciliation under ADL #1429. Existing accepted ADR 0086/0087 remain intact. The authenticated installed C-SDLC package remains lifecycle authority; ordinary authorized gh is transport and not native lifecycle proof.

## Context

The v0.93.2 lifecycle changes distinguish editable semantic intent from derived cards and separate source review, metadata changes, package provenance, remote merge and optional local cleanup. Legacy projections and unrelated mutable PR-body attestations cannot become an independent publication authority.

## Decision proposed for recording

Use one editable issue source. Preserve conflicting user edits and historical records while treating rendered views as projections. Classify amendments by actual changed inputs: title/body-only edits preserve applicable proof/review; changed source/head/configuration/linkage invalidates the evidence it affects. Closing-link changes are semantic and cannot be hidden as display-only metadata.

Independent candidate review and authenticated package provenance remain required. Remove unrelated mandatory portable-review attestation and mutable publication-body gates without inventing passing source or CI results. Optional safe start derives a registered issue worktree; delivery compares the independently reviewed expected head and freshly observed base with required checks. Confirmed expected-head merge is delivery; issue closure and local reconciliation are separately reported. Cleanup is optional maintenance and cannot erase uncertain operation history.

Filesystem remounts are not an authority change. Installation identity/provenance must remain authenticated without introducing a machine-local location policy as a substitute for package identity. Different heads, context, registration or package bytes remain distinct and must not be silently adopted.

## Alternatives and rationale

Dual editable card/state authority recreates drift. Re-running all proof for display changes wastes work without improving source evidence. Trusting every body edit preserves unsafe changed closing relations. A portable attestation unrelated to the actual reviewed candidate cannot replace exact-head review. Treating issue closure or cleanup as delivery confuses remote and local effects. The chosen boundaries retain the source/evidence checks while narrowing invalidation to actual changes.

## Consequences, compatibility and rollback

Historical projections remain inspectable. Interrupted operations retain exact identity and supported recovery; changed operation keys never resolve uncertainty. No automatic restoration after new effects is authorized. Package changes, shared binary replacement and application-specific migration still require their own evidence. Removing a gate does not authorize fabricated CI or bypass independently reviewed source.

## Supersession and ownership

Refines accepted ADR 0086’s single-owner and explicit-recovery decision and ADR 0087’s before/after-effects restore rule. No older ADR is rewritten. Current native command contracts and repository transport policy remain authoritative for each actual invocation.

## Source evidence

- [C-SDLC #296](https://github.com/agent-logic/cognitive-sdlc/issues/296), delivered PR #306, merge `87519cede76206612641ee03fc18f9b5bdd5efe0`.
- [#297](https://github.com/agent-logic/cognitive-sdlc/issues/297), PR #305, merge `a78581b2a7760b316a15bbcad130e4692114211a`.
- [#298](https://github.com/agent-logic/cognitive-sdlc/issues/298), PR #307, merge `5d22802faf055921bfe2ac56b1c0ef94252d1341`.
- [#299](https://github.com/agent-logic/cognitive-sdlc/issues/299), PR #308, merge `007f84b4a98ba2c38767f67dadc88a142e1cfa88`.
- [#304](https://github.com/agent-logic/cognitive-sdlc/issues/304), PR #311, merge `7429dbacf6a5442d92762f291c0c27f273175edb`.
- Actual semantic content and local intent implementation inspected at owner revision `726ab87898e82bea8aeb2bc1b60a051fe788d1db`.

## Validation and approval boundary

Read-only issue, merged-PR and source inspection; no lifecycle test/build/repair executed. #423 separately owns the observed current native preparation refusal. Its existence does not invalidate historical delivered decisions or establish this ADR’s acceptance. Independent review and complete row-level correspondence remain required.

## ADL1275 repository-adapter application of existing authority

[ADL PR #1354](https://github.com/agent-logic/agent-design-language/pull/1354) delivered the thirteen-repository adapter audit at final head `9a4f917d233ea04d2d4fcd816c32148157c38bd3`, merge `8bdfd51f7ac6bef1701019b22b6cba4e7d5095bd`. Its [source-pinned contract inventory](https://github.com/agent-logic/agent-design-language/blob/9a4f917d233ea04d2d4fcd816c32148157c38bd3/docs/repository-split/adapter-admission-1275/CONTRACTS.json) distinguishes seven migrated adapters from six preserved native contexts. The [dated reconciliation report](https://github.com/agent-logic/agent-design-language/blob/9a4f917d233ea04d2d4fcd816c32148157c38bd3/docs/repository-split/adapter-admission-1275/README.md) separates original package provenance, final-head lifecycle representatives, current admission observations and deferred cleanup. Intermediate missing-package/pending statements remain historical; they are not current waivers or new work instructions.

All seven pinned migrated launchers were read through gh, together with their descriptors. Their executable source is byte-identical (SHA-256 `596d64ad2a50951ace9e9365a048f8eaee352b0c76b73952b2a96ece6c3f6b1f`). The launcher compares configured and effective canonical origin, requires an explicit absolute unaliased installed executable, checks paired manifest/installation-verification/manual/registry resources, rejects repository-root redirection and delegates execution to the native owner. Discovery output explicitly denies authority. Descriptors keep cards in the native bound worktree, location an explicit caller preference, and per-repository validation separate from product acceptance. No ADL-source fallback or second semantic state owner is introduced.

The seven source pins are organization website `e30187fd6ab1c16f37066ff6fcfb73838f4b7c6a`, CodeFriend website `a8cb0338e5e1b7cc6c7cedc16d2afa151244c9c2`, UTS `149fa7a0db3cc69bcfe059b29ac0abdb93a3777c`, Reserve `05f0d5cbe1081e1ed789c36e2e65e7cd94ef79f5`, GHB paper `ebdcf0b2751c44fb5911a1515648453f95be4aa3`, C-SDLC paper `b81158dce4cb5ab0faf04bc9711fb6a30199c4d4` and General Intelligence paper `e38abf8850414fdc550f652d9620a3fdd951908e`. The contract inventory supplies repository/path identity for each; no unrelated private descriptor notes are republished.

This is a justified no-new-ADR application of ADR0086's canonical semantic content and ADR0087's native single-writer/explicit recovery boundary: repository discovery does not acquire authority, projections do not replace state, and retained unknown operations cannot be cleared by migration. The demonstrated bootstrap uses a canonical repository with an existing GitHub coordination issue but no prepared native issue; it is not proof for a repository with no issues whatsoever. Adapter capability and retirement of the bounded #1269 documentation exception do not accept Runtime/CodeFriend/security products, install a newer shared package, or erase cleanup refusals. The retired report-consistency Python checker was inspected at its original source object, not restored or executed in current public ADL.
