# C-SDLC improvements for v0.93.2

## Existing C-SDLC improvements

The four existing issues below are closed as of December 11, 2026. Reuse their accepted delivery evidence; do not recreate or rerun them for bookkeeping. See the [current milestone checkpoint](../STATUS_v0.93.2.md) for remaining work.

- [C-SDLC #296](https://github.com/agent-logic/cognitive-sdlc/issues/296): Use one editable issue source and remove projection-drift gates — closed; Sprint 1.
- [C-SDLC #297](https://github.com/agent-logic/cognitive-sdlc/issues/297): Preserve proof and review across metadata-only edits — closed; Sprint 1.
- [C-SDLC #298](https://github.com/agent-logic/cognitive-sdlc/issues/298): Remove mandatory portable-review attestation and publication receipt gates — closed; Sprint 1.
- [C-SDLC #299](https://github.com/agent-logic/cognitive-sdlc/issues/299): Simplify lifecycle commands with optional start and consolidated delivery — closed; Sprint 1.

#299 depends on #296, #297 and #298. Their accepted outcomes are inputs to later work; CodeFriend assessment depends on #299. The milestone quality gate includes their completion. Existing #304 remains an additional separately tracked remount-reliability fix; it is not one of these four improvements. CI #205 is required independently; see [CI normalization](CI_NORMALIZATION_v0.93.2.md). Their original planning snapshot recorded unassigned GitHub milestone metadata; that historical metadata observation is not a current implementation blocker.

## Acceptance authority

The linked existing issues retain their complete acceptance, compatibility and validation requirements. No shared binary replacement, Runtime restart, deployment, duplicate issue creation or additional state machinery is part of this planning change. CI distinguishes code from non-paper documentation and excludes papers.
