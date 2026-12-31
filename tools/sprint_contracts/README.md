# Retired historical Sprint aggregate

ADL #1352 retires the historical Sprint installer/conductor aggregate, its Python
correspondence adapter, and its dependent ADL callers by explicit owner decision.
It does not port the aggregate or establish complete owner-bundle equivalence.

`owner_inputs.json` is retained byte-for-byte as historical evidence: 43 resources
and the 20-script composition. The original 421 assertion-bearing expressions
are not independent tests or a full original-suite pass. Existing component
proofs keep their original scope; none is relabeled as installed acceptance.

Exact revisions, Git blobs, modes, lengths and SHA-256 hashes for removed sources
are in [the retirement registry](../../docs/language-cleanup/current-retirements.json).
No current validation lane invokes this aggregate. Removed/unknown executable
paths continue to require escalation. The new language guard is transferred to
ADL #1455 and is not delivered here.

Supported owner tooling and any unfinished caller ports require separate native
qualification in their owning repository. No interpreter-free delivery, complete
platform proof, product qualification or launch is claimed by this retirement.
