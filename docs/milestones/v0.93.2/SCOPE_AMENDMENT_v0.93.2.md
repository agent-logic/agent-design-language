# v0.93.2 ADL engineering closeout scope amendment

Operator decision: December 22, 2026; explicitly reconfirmed December 24. This
amendment is recorded locally under [ADL #1303](https://github.com/agent-logic/agent-design-language/issues/1303).
It becomes a repository change only after reviewed delivery. No tracker edit,
release, tag, publication or milestone closure is performed by this document.

## Engineering acceptance

Close v0.93.2 as an ADL engineering milestone: preserve delivered public ADL
language/contracts/CLI and documentation, exact owner evidence, ADR coverage,
review findings and explicit obligation dispositions. Source/component delivery,
installed qualification and launch are distinct. An issue closed as not planned
is a disposition, never passing acceptance.

The [quality gate](QUALITY_GATE_v0.93.2.md) retains all 38 historical package
identities. Its [evidence ledger](evidence/1303-engineering-ledger.json) records
25 retained source/documentation outcomes, 3 carried product gates and 10 pending
tail gates. Related sprint umbrellas and current owner successors are observed
separately rather than counted twice. No blanket product PASS is asserted.

## Original prerequisite reconciliation

Original TAIL-01 depended on CodeFriend #92 launch and C-SDLC #299/#205. The two
C-SDLC issues retain their delivered source evidence. CodeFriend #92 moves to the
[carryover list](CARRYOVER_v0.93.2.md) with its complete original launch acceptance.
Its completion is not a prerequisite for this amended ADL engineering gate.
This change does not claim the original product gate passed or authorize launch.
The remote #1303 body remains historical until an explicitly approved publication
or tracker reconciliation; local native cards record this approved scope.

CodeFriend is being replaced by codefriend-lite. CodeFriend #92, #172 and #291
retain their original requirements and negative cases in the legacy repository
and the lossless carryover snapshots. Destination owner: codefriend-lite product
planning, with Runtime, website, security and infrastructure boundaries retained.
Destination issue numbers and milestones are not assigned by this amendment;
owner acceptance/mapping remains a later handoff task. No copied implementation
or acceptance waiver is inferred from the successor name.

## Remaining gates

1304 documentation review, 1305 publication finalization, 1306 internal review,
1307 external review/disposition, 1308 findings/deferrals, 1309–1311 planning and
planning dispositions, 1312 authorized engineering release/closure, and 1313
umbrella reconciliation remain open. This document does not execute them.
Future milestones are repository-owned; detailed future product planning is
not an additional prerequisite invented for 1303.

The original denominator and opening allocations remain historical. The dated
engineering amendment takes precedence over product-launch wording when judging
ADL engineering closeout. Product qualification and launch retain their original
owner gates, exact candidate and scenario requirements, and separate approval.

## Bounded quality-gate repair — December 24

The operator additionally requested fixing the public ADL validation job's yanked
serde dependency as part of engineering closeout. #1303 includes the two exact
serde pins and three associated lockfiles, existing public language/compiler
checks, and the actual fresh installed-consumer qualification path. This does not
expand into product implementation or change the original CodeFriend carryover
requirements. Fresh proof and independent review must cover the repaired
candidate. Commit authorship uses the authenticated GitHub noreply identity;
original local commits remain preserved. Privacy settings and the shared
installed C-SDLC link are unchanged.
