# v0.93.2 unfinished product carryover

This list records obligations, not accepted product behavior. The operator is
replacing CodeFriend with codefriend-lite. The three original issues below remain
open at the authenticated observation time in the evidence ledger. Existing
source/component results are reusable only where their inputs and limits match.
No qualification or launch is claimed; destination issues are not yet created or
assigned by this local draft. Product owner planning must explicitly accept and
map every retained requirement before retiring the originals.

| Original | Destination owner | Disposition |
| --- | --- | --- |
| [CodeFriend #92](https://github.com/agent-logic/codefriend/issues/92) | codefriend-lite; website/infrastructure owners for their surfaces | Scoped live deployment/launch remains unqualified and separately authorized. |
| [CodeFriend #172](https://github.com/agent-logic/codefriend/issues/172) | codefriend-lite qualification; existing Runtime/security/website interfaces | 10K design and measured 100 active accounts/101st refusal; 23 hosted journeys (J11 excluded); independent job/provider caps remain required. |
| [CodeFriend #291](https://github.com/agent-logic/codefriend/issues/291) | codefriend-lite performance and incremental analysis | 900 seconds end-to-end through PDF/archive, complete coverage, unchanged valid-context zero-provider reuse and conservative changed/impacted invalidation remain unproven. |

CodeFriend #128 and #139 were closed as not planned, not passed qualification.
Their integrated qualification requirements continue through #172, including
wrong-artifact and missing-negative-scenario rejection, independent exact-candidate
review and unchanged-evidence reuse. #1302 is likewise closed as not planned.
Closed defect/deployment issues #259/#273 cannot substitute for #92 launch.
Unfinished Runtime/GHB functionality retains its existing owner and the
[ADR revisit register](../../architecture/adr/issue-1429/REVISIT_REGISTER.md).
This list does not resume those programs or move their implementations to ADL.

## Lossless source requirements

The following snapshots preserve each original issue body as observed, removing
only opaque transport-operation comments. The JSON ledger retains SHA-256 hashes
of both the exact observed body and these requirement snapshots. Historical
preparation statements remain attributed history, not a new execution result.

### CodeFriend #92: [v0.93.2 or later] Deploy and launch the qualified CodeFriend service

Source: [https://github.com/agent-logic/codefriend/issues/92](https://github.com/agent-logic/codefriend/issues/92). Destination: `agent-logic/codefriend-lite`, issue mapping pending owner acceptance.

<details>
<summary>Retained original requirements and acceptance</summary>

## Scheduling and origin

Target: **v0.93.2 or later**, as explicitly directed by the operator on 2026-10-04. Do not include this issue in v0.93.1 closeout. No v0.93.2 milestone currently exists in this repository; retain the target here until future milestone planning.

This preserves the original live-launch obligations from CodeFriend #46 and ADL Sprint 3 #1229. v0.93.1 instead delivers qualified, deployable artifacts, the built/tested waiting-list mechanism and deployment readiness, without deployment.

## Required outcome

After explicit authorization of the exact candidate, audience, environment and budget, deploy the approved product/site entry points, enable the approved waiting-list flow, admit authorized testers, verify live end-to-end journeys, and retain exercised rollback or safe-disablement evidence.

## Prerequisites

- Deployment readiness and waiting-list implementation: agent-logic/codefriend#46
- Website handoff: agent-logic/codefriend.ai#21
- Exact accepted product/site lockset: agent-logic/codefriend#45
- Independent installed qualification: agent-logic/agent-design-language#1150
- Refresh any candidate-sensitive qualification affected by changes after v0.93.1; reuse still-valid evidence.

## Preserved launch acceptance

- Obtain a scoped launch decision naming exact artifacts/lockset, invited audience, destination environment/origin and OAuth configuration, provider/model route, call/concurrency/time/spend limits, retention, support contact and responsible operator.
- Publish only those approved artifacts and enable the waiting-list mechanism with its approved configuration, storage, privacy and operational controls.
- Admit only authorized testers; verify live invited login, consent, hosted and paired-local execution as enabled, results, and separate publication-approval behavior.
- Confirm live product identity matches qualified artifacts and record actual scenario counts, installed versions and independent review dispositions.
- Exercise and record rollback or safe disablement. Where no prior accepted beta exists, do not claim restoration to a previous working beta; preserve the unchanged coming-soon fallback and test access withdrawal truthfully.
- Record adverse/unknown outcomes and reconcile uncertain operations before retrying.

## Required negative cases

Missing launch authorization; live product differs from qualified artifact; onboarding fails after publication; rollback or safe disablement cannot restore the intended access state; waiting-list submission/storage fails or discloses private data.

## Authority and cost boundaries

Creating this issue does not authorize deployment, public publication, audience admission, provider calls, AWS changes or spend. Execution requires the later explicit scoped launch decision. Keep preparation/source proof distinct from deployed/live acceptance and preserve exact-candidate evidence. No blanket CI reruns.

## Traceability

Superseded launch gate: https://github.com/agent-logic/codefriend/issues/46
Sprint scope correction: https://github.com/agent-logic/agent-design-language/issues/1229
Original CF-07 specification: ADL docs/milestones/v0.93.1/WP_EXECUTION_SPECIFICATIONS_v0.93.1.yaml and features/CODEFRIEND_LAUNCH_v0.93.1.md. Preserve historical requirements while updating current planning to point here.

</details>

### CodeFriend #172: [Beta 1][CF-G08] Qualify website-only Beta 1 at 100 active accounts

Source: [https://github.com/agent-logic/codefriend/issues/172](https://github.com/agent-logic/codefriend/issues/172). Destination: `agent-logic/codefriend-lite`, issue mapping pending owner acceptance.

<details>
<summary>Retained original requirements and acceptance</summary>

## Parent and planning status

**Scheduling: Sprint 4 under #139, approved by the operator on 2026-10-26. Planning only; unassigned; implementation has not started.**
Part of https://github.com/agent-logic/codefriend/issues/139 — website-only Beta 1 architecture and scale revision, approved 2026-10-26.

Planning only: create the issue and dependency links; do not start implementation, prepare cards, create execution worktrees, assign a worker, invoke providers, provision AWS or deploy.

## Required outcome
Qualify website-only Beta 1 at 100 active accounts.

## Scope and responsibility
CodeFriend139 integration lead with website/infrastructure owners. This coordinating issue lives in CodeFriend; preserve website, Runtime, security and infrastructure repository ownership. Plan any owner-specific implementation issues before cross-repository changes. Responsibility is not an assignment.

Journey coverage: All hosted journeys; J11 explicitly excluded from architecture review #160.

## Acceptance criteria
Extend #139 or create a bounded load-proof child, not a duplicate qualification wave. Synthetic 10K-account data/access boundary checks; measured 100-concurrently-active-account journey mix and rejection of 101st; independent worker/provider limits; queue latency/load/recovery/Spot/DLQ, account isolation, deletion, support and rollback/disablement. Define measurable latency and job-cap targets before execution. Final exact candidate/site/runtime/template identities; reused evidence justified. No current performance/launch claim from plan.

## Depends on
- https://github.com/agent-logic/codefriend/issues/165
- https://github.com/agent-logic/codefriend/issues/166
- https://github.com/agent-logic/codefriend/issues/167
- https://github.com/agent-logic/codefriend/issues/168
- https://github.com/agent-logic/codefriend/issues/169
- https://github.com/agent-logic/codefriend/issues/170
- https://github.com/agent-logic/codefriend/issues/171
- https://github.com/agent-logic/codefriend/issues/129
- https://github.com/agent-logic/codefriend/issues/161
- https://github.com/agent-logic/codefriend/issues/162

This is a qualification child of #139. #139 waits for this outcome; this child does not depend on #139 being complete. Reuse the independent acceptance already absorbed from #128; no duplicate post-merge qualification wave.

## Downstream
- This outcome is required by #139; the integrated qualification child additionally depends on implementation gaps CF-G01 through CF-G07.
- #92 remains the separate scoped deployment/launch gate.

## Validation plan
Before execution, declare the smallest source/contract, installed, adverse and integration checks needed for this outcome. Record actual exact-candidate results and limits; reuse accepted unchanged evidence. Planning creates no passing result or release acceptance. Any live load/provider/cloud execution needs its scoped budget and environment authorization.

## Shared Beta 1 boundaries
Website-only customer journey; design for 10,000 registered accounts; cap the beta at 100 concurrently active accounts. Activity-lease measurement and idle expiry must be specified; sessions/tabs do not multiply accounts. Job/provider concurrency is separately bounded, not 100 concurrent analyses. Small initial workers scale independently. Preserve consent, tenant isolation, uncertain-effect/no-blind-retry behavior, journal identity and exact result/export approval.

Existing public-source, size, retention and bounded-run policies remain in force until explicitly revised. Closed #120/#125/#126 evidence retains its original meaning. Reuse #129 journal template, #130 design assets, #161 Bedrock and #162 secure custody where relevant. #164 remains backlog-only and is not a prerequisite of this issue or Beta 1.



## Owner advice folded into acceptance — 2026-10-26

Keep this Sprint 4 qualification under #139; do not expand Sprint 3 or replace Worker #32/#34 current hosted acceptance work. Reuse valid #125/#126, Security #12/#15, #161/#162 and associated owner proofs only for unchanged inputs/behaviors. Add only new distributed-boundary checks: cross-account references, queued/running revocation, stale-worker completion, duplicate events/provider uncertainty, download expiry, deletion/restore and measured active-account admission. #130 supplies design assets, not qualified production templates: pin actual integrated template versions and validate affected outputs. Implementation children -> #172 -> #139 integration completion -> #92 launch; no extra post-merge qualification wave.

Keep this issue planning-only until explicitly assigned. Do not change current worker assignments or repeat accepted tests. #164 remains backlog-only.


Design input: #130 supplies template assets. Its closure is not a substitute for actual integrated template-version and output validation, nor an independent prerequisite for this qualification issue.



## Terraform deployment requirement — 2026-10-26

Generate and maintain version-controlled Terraform for this issue's AWS resources and use that Terraform to deploy them. A diagram, deployment script or manual console setup alone does not satisfy deployment acceptance. Reuse the owning repository's deployment root and shared resources; if none exists, establish one simple Beta 1 root with small reusable modules where needed. Keep resource ownership and state boundaries explicit; do not create a separate stack or duplicate shared resources for each gap. Existing resources adopted into the deployment must be imported or otherwise explicitly reconciled.

Pin Terraform/provider versions, commit the provider lockfile, keep environment inputs separate from code, and use encrypted remote state with locking and controlled access. Credentials and secret values stay outside committed configuration and plan/log artifacts. Reference versioned application/worker artifacts rather than rebuilding them implicitly during apply. Include outputs needed by dependent services, the small-worker baseline and configurable scaling limits. Use the approved Agent Logic business AWS profile/account.

Before deployment, run `terraform fmt -check` and `terraform validate`, review the target-environment plan, and deploy the reviewed configuration through the declared owner path. Record configuration revision, target environment, plan/apply results and the resource/output identities used by consumer checks. Prove a subsequent plan has no unintended changes and document the bounded update/rollback procedure. This planning update runs no Terraform or AWS operations and does not authorize deployment.

Issue-specific scope: Qualify the actual Terraform-deployed website-only environment. Retain fresh-environment creation and reviewed-update evidence, consumer smoke and post-apply plan results; verify10K-account design and100-active-account admission targets separately from job/provider caps. Reuse unchanged accepted evidence and existing infrastructure; do not launch a second stack solely for this issue.

Existing dependency links and Sprint4 scheduling are unchanged. Keep this issue unassigned and planning-only until implementation is explicitly started. #164 remains backlog-only.



## Sprint 4 performance and quality priority (operator direction)
Optimize for speed and result quality first, then cost. Keep the design simple. Prefer suitable higher-performance AWS Spot workers over slow t3 workers where interruption recovery makes them appropriate; retain a bounded On-Demand fallback for capacity shortages or work that cannot safely tolerate interruption. This is a preference to qualify, not a claim that any particular instance family is already faster or accepted.

Evaluate higher-capability models for analysis and review using representative repository/user journeys. Select by result quality and end-to-end latency first, then cost among options meeting those targets. Record model/version, task routing, latency, quality outcomes and per-run cost; do not silently replace accepted provider or security contracts. Preserve explicit provider/job concurrency and budget limits.

Retain the website-only scope, 10K registered-account design target and 100 concurrently active-account beta cap; these are not 100 concurrent analyses. Keep CF-G01–CF-G08 dependency order and #164 backlog unchanged. This planning update does not provision AWS, invoke paid models, change a running environment or redirect another worker's current work.

Qualification acceptance: record journey-level end-to-end latency and result quality for the proposed worker/model configuration, including Spot interruption/capacity fallback. Report actual worker/provider concurrency, model/version and cost. Agree acceptance targets before any live qualification; this issue does not invent numerical latency or quality thresholds.



## Authorized qualification preparation — 2026-10-27

Direct operator instruction to Worker38 to start the next issue supersedes the historical planning-only/unassigned restriction for CF-G08 preparation. Native-bound branch codex/172-gap-172-planning, initial preparation commit b6159d3. One website-only qualification packet covers23not-run journeys (J11excluded), reusable exact component inputs and an offline descriptive measurement helper. Eight synthetic local tests pass and independent review resolved J20/J21 coverage findings. This is preparation, not measured capacity or integrated acceptance.

Worker35 retains168/website100. Final reviewed/published website/native/runtime/template lockset, installed custody proof and exact component-reuse comparisons remain required. Security17 owner receipts are located and pinned with their reviewed-local-installation and distinctRuntime-candidate limits; no duplicate security demonstrations run. Actual100active/101strefusal, worker/provider caps, latency/quality, Spot/recovery and hosted journeys remain not_run. Live execution still needs explicit agreed targets, environment and spend/time limits after prerequisite delivery. No second stack, provider call, cloud deployment,139completion or92launch is authorized or claimed by this update.

</details>

### CodeFriend #291: Deliver first whole-repository analysis within 15 minutes and incremental source-free reuse

Source: [https://github.com/agent-logic/codefriend/issues/291](https://github.com/agent-logic/codefriend/issues/291). Destination: `agent-logic/codefriend-lite`, issue mapping pending owner acceptance.

<details>
<summary>Retained original requirements and acceptance</summary>

## Acceptance target
First full analysis of the approved public ADL repository (baseline 2,341 discovered files, exact pinned commit) must finish within 900 seconds END TO END, including complete coverage accounting, final human reports, PDF and immutable archive. Subsequent unchanged commits with identical valid context/cache keys must make ZERO provider calls and report “Reports are up to date”; changed commits reanalyze changed and conservatively impacted scope. This target is unproven, not a promise from model switching alone.

## Measured baseline and feasibility
Retained first ten batches assessed 72 files in 70 serial provider calls: 1,971.5s transport-observed elapsed, 1,087,046 input tokens and 120,947 output tokens (zero cached-input tokens). Seven serial calls per batch; docs/diagrams/tests consumed 73% of elapsed time. Linear projection at 7.2 files/batch is ~326 batches/~2,282 calls/~17.9 provider-work hours before finalization. A 180s non-model reserve leaves 720s: preserving that work requires roughly 90 simultaneous average calls, ~190 RPM, ~2.95M input TPM and ~0.33M output TPM. These are estimates, not admitted quotas or a spending authorization. Sol speed and quality are not yet qualified.

## Required bounded native redesign
1. Native owns a resumable bounded parallel stage DAG, durable per-call identity/custody/cancellation and actual provider capacity/backpressure. Preserve exact commit/source consent/UNKNOWN/current authorization and finite resources per worker; no repository-total cap or silent subset. Current single-active custody/7-call Cell budgets are not concurrency-ready.
2. Analyze every eligible source range through bounded evidence packets. Avoid re-generating full docs/diagrams/test suites for every tiny packet. Keep required source-grounded review coverage; aggregate source-free findings/evidence maps, then produce repository-level deliverables once using bounded hierarchical synthesis and honest cross-batch context limitations. New activity/coverage contracts required; no invented global proof.
3. Measure alternatives before selecting batch width/concurrency/model: total calls/tokens, provider rate limits, queue/inference/transport where observable, preparation/checkpoint/archive/PDF wall time, validation failure and quality. Respect existing account/global quotas and held UNKNOWN; no capacity increase, new grants or paid benchmark until separately reviewed.
4. Incremental tree/blob/dependency fingerprints reuse ONLY source-free findings/artifacts under existing retention and account/tenant boundaries. Never retain raw source permanently or reuse customer outputs cross-tenant. Preserve original generated dates and execution provenance on reused reports. Reused work is not invented new analysis.
5. Cache keys include blob/range+path/role, parser/tool/template/prompt contract, exact resolved model+parameters, relevant policy/security/context and explicit dependency inputs. Conservative changed+impacted invalidation must not hash the entire repository context into every file key. Unknown/dynamic dependencies widen affected scope honestly; model/policy/context/version changes invalidate explicitly.
6. Coverage distinguishes reused/new/changed/skipped/failed/unresolved, all discovered content terminal before complete. Unchanged-commit zero-call assertion applies only with valid matching cache/context; expiry or explicit invalidation is reported as such.

## Validation and release gates
Deterministic offline many-file/range/parallel-crash/UNKNOWN/queue/rate-limit/cancellation/coverage/cache-isolation/retention fixtures; unchanged-commit zero-provider and changed+impacted invalidation tests; source-free artifact custody and original timestamps; then ONE separately reviewed paid ADL benchmark with exact source/model/prompt/policy/cost/coverage denominator and 900s final PDF/archive endpoint. No cherry-picked first batch timing. Failure to meet SLA remains explicit.

## Dependencies and boundaries
Native #290 per-parent profile transition and Website agent-logic/codefriend.ai#298 adoption are enablers, not proof of this SLA. Website #296 removes metadata-only queue pacing; it does not remove provider work. This issue initially owns architecture and offline feasibility plan. Do not widen #290 implementation. Preserve the current active parent and all prior UNKNOWN custody. No deployment/provider/policy/capacity actions authorized by creation.

</details>

