# GHB versioned data contracts and installed consumer ownership

## Status

Proposed documentation under ADL #1429 for v0.93.2 GHB-WP00/01/02. Reuses accepted ADR 0008; no accepted record is superseded. Historical source delivery and bounded installed consumption are distinct from architectural acceptance of this new record.

## Context and decision proposed for recording

The frozen v0.8 reader and schemas remain unchanged. Public ADL owns one canonical editable v1 contract and deterministic versioned distribution; Runtime consumes the installed distribution through a separate reader. Producer identity pins are compiled into the consumer. Explicit installed contract-root selection is mandatory: no sibling checkout, working-directory, source or network fallback. Exact inventory, versions, sizes and hashes must match; symlink/hardlink aliases and undeclared files refuse.

Current context is independently supplied by the existing resident/body/incarnation/objective/policy/memory/continuity/archive owners. Packet external references do not authenticate those authorities. Strict JSON rejects duplicate/non-ASCII keys and floats. Canonical record SHA-256 uses recursively sorted compact UTF-8 JSON without a trailing newline. Semantic validation enforces reference resolution, current-context equality, resource bounds, transition chains, task/improvement separation, replay restrictions and recovery blocking. It reports authority_authenticated=false and execution_performed=false.

Legacy adoption does not activate a resident; missing historical authority remains a gap. Numeric deltas do not become Bayesian posteriors. The synthetic tool-lending profile remains proposed/unexecuted; corpus text/digest, split seed, dedication and thresholds require independent freezing before experimental admission. Existing Birthday, learning, memory and continuity owners remain authoritative.

## Alternatives and rationale

A second mutable schema in Runtime would drift from ADL. Automatic sibling/network lookup would make package behavior depend on undeclared inputs. Trusting packet-supplied digests as freshness or authority would let the proposal authenticate itself. Replacing the frozen v0.8 reader would obscure compatibility. Explicit installed consumption avoids those alternatives while keeping validation separate from operation admission.

## Consequences, compatibility and rollback

Consumers reject unknown versions or missing canonical distributions. Data validation cannot authenticate receipts or validate a statistical model. Versioned distributions preserve prior contract consumption; unsupported migration refuses rather than silently rewriting old authority. No Runtime resident restart or live activation follows from installing a data reader.

## Evidence and validation boundary

- [Installed consumer #251](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/ghb/INSTALLED_V1_CONSUMER_251.md).
- [Sprint 1 evidence #244](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/ghb/SPRINT1_ACCEPTANCE_244.md) retains ADL PRs #1417/#1419/#1420 and Runtime #248/#254, exact reviewed revisions and adverse history.
- Runtime source `adl/src/godel/ghb_v1.rs` at that revision owns the separate reader. Recorded macOS aarch64 proof is five valid and twenty refusal CLI cases from the shipped isolated package. Earlier incomplete 21-case attempt remains adverse history. Linux package verification is not Linux GHB consumption proof.

This audit inspected source/evidence only and reran no consumers. Historical bounded data-consumption proof establishes neither empirical improvement nor Gate A/B. Later concrete activation selections must return through the owner revisit register; their future implementation and Gate A/B proof are not claimed by the matrix.
