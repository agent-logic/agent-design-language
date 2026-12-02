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
