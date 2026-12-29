# Native bounded analysis contracts (#1352)

## Retained D11 outcome check

The `signed-remote-steps` native command replaces the inline Python outcome
inspection in `demo_d11_signed_remote.sh`. It requires both `remote.mid` and
`local.last` to have status `success`, preserves the original last-row-wins
behavior for duplicate step identities, and refuses missing or malformed inputs.
Successful inspection produces no output; failures are reported on stderr.
Focused JSON fixtures establish this inspection contract only. The demo remains
historical: this port does not restore its unavailable Runtime interfaces or
claim an actual signed remote run or full #1352 acceptance.

## Local Nessus portable metadata

The portable controller uses native `nessus-lane-data write-portable-artifact`
and `write-portable-execution` in place of its two local Python blocks. These
commands encode local summary/result data; they do not submit, cancel, resume or
qualify a remote job. Outcome precedence, cleanup-complete gating, disabled
fallback and the distinction between SSH and fixture metadata are retained.
The serialized `live` label alone does not prove a live executor ran.

The controller owns the artifact workspace exclusively. Its root is resolved to
a canonical, current-user-owned private directory and locked against cooperating
metadata writers. Hostile writers with the same UID are outside this local-file
contract. Artifact paths reject traversal and links; outputs are create-only
0600 files. As before, only the first requested path receives summary bytes,
while parent directories are created for every declared path. Existing outputs
are now refused rather than overwritten. Invalid existing log archives are now
refused rather than silently excluded from inspection. These are deliberate
fail-closed differences, not claims of correspondence for malformed inputs.

Archive inspection extracts no members. It bounds both the compressed input and
the entire decompressed stream to 64 MiB, including headers and skipped entries,
and inspects at most 100,000 members. Sensitive-text checks share the retained
Python-compatible Unicode boundary rules with the native redactor; an incomplete
private-key BEGIN marker still prevents a redaction-pass claim.

Focused local fixtures cover outcomes, retained cleanup uncertainty, credential
redaction, archive limits and private output ownership. A fake-transport test
executes the actual portable controller with interpreter tripwires and captures
the remote script without executing it. The remote pre-toolchain Python callers
remain unresolved; none of this establishes remote or full-platform acceptance.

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

## Validation selector

The native `validation-selector`, exposed by `adl/tools/select_validation_lanes.sh`,
preserves public manifest selection and deferred
obligations; a selected plan is not validation proof. Execution requires `--run`
and uses `/bin/sh`, with command output kept separate from JSON plan output.

Truthy malformed `path_selectors` are errors rather than a request to fall back
to hints. Character classes containing `&&`, `~~`, `--` or `||` are explicitly
refused before selection because Rust regex set syntax differs from Python
fnmatch syntax. This is a restricted supported pattern subset, not a claim of
full fnmatch parity. Manifest, Git-reference and CLI usage refusals exit 2.

## Durable-history audit

`durable-history-parent [--root REPOSITORY]` audits the retained #276–#278
terminal-cache ancestry and the historical integration fixture markers. Its JSON
retains the historical-only proof boundary. It does not execute Runtime tests or
establish lifecycle authority. Digests require exactly 64 ASCII hexadecimal
characters, an explicit fail-closed narrowing of Python's permissive integer
parser. Failed audits return JSON with exit 1; CLI usage errors exit 2.

## Retained Gateway proof audit

`csm-gateway-proof SUMMARY.json` checks the retained #5039 summary and sibling
redacted payload without contacting AWS. Required routes, probes, governance,
authorization outcomes, observability and loopback policy remain checked. Counts
require positive JSON integers and membership fields require arrays; implicit
Python integer coercion and substring membership are refused. Payload bytes must
be valid UTF-8, and account hashes composed entirely of numeric Unicode
characters are rejected. These are explicit fail-closed input restrictions.
Passing this audit does not establish current deployment or Runtime acceptance.

## Active command reference scanner

`adl/tools/generate_active_command_reference_scan.sh` retains the reference
families and active/historical/unknown classification rules as declarative data.
The native matcher uses a non-backtracking regex engine and explicit guards for
the fixed boundary vocabulary. This removes the observed backtracking-limit
failure; it is not a whole-scanner runtime complexity claim. Explicit symlinked
include roots refuse instead of being silently omitted. Descendant directory
links retain the non-recursive behavior of the former scanner.

`--check` reports blockers without writing the generated report. `--report-out`
selects an alternate generated-report path. Historical references remain visible
as evidence and are never executed or reclassified as current workflow authority.

## Retained demo-proof coverage

`adl/tools/validate_v092_demo_proof_coverage.sh` checks the historical #308
tables, predecessor metadata and retained artifact references. It does not run
the commands written in those historical tables. Universal newlines are
normalized before predecessor section boundaries are checked. Parent-directory
artifact paths are explicitly refused rather than accepted as retained evidence.

The test entry point runs isolated metadata regressions and then audits the real
retained packet. Missing real evidence remains a failing gate; synthetic fixture
success cannot substitute for that packet or establish current qualification.

## Retained first-proof demo

`adl/tools/demo_v0913_first_proof_demo.sh` and
`adl/tools/validate_first_proof_demo_packet.sh` reproduce and audit the retained
WP-09 packet. The historical generator command inside its metadata remains
unchanged text; it is never executed. Explicit JSON field-order data preserves
the historical output bytes without changing global JSON serialization behavior.

Inputs require RFC3339 timestamps with explicit offsets, string identities and
references, integer issue/PR numbers, ordered work-package timestamps and a
positive sequential measurement. Naive local timestamps and invalid windows
refuse. Elapsed bounds use parsed instants, correcting lexical ordering that
could incorrectly classify a mixed-offset 26-hour wave as a five-minute success.
The unchanged tracked UTC snapshot reproduces byte for byte. This is retained
history reproduction, not new lifecycle, Runtime or five-minute acceptance.

## Retained Runtime qualification audit

`adl/tools/validate_v0922_runtime_qualification.sh` retains the five-criterion
denominator, compiled producer/review/archive pins, protected evidence checks,
scenario cross-links and partial-failure row accounting. It reads allowlisted
archive members in memory and never extracts or executes them. Parent-directory
evidence paths, duplicate wanted paths and duplicate regular-file archive members
explicitly refuse. Selected symbolic links cannot substitute for regular files.

The CLI always uses compiled production pins. Synthetic fixture pins are used
only by isolated library tests and cannot establish actual owner evidence or
release authority. Missing real manifests/evidence remain blocked; the public
synthetic fixture README identifies the original test constructor and scope.

## Revision validation inventory

`adl/tools/revision_validation_inventory.sh` retains collect/verify/compare
operations, the configuration-free default-feature Rust 1.92.0 profile,
immutable Git identity and transcript-derived counts. Collection freezes source
permissions before commands, validates actual and forward-composed symlink
targets, verifies Git blobs before and after measurement, and retains partial
logs on failure. Only libtest/rustdoc listing is requested; test bodies are not
run. Recorded local measurements do not establish authenticated execution,
behavioral reduction, Runtime qualification or release authority.

New collections identify the native collector source hash. Verification also
recognizes the exact legacy collector SHA256
`450debce0d1b24ee75a99e81378fbe5b91f823544b00e2dc0c8b25cee9b12ca7`
used by both retained #899 inventories. Their bytes and collector identity remain
historical; native verification does not relabel them as new measurements.
Transcript aliases outside the inventory directory refuse. Stream ingestion
retains universal-newline normalization, and negative job counts refuse.

## Public validation inventory

`adl/tools/validation_inventory.sh` retains sorted surface/category/owner metadata,
feature inventory, lexical marker counts, unknown and partial classifications,
and JSON/Markdown output. Five focused native groups include Python whitespace
and word-boundary semantics, greedy fence fallback, ownership priority and
NUL-framed Git paths. Current-tree JSON and Markdown match the original bytes
before retirement. Lexical counts are not executed test cases.

`test_public_validation_inventory.sh` checks this public contract. The distinct
retired Runtime inventory test remains an unavailable tombstone; nonempty private
slow-proof-family configuration still refuses after #1223. External source aliases
refuse, and glob patterns retain the native selector supported-subset boundary.

## Public validation manager

`adl/tools/validation_manager.sh` retains public profile planning, behavior/DAG
metadata, guardrail escalation, platform advice, explicit Nessus selection and
local action logs. Twelve synthetic original snapshots cover profiles and every
platform choice; twelve actual CLI scenarios match original JSON/text bytes.
Five focused native groups pass under interpreter denial. Non-local platform
routing refuses execution; advice and executable availability grant no launch
authority. Native logs identify their collector instead of a Python version.
Malformed guardrail containers/collections explicitly refuse, and empty runs
write a zero-packet manifest. Boolean flags reject attached values.

The old `test_validation_manager.sh` currently fails immediately because its
`docs_diff_check` expectation predates the public `public_docs` default. That
full suite and the separate remote-consumer shell suite are not claimed passed;
their inline-interpreter migration and supported-platform proof remain pending.
Retired private selector topology is not restored by this public port.

## Skill frontmatter syntax and safety

`adl/tools/validate_skill_frontmatter.sh` uses the native YAML event parser.
Raw duplicate scalar keys refuse at every mapping, including nested mappings.
Aliases and custom/class tags refuse; quoted text, comments and block scalars
remain inert. Thirty-five original Ruby pass/fail cases match; three focused
native groups pass under interpreter denial. The tracked pr-run skill passes
both validators. This checks metadata only and never executes skill content.

Native validation bounds the complete file to 1 MiB and nesting to 128 before
recursive parsing. Tag directives and unquoted date/symbol-like scalar forms
conservatively refuse; quote intended strings. Explicit float tags support
decimal/exponent and YAML dot infinity/NaN forms; unsupported exotic numeric
forms refuse. Duplicate keys inside complex mapping keys are also checked.
These stricter boundaries are not a claim of complete Psych language parity.

## Rust module size report

`adl/tools/report_large_rust_modules.sh` retains universal-newline line counts,
threshold classification, lexical-path deduplication, sorting and table/TSV
formatting, including a file named `.rs`. Six original/native scenarios match
bytes; three focused native groups pass under interpreter denial. This report
is a review aid, not a build/test or CI size gate. Explicit scan-root directory
aliases work; descendant directory aliases are not traversed, external source
file aliases and I/O failures refuse, and thresholds use signed 64-bit integers.

## Retained manuscript workflow review packet

`adl/tools/demo_v0891_arxiv_manuscript_workflow.sh` reproduces the fixed D9
packet from 15 readable JSON/Markdown resources. All output bytes and messages
match the original generator, allowing only the caller-selected output path in
the status message. Per-resource hashes are retained in transition custody.
The packet remains `proving_packet_only`, writer-not-runnable and not-submitted.
It neither drafts papers nor executes a writer skill or submits to arXiv.

Four native groups retain the original role/title/claim/review/source-presence,
privacy and output-refusal assertions and pass under interpreter denial. The
native audit additionally requires exact packet bytes and repository-contained
source references; changed resources, missing references and external aliases
refuse. Existing output files/directories and dangling aliases are preserved.

## Local host-status JSON

`adl/tools/polis_status_for_ssm.sh` retains its local shell host/OS/Git and
agent-file detection and uses the native encoder for exactly eight exported
fields, schema and current UTC. Field order, Python ASCII/Unicode/DEL escaping
and exact `true` boolean semantics are retained. Actual output matches bytes
with only the generated timestamp normalized. Non-UTF8 metadata refuses. The
helper performs no SSM or AWS operation; two status and six shared first-proof
encoder groups pass. The source entry point uses the public Rust toolchain.

## Final merge-gate JSON handling

`adl/tools/ensure_final_merge_gate.sh` retains credential resolution and curl
transport while native helpers read responses, select exact branch rulesets,
construct payloads and render compliance reports. 31 offline original/native
comparisons preserve report bytes/status and payload JSON values; payload
object key order may sort. Existing unrelated rules, integration IDs, branch
conditions and bypass actors remain intact. Malformed rule/check collection
members refuse before emission; self links with CR/LF refuse.

The unchanged fake-curl/fake-token integration suite and five native groups
pass under interpreter denial. These tests make no live GitHub connection and
change no repository settings. The port grants no new apply/rollback authority.

## Retained card-prompt absence and registry guards

`adl/tools/test_card_prompt.sh` reuses the existing native active-registry
validator for its former inline assertions. Both sunset-wrapper/editor absence
guards and historical non-equivalence wording remain intact. Shell stdout is
unchanged; the shell check and three existing native schema groups pass under
interpreter denial. Public schema consistency does not establish native edit,
validation, lifecycle equivalence or private owner qualification.

## Module navigability report

`adl/tools/report_module_navigability.sh` retains total file/line counts,
directory clusters, hotspot ordering and table/TSV output. Six original/native
scenarios match bytes. Python positive, zero and negative top-slice semantics,
hidden `.rs` files and Unicode widths are retained. Three native navigability
groups preserve every original actual-source assertion; the shared collector
three groups also pass under interpreter denial. Native alias/I/O refusal and
signed 64-bit numeric bounds apply. These signals do not decide refactor safety.

## Quality walkthrough failure propagation

`adl/tools/demo_v0913_quality_gate.sh` uses native failure-status handling.
Twelve original/native comparisons retain sorted diagnostics, inspect-only
behavior and exit propagation. Four native groups pass under interpreter denial;
the filtered generator success fixture uses explicit synthetic validators and
does not qualify the retained historical source packet. Actual doc-only forced
failure, inspect-only FAIL retention, relative logs and README boundaries remain
covered. Absence of a FAIL row is not qualification of a missing check.

The actual four-check gate still exits1 on the existing Card Lifecycle
Integration route mismatch. `test_demo_v0913_quality_gate.sh` runs native groups,
then that unchanged real gate; failures propagate and retain their manifest and
logs. The accepted historical-refusal test and packet bytes remain unchanged.
No historical route or lifecycle qualification is inferred from synthetic proof.

## Local sprint-console and game asset previews

The two v0.91.3 demo launchers retain their advertised URLs, print-path/print-url
shortcuts and six HTML/CSS/JavaScript assets. Their native server binds only
127.0.0.1 and serves those six public assets; it does not expose a repository
directory listing or arbitrary files. This deliberately replaces the general
Python HTTP server with the documented local demo surface.

Five native groups pass under interpreter denial, covering exact asset bytes,
GET/HEAD/query behavior, redirect, aliases/private paths/methods/header limits and
slow input. Headers have an absolute two-second deadline, response writes have
a separate absolute two-second deadline, and connection draining has 50 ms and
64 KiB limits. Headers are limited to16 KiB, asset bytes to8 MiB and active
workers to16. I/O remains ordinary local filesystem I/O, not a real-time claim.

Both actual launchers started under the denial policy on owned ephemeral ports,
served their three assets byte for byte, then their owned processes were reaped
after intentional termination. No browser, model or provider was run. This is
local component proof and does not establish other supported-platform acceptance.

The retained PVF CI/release policy fixture validates its three reports through
`pvf-data policy-reports DOCS RUNTIME RELEASE`. All fifteen aggregate/lane status
assertions and shell status/stdout guards remain. Original/native fixture output
is byte-identical; native execution passes under interpreter denial. Fifteen
individual field corruptions and four malformed report shapes refuse. This is
synthetic policy-fixture proof, not native lifecycle or release qualification.

`nessus-lane-data selected PROFILE` and `rewrite COMMAND CHANGED_FILES` replace
the Nessus lane wrapper's two inline Python metadata helpers. Thirty-four original
and native cases match stdout and pass/refusal behavior, including repeated and
quoted paths, Unicode, binary bytes and empty files. Nonstring command values and
malformed lane arrays conservatively refuse. Three native groups and actual
wrapper planning pass under interpreter denial. These helpers only construct
metadata; no remote execution occurred. The historical fake-remote integration
suite still has Python obligations and is not claimed as passing here.

`worktree-issue-states` replaces the worktree cleanup utility's inline JSON
parser. Greedy array extraction, record order and case-normalized states remain;
nonpositive or noninteger identities conservatively supply no state. Cleanup
policy is unchanged. Two native groups and the original temporary-repository
cleanup assertions pass under interpreter denial. The exact-source original
regression also passes. Tests touch only their own temporary repositories; this
is not authorization or evidence of actual project worktree cleanup.

The copied-crate cleanup regression uses its own absolute build target and the
supported dependency-only warmup route. Sharing the caller's workspace target
had left a helper embedding the deleted fixture checkout path; the first later
public CLI gate therefore failed after its Rust tests. That failure is retained,
not counted as a pass. Isolated-target and relative-target denial regressions now
pass, and the canonical dispatch fixture passes after them. Actual cleanup policy
remains unchanged; a complete public gate rerun is separate evidence.

Qualification's shared native guard is a repository-local Rust dependency; the
five published library package dependency graphs are unchanged. Existing lockfile
versions are preserved. Cache warming excludes every source-less lockfile entry,
including nonworkspace local path dependencies, so copied checkouts cannot share
mutable helper/guard outputs. Eleven cache groups include this boundary. The
isolated worktree fixture carries both native source crates and keeps its own
build target. Six helper Clippy cleanups preserve field and result semantics.
