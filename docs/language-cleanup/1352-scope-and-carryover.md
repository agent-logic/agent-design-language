# ADL #1352: bounded engineering delivery and carryover

The owner approved splitting #1352 into finished native conversions and explicit
retirements, with every unmet whole-delivery criterion carried to
[ADL #1455](https://github.com/agent-logic/agent-design-language/issues/1455).
This changes only #1352, not the rest of v0.93.3.

#1352 remains on its existing v3 lifecycle. #1455 is a new v0.93.3 issue using
`tools/csdlc` (v4), not another v3 preparation. Creating it does not accept its
criteria or start its implementation.

## Included in #1352

Completed native utility, schema-distribution, inventory/validation-manager,
metadata/diagram/audit/scaffold and Nessus consumer conversions retain their
actual focused evidence and behavior/refusal contracts. Explicit historical
retirements, including the eight-source Sprint installer/conductor aggregate
and ADL callers, retain exact Git custody in
[current-retirements.json](current-retirements.json).

Every included conversion still needs focused proving tests and independent
exact-head review. Unproved conversions and unfinished caller ports belong to
#1455. Historical assertions and proofs are never promoted to new acceptance.

Both superseded Cargo classifier drafts were preserved outside the candidate
with independently verified file hashes. The archived manifest-based draft is
commit `4285e51abb77ed363ec720ecae7702830cde8f94`; its changes are reversed,
without rewriting history. The private archive manifest SHA-256 is
`6200bfd7bc8cdf2508489039c8af3cc0c264081e55cd938d723bf70ed225fc02`.
The metadata-subprocess prototype is retained in the same custody. Neither is
claimed as delivered or qualified.

## Unmet work transferred, not waived

#1455 carries all five original acceptance criteria, including every unmet
portion: supported-tree/package Ruby limits; no normal-flow Python prerequisite
and the unchanged zero exception budget; complete recurrence detection without
historical false positives; exact-head supported-platform CLI/CI/package/install
and sandboxed-consumer proof; and final counts, predecessor/disposition/doc
reconciliation plus post-delivery reporting. Whole-tree classification, remaining
guard findings and unfinished caller ports are explicitly included there.
The recorded missing historical podcast document remains a current validation
failure to resolve through exact custody or an approved disposition.

## Delivery boundary

This is scoped engineering work. It does not establish interpreter-free public
delivery, full supported-platform/install qualification, product qualification
or launch. Original adverse reviews, failures and UNKNOWN outcomes remain in
the existing history.

## Guard scope correction and source custody

The owner verified that `origin/main` at
`1078230c615cdd066881eb3fa5633a219724dc1e` does not contain the whole-tree
language guard. #1352 introduced it; it is now moved with its enforcement,
guard-only tests/dependencies and install-verifier hooks to #1455. The guard is
**not delivered by #1352**. This is a scope transfer, not an exception or bypass
of any check on main.

[Exact source custody](1455-guard-custody.json) records Git revision, blob, mode,
length and SHA-256 for the guard and containing integration files at
`ad2fe719f576f5c111139660fe680287c52866e5`. Mixed containing files also include
finished conversions; #1455 must apply the guard-specific delta rather than
blindly replacing those files. The separate classifier-draft custody above is
unchanged.

Every check already on main must remain and pass. The CI workflow is restored
byte-for-byte to main, including its Python-version prerequisite; the original
schema-distribution check remains as its completed native equivalent, and all
original package/CLI/install checks and denominators remain. Independent native
frontmatter and utility conversions, retirements and their tests stay in #1352.
Interpreter-denial sandbox tests remain as scoped component tests, not proof
that all public delivery paths are interpreter-free.

Fresh full proof and independent exact-head review are required before PR
publication. After publication, CI must pass; the owner requires a final diff
summary, review verdict and CI result, and separate approval before merge.
No publication or merge has occurred at the time of this scope update.
