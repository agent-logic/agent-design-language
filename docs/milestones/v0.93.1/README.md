# v0.93.1 — CodeFriend Beta 1 launch

> **Published milestone checkpoint — 2026-12-11:** [v0.93.1 release record](https://github.com/agent-logic/agent-design-language/releases/tag/v0.93.1)
> is published and the milestone is closed. Acceptance is **ready to deploy, undeployed**;
> no binary/registry release or live Beta 1 launch is claimed. The original
> planning/candidate text below remains historical. [Exact source and acceptance](../../releases/milestones/v0.93.1.md).

> Historical index: the original milestone text below retains its source-time
> scope and status. Relocated links now lead to verified archive lookup, with
> original paths retained in link titles; they do not imply current commands or
> newly accepted outcomes. See [archive access and restoration](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/").


## Metadata

Planning template family 1.1.0; authoring issue #922. The original Sprint 1 preparation baseline below is historical. See the dated status update for current tail work; release is not authorized by this page.

## Status

The original Sprint 1 preparation state is retained below for planning traceability. The current tail status and evidence limits are in the dated update at the end of this page.

## How To Use

Start with the decisions and sprint plan. The machine-readable execution plan owns task dependencies; this package describes the corresponding outcomes and proof.

## Purpose

Complete the repository split, deliver all CodeFriend templates, and launch a qualified CodeFriend Beta 1.

## Milestone Role

This launch milestone replaces the launch portion of the original 83-candidate v0.93 package. Remaining platform work moves to v0.93.2; moving scope is not deleting work.

## Dependency Boundary

Accepted v0.92.2 closeout may include the explicit #915 deferral. RD-11 must accept repository portability before feature execution. Beta 1 consumes a pinned, compatible, qualified existing Runtime. Runtime v4 is a v0.93.2 result, not a launch prerequisite. Demonstrated launch-blocking Runtime defects require bounded fixes and qualification.

## Scope Summary

43 core candidates: 14 opening/split, 7 CodeFriend, 10 template, 2 integration/qualification, and 10 release-tail results. All supported template families and the full 4+1 architecture package remain included.

## Milestone-Specific Extensions

Existing #1148 (citation-grounded correctness) and #1149 (uncertain second-run recovery) are additional launch prerequisites. CF-05 reuses existing #1150 for independent qualification after scope alignment; do not seed a duplicate CF-05 issue. The 43 core work packages plus #1148/#1149 and operator-routed #875/#1145 map to 47 planned identities. Fourteen Sprint 1 core issues and CF-05 #1150 already exist; at most 28 core issues remain to create after split acceptance. The Sprint 1 umbrella and separately scoped supporting issues are outside this denominator. Preserve their identities and original #915 failures; do not create duplicate tasks or replay an uncertain request to manufacture a result.

## Source Map

The [original v0.93 package](../v0.93/README.md) retains historical planning context. The [v0.92.2 handoff](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.92.2/NEXT_MILESTONE_HANDOFF_v0.92.2.md") supplies accepted evidence and explicit limitations. The latest operator scope decision overrides the old blanket Runtime v4 launch dependency.

## Document Map

- [VISION_v0.93.1.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/VISION_v0.93.1.md")
- [DESIGN_v0.93.1.md](DESIGN_v0.93.1.md)
- [DECISIONS_v0.93.1.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/DECISIONS_v0.93.1.md")
- [WBS_v0.93.1.md](WBS_v0.93.1.md)
- [SPRINT_v0.93.1.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/SPRINT_v0.93.1.md")
- [REPOSITORY_MIGRATION_v0.93.1.md](REPOSITORY_MIGRATION_v0.93.1.md)
- [DEMO_MATRIX_v0.93.1.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/DEMO_MATRIX_v0.93.1.md")
- [MILESTONE_CHECKLIST_v0.93.1.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/MILESTONE_CHECKLIST_v0.93.1.md")
- [RELEASE_PLAN_v0.93.1.md](RELEASE_PLAN_v0.93.1.md)
- [RELEASE_NOTES_v0.93.1.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/RELEASE_NOTES_v0.93.1.md")
- [QUALITY_GATE_v0.93.1.md](QUALITY_GATE_v0.93.1.md)
- [FEATURE_PROOF_COVERAGE_v0.93.1.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/FEATURE_PROOF_COVERAGE_v0.93.1.md")
- [WP_EXECUTION_READINESS_v0.93.1.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/WP_EXECUTION_READINESS_v0.93.1.md")
- [ADR_PLAN_v0.93.1.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/ADR_PLAN_v0.93.1.md")
- [NEXT_MILESTONE_HANDOFF_v0.93.1.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/NEXT_MILESTONE_HANDOFF_v0.93.1.md")
- [features/README.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/features/README.md")
- [TAIL02_DOCUMENTATION_HANDOFF_1234.md](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/TAIL02_DOCUMENTATION_HANDOFF_1234.md")

## Execution Model

Four proposed sprints: split; product and templates; independent qualification and launch; evidence acceptance and full release tail. Same-sprint dependencies remain ordered. No calendar duration is promised.

## Demo and Validation Surface

Installed hosted website, local-agent website and CLI journeys; ADL self-review, external repository and PR review; complete artifact catalog; real recovery and privacy checks.

## Success Criteria

A permitted external tester completes an evidence-grounded review and obtains readable branded output using the exact accepted deployment, with explicit limits and tested recovery.

## Exit Criteria

All admitted launch requirements have accepted evidence; actual launch authorization and live verification are retained; the full release tail and successor handoff are accepted.

## Sprint 1 preparation amendment — 2026-09-25

See [operator amendment](OPERATOR_AMENDMENT_2026-09-25.md) for the verified issue map, routing and historical-evidence boundary. RD-01 depends on acceptance of WP-01's opening/preparation checkpoint, not closure of #1178. WP-01 stays open through later-wave creation. RD-03 and RD-04 both depend on RD-13 and converge at RD-05; serial scheduling does not add an RD-03 → RD-04 dependency.

Sprint 1 closeout requires RD-11 acceptance and every Sprint 1 result accepted or explicitly deferred, recording issue/PR, source and artifact versions, actual proof, original review findings and dispositions, failures/unknowns, residual owner and cleanup status. Record WP-01's later-wave duty as an open milestone obligation. Cleanup remains separately owned. The ten-step milestone tail remains planned only; no tail or later-sprint issues are created by this amendment.

## Sprint 4 documentation checkpoint — 2026-10-13

The operator authorized Sprint 4 preparation while #1223 was open. #1223 has since closed through [merged PR #1273](https://github.com/agent-logic/agent-design-language/pull/1273) at `791e44216659a14eeb95c8a05f79e965709b3421`; this source-retirement result does not itself select the final seven-role release lockset. The reviewed #1232 current-state matrix still records qualified CodeFriend/website evidence and a `NOT_READY_FOR_FINAL_RELEASE_ACCEPTANCE` decision pending its own reconciliation. [TAIL-02/#1234 documentation handoff](../../archives/HISTORICAL_FILES_1395.md#find-and-restore-a-historical-path "Archived: docs/milestones/v0.93.1/TAIL02_DOCUMENTATION_HANDOFF_1234.md") identifies current claims, source/artifact versions, adverse evidence, disclosure boundaries and unresolved owner inputs. ADL #1269 owns the multi-repository README update and CodeFriend #101 closed after the merged document-readability correction; final artifact correspondence remains open. TAIL-03 must still freeze the exact publication candidate before final internal/external review. No final release, live launch, or external review is approved by this checkpoint.
