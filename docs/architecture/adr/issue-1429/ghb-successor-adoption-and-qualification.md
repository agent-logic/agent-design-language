# GHB successor adoption, rollback and recursive qualification

## Status

Proposed documentation under ADL #1429. This records selected program constraints and identifies incomplete owner integration. It does not select an unimplemented transaction API, accept a new architecture, or establish Gate A/B. GHB-WP08–12 remain unresolved in the coverage matrix until their package-specific decisions and source/review correspondence are reconciled.

## Context

Candidate evaluation and durable resident adoption are different owners. The delivered independent evaluator explicitly has no activation authority. Existing Birthday and enlisted learning owners perform governed operations, but their presence does not demonstrate a GHB candidate-to-successor chain. The legacy promotion helper emits a threshold decision artifact; its name does not make it an activation owner.

## Decision proposed for recording

Bind a successor proposal to the exact parent, candidate, evaluator version and capability envelope before the first affected operation. Reuse existing Runtime continuity, durable learning, identity and effect owners; do not introduce a second learner, database writer or provider subsystem. A stale parent or conflicting concurrent activation must refuse rather than produce two authoritative successors. The selected successor must actually be loaded and used for subsequent work; an accepted proposal or successful schema validation cannot substitute for uptake.

Rollback is a forward lineage transition. Preserve prior bodies, evaluation decisions, failed runs, interruption state and original effect custody. Validate memory/body compatibility and explicitly dispose of intervening writes. Restoring bytes cannot erase history or replay external effects. Missing or ambiguous durable authority remains unavailable until the existing owner reconciles it.

Gate A requires an actual admitted choice before the affected operation, independent measurement, governed adoption, later resident uptake, denied/revert behavior and recovery. A clean installed consumer must bind release/config/body identities and distinguish controlled-adapter regression from live-provider evidence. The normal resident loop must reuse existing scheduling, provider, cancellation, budget and observability owners. Offline replay performs no external mutations. This record does not claim that current module issue #337 delivers that full chain.

The first public profile permits typed task-policy/reasoning-guidance data, not evaluator, authority, credentials, provider/model bindings, source, service init or persistent resident state. A later recursive-component profile requires a separate reviewed scope and initial human review of source changes. Gate B additionally needs actual bounded improvement-component change, a subsequent cycle using it, independent transfer/recovery/authority tests and explicit per-profile fleet dispositions. Opt-in rollout, shadow/canary promotion and abort/rollback criteria remain separately governed. One resident result cannot qualify every fleet profile.

Research/operator documentation must retain exact source/experiment receipts, model/data versions, actual costs and failures, reproducible instructions and a claim-to-evidence ledger. A negative or inconclusive result remains a legitimate result. No theorem, novelty, personhood, global optimality, perpetual improvement or broad performance claim follows from the program name. Scholarly publication and fleet rollout are separate authorizations.

## Alternatives and rationale

Treating a score or evaluator recommendation as activation would let proposal data authenticate its own effects. A second GHB-specific state writer would split existing continuity authority. Restoring an old head without a new lineage transition would hide intervening state and effects. Reusing final held-out tasks for tuning would undermine independent qualification. These alternatives conflict with the recorded owner and evaluation boundaries; the rationale here is source interpretation, not attributed historical deliberation.

## Consequences, compatibility and rollback

The system may legitimately defer a successor despite a favorable recommendation when current authority, state compatibility or effect custody is missing. The frozen v0.8 artifacts and newer v1 contracts retain their different scopes. Existing migration and known-good generation evidence is reusable only at its exact inputs. Runtime v4, citizen continuity, standing and installed consumer acceptance remain their own gates. No Runtime restart, provider invocation or qualification was executed by this audit.

## Existing implementation and explicit gaps

At pinned Runtime revision `f49241ef523a139567b584f01d6d07c7590ba841`, [promotion.rs](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/adl/src/godel/promotion.rs) builds evaluation/promotion artifacts from matching run/workflow inputs, computes a deterministic score and selects promote/reject at a threshold. That inspected builder does not perform resident adoption. It must not be relabelled an authenticated successor transaction or independent empirical evaluation.

The [actual-caller baseline](https://github.com/agent-logic/agent-logic-runtime/blob/f49241ef523a139567b584f01d6d07c7590ba841/docs/ghb/README.md) identifies enlisted durable learning, verified resident consumers, provider/tool and Birthday owners, while explicitly retaining the missing candidate-to-operation/adoption/evaluation chain. Its installed observations are historical, not current live state. The sibling [evaluation record](ghb-evaluation-and-promotion-boundaries.md) maps delivered Birthday and evaluator decisions without claiming their GHB integration.

WP08 still needs the actual successor transaction/migration/cleanup design and review. WP09 needs installed resident/module/load/cycle integration correspondence, including current [Runtime #337](https://github.com/agent-logic/agent-logic-runtime/issues/337). WP10 needs the separately selected mutable component/profile and protection boundaries. WP11 needs the selected longitudinal/fleet qualification design. WP12 needs the actual research/operator claim ledger. Those are explicit documentation gaps, not permission to invent missing designs or run experiments.

## Source evidence and supersession

- [Normative public profile and conformance boundary](https://github.com/agent-logic/agent-design-language/blob/11fc8cafbccca6d897ad28318bf26b92b182337c/docs/milestones/v0.93.2/ghb/NORMATIVE_SPEC_1414.md), particularly protected mutations and distinct conformance facets.
- [Retained program implementation plan](https://github.com/agent-logic/agent-design-language/blob/11fc8cafbccca6d897ad28318bf26b92b182337c/docs/milestones/v0.93.3/sources/ghb/IMPLEMENTATION_PLAN.md), WP08–12 and Gate A/B. This is planning evidence, not delivered implementation. Its original domain proposal does not override the later normative first profile.
- [Current evaluation and promotion companion](ghb-evaluation-and-promotion-boundaries.md) and [versioned contract ownership](ghb-versioned-contract-ownership.md).

Complements accepted ADR0008; supersedes no accepted record and promotes no Proposed/Deferred record. Runtime remains the implementation and operation owner. Independent review of this new documentation remains required.

## Open module integration source: selected choices, not delivery

The resumed audit inspected open [Runtime PR #344](https://github.com/agent-logic/agent-logic-runtime/pull/344), source `fbb1cab57152be19e5424a5d9032b4ee2c722f19`, for issue #337. It is not a merged delivery or Gate A receipt. Its [configuration parser](https://github.com/agent-logic/agent-logic-runtime/blob/fbb1cab57152be19e5424a5d9032b4ee2c722f19/adl-runtime-kernel/src/ghb_runtime_module/config.rs) is closed/versioned and pure: enabled defaults false, item capacities are host-bounded, content references declare locators/digests rather than authenticating them, and a recommendation threshold grants no authority. Disabled configuration is still validated.

The [component factory](https://github.com/agent-logic/agent-logic-runtime/blob/fbb1cab57152be19e5424a5d9032b4ee2c722f19/adl-runtime-kernel/src/ghb_runtime_module/component.rs) uses the existing Kernel, typed bounded ports and failure policy. Host injection selects the owner; requests cannot substitute one. The serial producer has one queued proposal output with backpressure. It validates operation/proposal correspondence and emits static errors, not private owner details. Cancellation, dropped futures and failed publication cannot authorize another execution.

[Normal host preparation](https://github.com/agent-logic/agent-logic-runtime/blob/fbb1cab57152be19e5424a5d9032b4ee2c722f19/adl-runtime-kernel/src/ghb_runtime_module/runtime_host.rs) reserves module/result registration identities before construction, reuses the existing durable generation owner and refuses unavailable recovery. Data labels for resident/office do not mint Citizen identities or grants. The injected WP06 resolver and [durable observation consumer](https://github.com/agent-logic/agent-logic-runtime/blob/fbb1cab57152be19e5424a5d9032b4ee2c722f19/adl-runtime-kernel/src/ghb_runtime_module/owner.rs) retain context, evidence/model/evaluator identities, floating-point bit representations, prior/likelihood/threshold and adverse disposition. Domain-bound checksums detect corruption, not authenticity; access control and durable CAS remain Kernel responsibilities. A favorable numerical recommendation remains distinct from actual owner activation.

The [submission table](https://github.com/agent-logic/agent-logic-runtime/blob/fbb1cab57152be19e5424a5d9032b4ee2c722f19/adl-runtime-kernel/src/ghb_runtime_module/submission.rs) retains abandoned possibly-sent operation IDs against the same capacity until their original output or generation closure resolves them. A new waiter cannot borrow that identity while a late result could arrive. These process-local reply fences are not a substitute for durable operation custody across restarts.

The imported [polis-ghb core](https://github.com/agent-logic/agent-logic-runtime/blob/fbb1cab57152be19e5424a5d9032b4ee2c722f19/polis-ghb/README.md) separates pure computation, proposal/decision and lineage replay from the injected execution owner. Its example is explicitly a test-only in-memory owner, with no production default, cryptographic origin proof or crash-safe persistence. Retained posterior replay checks artifact agreement rather than rerunning the Bayesian arithmetic. A standalone fixture pass cannot qualify Runtime admission, installed use, empirical benefit or held-out independence.

These source choices reject a parallel engine/writer, configuration-as-permission and artifact-as-activation shortcuts. They improve WP09 correspondence without closing it: the current PR still requires its own exact-head package/cold-start proof and delivered normal resident/use chain. WP08 activation compatibility, WP10 mutable-component profile and WP11/12 qualification/claims remain separately unresolved. This audit executed none of the source's tests, examples, providers or module paths.
