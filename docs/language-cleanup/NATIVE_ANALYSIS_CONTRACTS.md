# Native bounded analysis contracts (#1352)

The `records-hygiene` and `pr-stack` subcommands of
`tools/public_contracts` analyze supplied records and packets. They do not edit
cards, bind issues, query GitHub, rebase branches, merge, or grant execution
or lifecycle authority. Their validation markers identify the native analysis.
Findings, safe-repair boundaries and explicit planned actions retain their
prior meaning. A clean analysis is not source, CI, installation or release proof.

## Stack packet input safety

The native stack analyzer requires an object packet containing object nodes.
An omitted `nodes` list remains an empty analysis; a non-array list is refused.
Node identities accept integer JSON values and decimal integer strings, or null
for an unnamed node. Boolean and floating-point node identities are refused.
Dependencies must be integer JSON values. Null, boolean, floating-point and
string dependencies are refused rather than coerced or silently omitted from
cycle analysis. Non-null base references must be strings.

These are explicit fail-closed corrections to the former Python helper's
implicit integer conversion and permissive equality behavior. Supported typed
packets preserve topology, missing-node confidence, last-node-wins duplicate
identity graph behavior, base-drift findings and unsafe plan-only actions.
The native implementation must never classify malformed shapes or drop a
coercible self-cycle and report that packet clean.

Both analysis CLIs support help with exit 0, usage errors with exit 2, and
blocked findings with exit 1. `--out` writes the analysis without emitting it
on stdout. Ordinary file/JSON failures remain errors; no partial output is
promoted to success. Final source retirement is recorded separately in
`final-transition.json`; this document does not grant retirement or a Python
exception.
