# 1308 findings and carryover register

## Scope and outcome

This register reconciles the accepted ADL engineering closeout inputs at
`a1ecacc77a136c4ba2555f05ff5e181f33f85e35`. It records **two historical accepted
review findings and three execution corrections, all resolved**, with no
unresolved blocking accepted engineering review finding in that input scope.
It does not claim that all product work, external review, later tail gates or
release approval are complete. The [structured register](evidence/1308-findings-register.json)
separates those categories and preserves their evidence and owner routes.

The [approved scope amendment](SCOPE_AMENDMENT_v0.93.2.md) governs engineering
closeout. [1306 internal review](INTERNAL_REVIEW_1306.md) found no outstanding
actionable findings; [1307](EXTERNAL_REVIEW_DEFERRAL_1307.md) delivered the explicit
external-review deferral. These accepted inputs do not substitute for 1308's own
exact-head proof, independent review and current CI.

## Resolved accepted findings and corrections

| Identity | Classification | Actual disposition | Accepted source |
| --- | --- | --- | --- |
| R1303-01 | accepted review finding | Source-map identity and retained authenticated PR correspondence were tightened, adverse substitution checks added, and independent review rejoined the original observations. | [PR1438](https://github.com/agent-logic/agent-design-language/pull/1438) |
| R1303-02 | accepted review finding | Complete sidecar criteria and requirement hashes were restored and independently compared with retained originals; this is preservation, not new product acceptance. | [PR1438](https://github.com/agent-logic/agent-design-language/pull/1438) |
| X1303-01 | ci dependency correction | Two exact manifest pins and three coherent locks moved to serde 1.0.230; actual local public validation and all eight hosted jobs passed on the accepted revision. | [PR1438](https://github.com/agent-logic/agent-design-language/pull/1438) |
| X1305-01 | provenance correction | Manifest and text pin producer1b52, tested4750, authenticated parents afc1+1b52 and tree296d equal to accepted1e372; all four retained archive digests were independently verified. | [PR1442](https://github.com/agent-logic/agent-design-language/pull/1442) |
| X1306-01 | preproof validator correction | Original assessment text remained intact; a separate explicit source-mutation Boolean and whitespace-aware boundary check passed six adverse controls, native proof, independent review and CI. These were pre-proof checker assumptions, not product failures or new internal-assessment findings. | [PR1444](https://github.com/agent-logic/agent-design-language/pull/1444) |

Eight retained internal source/comparison judgments and the actual internal
assessment supply the review-evidence denominator. Seven judgments identify
published source/comparison revisions. The earlier prepublication review is
represented by a sanitized checksum/retention summary; its nonpublic revision
metadata remains private. No historical judgment is current 1308 admission. The two historical review findings were closed
before final 1303 acceptance. The three other rows are delivery corrections,
not invented new internal-assessment findings. Their actual validation remains
in the [engineering quality record](QUALITY_GATE_v0.93.2.md),
[publication provenance](PUBLICATION_FINALIZATION_1305.md) and
[internal assessment](evidence/1306-internal-review.json). No broad product rebuild
or unchanged review campaign is repeated by this register.

## Operating history retained, not relabeled

The original 1303 proof/export failure, publication privacy refusal, 1304
review-phase refusal and 1306 Ready timeout remain retained with their original
outcomes. Supported recovery or the correct existing workflow resolved delivery;
they are not rewritten as original PASS results. A fresh read of native issue
records 1303–1307 observed merged phase and no pending operation. Native cleanup's
generated-file limitation was handled with approved hash-verified archival and
non-force Git removal; no tooling fix or native-clean success is claimed.
Earlier setup/test attempts remain in original custody and are not counted as
additional product findings or as successful qualification.

## Product carryover and actual handles

| Existing obligation | Dated observation | Owner route |
| --- | --- | --- |
| [CodeFriend #92](https://github.com/agent-logic/codefriend/issues/92) | Open, carried unqualified | codefriend-lite product owner; destination issue pending |
| [CodeFriend #172](https://github.com/agent-logic/codefriend/issues/172) | Open, carried unqualified | codefriend-lite product owner; destination issue pending |
| [CodeFriend #291](https://github.com/agent-logic/codefriend/issues/291) | Open, carried unqualified | codefriend-lite product owner; destination issue pending |

The authenticated current original bodies match the retained body hashes. Full
original acceptance and negative cases remain in the [lossless carryover](CARRYOVER_v0.93.2.md),
including 100 active accounts and under 900 seconds; nothing is silently waived.
The replacement repository exists, and 18 existing Lite issue bodies were observed,
but no explicit original #92/172/291 reference was found in those issue bodies or
the three original bodies. This limited read is not a global absence proof or
an accepted successor mapping. The original open issues remain exact backlog
handles; destination issue assignment/adoption stays **pending owner acceptance**.
This issue neither creates duplicate product issues nor accepts a simpler
replacement as fulfilling the original criteria. CodeFriend is not qualified
or launched.

## Obligations still pending or deferred

- External review: **deferred**, owner **Daniel**, reconsider in **v0.93.3**.
  Not performed or passed; internal review is not a replacement. Original
  criteria and the operator decision remain in the [1307 record](evidence/1307-external-review-deferral.json).
- Product carryover: original #92/172/291 acceptance stays unqualified; codefriend-lite
  owner planning must decide any successor adoption explicitly.
- ADR revisit: [the owner register](../../architecture/adr/issue-1429/REVISIT_REGISTER.md)
  retains future/unimplemented choices. Covered Proposed decisions remain Proposed.
- Later tail: 1309–1313 retain separate required outcomes or approved dispositions.
  This register does not perform or waive those gates.
- Release assets and ceremony: [1305 manifest](evidence/1305-publication-manifest.json)
  identifies expiring CI evidence, not permanent release distribution. Tags,
  release/assets publication and milestone closure need separate approval.

These are explicit retained obligations, not hidden zero-findings claims or
unfinished engineering review findings relabeled as completed work. The milestone
is not declared ready to close by 1308.

## Validation and boundary

Use focused finding/disposition, original-criteria hash, source-link and privacy
checks, plus the inherited engineering/publication/internal/external-deferral
contracts and diff hygiene. Negative controls must reject a missing finding,
unresolved blocker, ownerless deferral, false passed external review, invented
successor mapping, lost original criteria or private evidence in public records.
Source/fixture proof remains distinct from installed product acceptance.

**Stop before 1312**, tags, releases or milestone closure for operator approval.
The operator has authorized 1309–1311 in order; 1310 only records proposed
replacement of old planning and must not change or close an old issue.
No product implementation, provider/cloud spend, deployment, Runtime restart,
shared executable replacement or new ADR acceptance is authorized here.

## Non-error items deferred to Daniel

These are deferred decisions, not errors to fix or evidence of acceptance:

1. External review: Daniel owns reconsideration in v0.93.3, as already approved.
2. CodeFriend successor mapping: Daniel owns the decision on mapping #92, #172
   and #291 to codefriend-lite; original criteria and component owners remain intact.
3. ADR revisits: Daniel owns scheduling the retained future/unimplemented choices;
   the original decision owners and Proposed statuses remain unchanged.

Release assets and later closeout gates remain required separate work, not
non-error deferrals that waive delivery. No real accepted engineering error is
deferred by this disposition.
