# 1312 / 1313 — final engineering closeout approval packet

## Authorized preparation and stop boundary

Daniel authorizes an undeployed ADL engineering milestone, like v0.93.1. This packet does not authorize the actual tag, release, issue closures or milestone closure. Exact future tag target, release text and asset hashes are retained in the private approval packet and will be presented together. No deployed or qualified CodeFriend product is claimed.

## Proposed ordered execution after the single approval

1. Re-observe exact reviewed candidate, base, required checks, independent review, asset hashes, absence of `v0.93.2` tag/release, issue #1312/#1313 and milestone 5 OPEN, and CodeFriend #92 OPEN. Changed identities or uncertain effects stop the chain.
2. Publish the prepared closing PR for #1312 if not already published; obtain actual green required CI and fresh exact-head/base review. Do not merge it yet. A missing or failing required check blocks release.
3. Create `v0.93.2` at the explicitly approved reviewed record commit, then verify the remote tag resolves to that exact commit. This release-record commit can precede its later merge into main; no unapproved merge commit is substituted as tag target.
4. Publish the approved engineering release text and exact hashed public evidence assets; observe the resulting tag, body and complete asset set. Preserve UNKNOWN effects; never blindly repeat a write.
5. Merge the independently reviewed #1312 closing PR only with required checks green and matching approved head/base. Its `Closes #1312` relation closes **#1312 first**. Native finish reconciles the actual result. This ordering prevents closure before release publication succeeds.
6. Append the explicit scope/disposition record to **#1313**, retain the original product checklist, mark delivered ADL #1303–1312 children complete only after authenticated closure observations, and keep [codefriend-archive#92](https://github.com/agent-logic/codefriend-archive/issues/92) unchecked. Close **#1313 second, as not planned / superseded**, because the original all-product-outcomes umbrella was not delivered. Reconcile its native terminal disposition as `superseded`; no implementation completion is inferred.
7. Amend milestone 5's description to the engineering-only undeployed scope and Daniel-owned deferrals, then close **milestone v0.93.2 third** after its issue list is empty. Verify CodeFriend #92 remains OPEN. Finish safe local cleanup separately.

## Exact proposed #1313 disposition text

> Daniel approved closing v0.93.2 as an undeployed ADL engineering milestone. ADL engineering tail #1303–1312 is the accepted closeout scope after the final ceremony is actually delivered. This original product-launch umbrella is superseded, not passed as originally written. [CodeFriend archive #92 — Deploy and launch the qualified CodeFriend service](https://github.com/agent-logic/codefriend-archive/issues/92) was not launched or qualified and remains OPEN; its checkbox stays unchecked. The original [archive #92](https://github.com/agent-logic/codefriend-archive/issues/92), [archive #172](https://github.com/agent-logic/codefriend-archive/issues/172) and [archive #291](https://github.com/agent-logic/codefriend-archive/issues/291) retain their acceptance criteria. The replacement formerly named codefriend-lite is now `agent-logic/codefriend`; current `codefriend#92` is unrelated. CodeFriend successor mapping, external review (reconsider in v0.93.3), and ADR revisits are deferred to Daniel, not passed. Internal review does not replace external review. No product deployment or launch is authorized or established by closing this umbrella.

## Unmet requirements and their disposition

| Requirement | Current truth | Treatment |
| --- | --- | --- |
| Tag, published release, permanent assets, #1312/#1313/milestone closure | Not executed during preparation | Await one explicit operator approval, then perform and verify in order. |
| Final record commit's remote required CI and fresh merge basis | Not established by local proof | Must pass before tag/release/merge; retain actual execution evidence. |
| #1312 original qualified-product lockset and current installed scenario acceptance | Not satisfied for CodeFriend | Excluded by Daniel's engineering-only scope amendment; original product criteria retained, not passed. |
| #1313 original all-eleven-outcomes acceptance, including CodeFriend #92 launch | Not satisfied | Supersede umbrella, with #92 unchecked and OPEN; do not close as completed product work. |
| External review | Not performed/passed | Deferred to Daniel; reconsider v0.93.3; internal review is not a replacement. |
| CodeFriend successor mapping | Not accepted | Deferred to Daniel; original #92/#172/#291 criteria remain binding inputs. |
| ADR revisits | Not completed by this closeout | Deferred to Daniel; Proposed remains Proposed. |
| Revalidation of #1309–1311 as current future-plan acceptance after #1450/#1452 | Not established; their current-input freshness checks fail on five changed inputs | Retain original failures and immutable records. Verify the accepted historical snapshots only; do not label the later plans reviewed by #1311. Current successor planning remains separate owner work, outside this engineering release. |

The accepted engineering predecessor records are [1303](QUALITY_GATE_v0.93.2.md), [1305](PUBLICATION_FINALIZATION_1305.md), [1308](FINDINGS_AND_CARRYOVER_1308.md), [1309](REPOSITORY_HANDOFF_1309.md), [1310](PLANNING_REPLACEMENT_PROPOSAL_1310.md), and [1311](PLANNING_REVIEW_1311.md). This packet does not change their historical truth.

Repository identity correction: historical CodeFriend product URLs in the proposed #1313 record resolve to `agent-logic/codefriend-archive`. Preserve the original acceptance prose, correct its legacy product URLs in the proposed body, and append an explicit correction/disposition note. The [17-link resolution record](evidence/1312-codefriend-link-resolution.json) also verifies the three original carryover body hashes. Do not rewrite immutable historical JSON or substitute an unrelated current-product issue.
