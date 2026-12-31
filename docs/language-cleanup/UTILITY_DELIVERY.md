# Remaining utility migration (#1351)

Status: **#1351 checkpoint merged; authorized #1352 continuation remains incomplete**.
[PR #1363](https://github.com/agent-logic/agent-design-language/pull/1363)
merged at `2583612b9794de97761a3772b70e515c79271950` and closed #1351.
That checkpoint had 27 tracked Python files, 180 shell scripts, zero Ruby files
and zero tracked `.csdlc` files; those are checkpoint counts, not current totals.
Its accepted disposition explicitly transferred unfinished Python and embedded
interpreter callers to #1352. The continuation is authorized and documented in
[the native analysis contracts](NATIVE_ANALYSIS_CONTRACTS.md) and
[guard boundaries](1455-guard-custody.json).
This is not an interpreter-free acceptance claim. Focused slice checks and
independent reviews are recorded below. The committed source-retirement guard
passed; final exact-head native proof, review and CI remain delivery gates.

## Completed source slice: adapter report consistency

`tools/public_contracts/src/adapter_evidence.rs` replaces the #1275 Python report
checker. Run:

```sh
cargo run --locked --manifest-path tools/public_contracts/Cargo.toml --bin adl-public-contracts -- adapter-evidence
cargo test --locked --manifest-path tools/public_contracts/Cargo.toml --test adapter_evidence
```

This is offline report consistency, not authenticated lifecycle or product
acceptance. The original checker passed before removal. Native tests cover the
current report, truthful incomplete reporting, mismatched identity/package/stage
claims, false aggregate success, missing evidence and duplicate repositories.
Missing identity fields cannot accidentally compare equal. Package-binding
ambiguity is rejected rather than silently overwritten.

`utility-dispositions.json` retains exact Git mode/blob/SHA256 custody for each
completed removal. No source payload is archived or embedded. Original #1275
reports remain unchanged. Remaining utilities, callers, final guard overlays,
independent review and CI are still required for #1352 completion; they were not
accepted as complete by #1351's checkpoint closure.

## Completed source slice: dependency cache warming

The Rust cache helper replaces the implementation and five Python regression
cases. The original tests passed before removal. Ten native tests preserve
artifact selection, multiline workspace manifests, dep-info/build exclusions,
explicit replacement, rollback/restoration, wrapper defaults, JSON/output-file
behavior and the optional cross-device skip. Direct CLI tests run with empty
`PATH` and verify successful JSON, runtime failure exit 2 and setup failure exit 1.
The cross-device case ran on this host using the available second filesystem.

The same-filesystem wrapper and direct dry-run interface remain available at
`adl/tools/rust_validation_warm_cache.sh` and
`adl/tools/warm_rust_dependency_cache.sh`. They invoke Rust through Cargo; the
first use may compile the helper. Warmup remains acceleration, never proof.
Current lane selectors and documentation point to the native implementation.

Safety corrections are explicit: source artifact/profile symlinks and destination
parent escapes are refused, wildcard workspace membership requires explicit
classification, and a failed rollback retains its original backup instead of
silently deleting it. Full TOML parsing replaces the old Python-version fallback.

## Completed source slice: planning draft templates

Native `planning-fill` and `planning-validate` commands replace both Python
helpers, with shell entrypoints preserving their explicit registry/template/
values/input/output options. All 11 active templates produced byte-identical
original/native drafts and passed both structural validators from outside the
repository before source removal. Six native test groups cover scalar/list/object
rendering, sorted missing keys, non-overwrite on unresolved values, explicit
partial drafts, required headings, malformed/inactive/version-mismatched
registries, missing inputs, absolute paths and symlink escapes. CLI tests run
with empty `PATH`. Draft generation and structural success retain their explicit
non-approval/non-lifecycle claim boundaries. Current documentation and registry
callers are switched; historical review assignments remain documentary evidence.

## Completed source slice: supported architecture and showcase demos

Both supported v0.90 demos retain their generators and packet contents, with
native validators behind new shell entrypoints. The architecture packet retains
its structural `proving` label; the showcase remains `non_proving`, with
publication disabled and the original staged quality-evaluator boundary. These
labels do not confer private owner or release acceptance. Current commands and
generated validation instructions now name Rust/shell tooling.

Both original demo suites passed before migration. Four native test groups run
the actual demos with failing Python/Ruby traps and verify packet existence,
manifest identities, ordered sections/evidence, publication and staged-lane
truth, leak refusal, existing-output preservation and dangling-symlink refusal.
No trap was invoked. The complete original required-file/diagram/section lists
remain native constants. Safety checks now reject ambiguous duplicate skill
lanes and single-backslash Windows host paths; leak diagnostics identify the
category without echoing potentially sensitive matched content.

## Completed source slice: prompt schema artifact smoke checks

The native `prompt-schemas` command and shell entrypoint replace the Python smoke
checker and the inline active-registry assertions in the retained validation
wrapper. Both wrappers retain their sunset-source absence guards and explicit
non-lifecycle/non-equivalence claims. The native default checks preserve schema
identity, version, card kind, template path, parser provenance, array shapes and
nonempty headings. `--active-registry` also requires active status, matching
registry versions, exactly six lifecycle cards and existing template/schema files.

The original checker passed all six versions (1.0.0–1.0.5) before removal.
Three native test groups cover those versions, malformed/missing schemas,
identity/shape mutations, invalid options, active-registry mutations and CLI
execution from outside the checkout with empty `PATH`. An independent Node JSON
parser read all 33 tracked schemas successfully; Python readability is no longer
claimed as an executed native check. Current instructions use the JSON artifact
smoke check. Schema artifacts and historical review assignments remain unchanged.

## Completed source slice: source tool registry

The Rust `tool-registry` generator replaces the Python implementation and its
two directory-inventory tests. Before removal, both original tests passed and
the complete original/native rendering matched byte-for-byte after substituting
only the generation-command spelling. Three native groups cover empty nested
directories, populated directory assets, classification precedence, explicit
binary-only inventory, counts, skill ownership notes, stale-output refusal and
historical-file preservation. Strict Clippy and the current CLI owner-guidance
guard passed. Cargo TOML is now parsed structurally; invalid manifests fail.

The live registry is regenerated from current source, including the new shell
entrypoint and deleted Python tests. Prior hand-edited rows are reconciled to the
same generator rules; Rust tests outside `adl/tools` are not mislabeled as tool
directory entries. The immutable v0.91.5 registry is untouched. Current wrappers
use the native command; source inventory still grants no installed admission.

## Completed source slice: three retained packet validators

Native `evidence-bundle`, `transition-dag` and `csdlc-demo-proof-contract`
commands replace the corresponding Python validators. Their shell entrypoints
accept the same packet-root argument and retain success markers and usage exit
codes. The native checker reports all missing requirements, preserving the
proof-contract validator's aggregate diagnostics. It validates packet structure,
not the truth of historical execution or authenticated lifecycle acceptance.

All three original shell suites passed before removal. Three native groups
exercise the unchanged tracked packets, independently remove each required file
and snippet, reject absent roots, and run the CLI with empty `PATH`. The proof
contract's two additional shell assertions remain explicit native assertions.
Inline Python fixture mutation is removed from both old negative-test wrappers.
Strict Clippy passed. Current proof-lane and quality-gate callers use the native
shell entrypoints; those larger mixed-language lanes remain outside this slice's
execution claim. Historical packets and their original command records remain
unchanged. Replays now use `bash adl/tools/validate_<name>_packet.sh <packet-root>`.

## Completed source slice: packet claim and citation boundaries

Native sprint-console, first-proof-readiness and ObsMem handoff validators keep
the original claim boundaries. The console requires an estimated timebox and
explicitly partial literal five-minute claim. Readiness requires every upstream
proof file and all three canonical manifest path identities, without claiming
execution. ObsMem checks source-record kinds, truth labels, tracked relative
paths, suffixes, actual source files, citations and nonempty outside-memory data.
Supporting artifact path validation retains its original syntactic scope.

All three original shell suites passed before removal. Three native groups
preserve their negative cases and diagnostic substrings, add truth/identity/path
mutations, and run successful CLIs with empty `PATH`. The console's original
HTML/CSS/JavaScript assertions remain explicit tests. Strict Clippy passed.
Current caller commands are updated; broader mixed-language lanes remain
unexecuted by this slice. Historical proof documents are unchanged.

## Completed source slice: retained merge-readiness packet

The native merge-readiness checker preserves the required file/section inventory,
fixed historical snapshot identities, safe relative path checks, evidence/review
file existence and Markdown/snapshot consistency. SOR existence remains outside
this historical validator's original contract. This never authorizes a live
merge. Integer aliases for JSON Boolean truth fields are now rejected.

The original shell suite passed. Two native groups cover missing files/markers,
every required snapshot key, stale PR state, malformed JSON, Markdown drift,
unsafe paths, missing proof files and interpreter-free CLI success/usage failure.
Strict Clippy passed. Current shell callers use the native replacement; historical
records retain original command text. The adjacent quality-review validator has
a pre-existing demo-map route mismatch (v2 doctor expected, v1 wrapper recorded);
that observed failure is not claimed as successful validation.

## Completed source slice: quality review surface checker

The native checker retains all three surface inventories, linked-file checks,
feature/route assertions and missing-feature verdict. Historical command strings
are documentary comparisons and are never executed. Two original surfaces pass;
the original demo-coverage check fails because it expects a v2 doctor route while
the immutable map names the older v1 wrapper. The port preserves that refusal.
Two native groups verify these observed outcomes plus synthetic positive and
negative markers, links, routes and verdicts. Strict Clippy passed. No successful
current demo-coverage validation or availability of those old routes is claimed.

## Completed source slice: HTML game packet

The native HTML game packet checker preserves partial browser/gameplay proof,
explicit not-run interactive QA, passed helper-URL evidence, required artifacts
and rejection of both original playable-artifact overclaims. Original field
parsing accepts a quoted first value or an expected value followed by a comma.
The original shell suite passed. Native packet-truth tests retain its result
mutation, HTML/CSS/JavaScript checks and add required-file/snippet, claim-field
and overclaim negatives. All four packet-truth groups and strict Clippy passed.
No browser execution or gameplay acceptance is inferred from these checks.

## Dependency integration: merged historical retirement

#1347 merged through PR #1360 at `d1f3626762f7c222f38dba048319b47c802ad7ac`.
At that checkpoint, the utility branch incorporated the delivery. Its historical
preservation test pinned the merged snapshot instead of the pre-merge `7a0b018b`
commit after squash merging. Exact original-source custody and then-current HEAD
absence checks remained unchanged. This corrected the merge-topology assumption
without weakening preservation or requiring an abandoned PR commit to remain
fetchable at that delivery. The later compact public baseline has a different
ancestry boundary: accepted commit
`10bcd84eef6b58275b70d689b0f8dfaf1a6cf8d3` selects the portable inventory contract
in public CI instead of requiring historical objects. This does not rewrite the
original custody snapshots or assert their ancestry in the compact baseline.
The retained historical test still describes that earlier ancestry; it is not
the compact-baseline public CI gate.
#1351's checkpoint is closed; full interpreter-free acceptance and remaining
disposition reconciliation belong to #1352.

## Completed source slice: retained PVF manifest validation

The native PVF checker preserves the v0.91.4 manifest schema, exact allowed keys,
required lane fields, enum domains, lane identifiers, nonempty/unique declared
classes and equality to actually used lane classes. It accepts multiple files,
retains usage/failure statuses and never executes declared commands. Timeout
values must be positive unsigned integers; Boolean aliases are rejected.

Two native groups cover malformed shapes, missing/unknown fields, class mismatch,
invalid identifiers, optional-field types and interpreter-free CLI operation.
Strict Clippy passed. The runner fixture suite passed before and after the validator migration;
its inline Python was subsequently replaced in the retained PVF runner slice below. The modern
`docs/validation/pvf_lanes.json` uses a different schema and remains outside this
retained validator's contract; its rejection is not a regression or passing proof.

## Retired historical generators

Removed the v0.91.7 outlier-analysis builder, RD-01 split-inventory builder and
#4645 live-state snapshot builder after the retirement-first usage assessment.
Their historical reports and snapshots remain unchanged. Exact source bytes,
Git mode/blob and SHA256 are recorded in `utility-dispositions.json`; no source
archive or replacement generator was added. Generation options were configurable,
but the discovered consumers were historical records, not current public lanes.
No execution frequency is inferred from the absence of current lexical callers.
The full retirement transition overlay and issue acceptance remain pending.

## Retired historical provider packet replay

Removed the three v0.91.5 OpenRouter/Gemma/comparison Python validators and their
three shell tests together. Their executable references form a historical replay
family; neither current CI nor either lane-selector registry selects these tests.
The tooling README now records retirement, exact source/test custody is retained,
and the original review packets remain unchanged. This deliberately removes old
replay capability rather than maintaining new native implementations of completed
experiments. Owner qualification obligations remain separate and unfulfilled by
this removal. Full transition admission and issue acceptance remain pending.

## Public release-version check delivery record

The `0.92.1` result below is the historical validation result, not the current
public source version (`0.93.2`). See the [current release history](../releases/milestones/README.md).

`check_release_version_surfaces.sh` is selected by public CLI validation. Its
three Python TOML/JSON readers are replaced by native `release-version-source`
and `release-version-metadata` helpers. Shell retains Cargo execution, temporary
metadata cleanup and the exact CLI-version comparison. Source/lock disagreement
still stops before metadata and CLI execution. Missing/malformed data refuses;
versions must be nonempty strings in the manifest. No dependency was added.

The original shell check passed before editing. The updated actual check passed
with failing Python/Python3/Ruby commands ahead of PATH, reporting 0.92.1 for
manifest, lock and CLI. Two focused native test groups cover missing/malformed
inputs, manifest/lock/metadata drift and empty-PATH helper execution; strict
Clippy passed. This is version consistency, not a deployed-release claim.

## Retired historical suitability and Polis replay

Removed the v0.91.6 DeepSeek suitability validator, its import alias and shell
test, plus the v0.91.4 Software Development Polis packet validator and shell
test. Outside historical/inventory records, references were confined to each
family. Current CI and lane selectors contain no registrations, and a scan of
tracked `.csdlc` shell scripts found no stem references. The import alias was
removed with its implementation, not left as a broken wrapper. Historical
packets, current authority rules and separate owner qualification obligations
remain unchanged. Exact source/test custody is recorded; no replay replacement
is added. Full guard admission and issue acceptance remain pending.

## Retained QTS and Windows status-source checks

The two registered status-source validators only search for required literal
fragments. Shell successors preserve those lists, success messages and aggregate
missing-fragment diagnostics without adding Rust code or executing host/SSM
operations. The conditional lane registry now names the shell entrypoints.
Both original Python checks passed. Successors passed two positive checks, all
21 single-fragment deletion mutations and two missing-file refusals with failing
Python/Ruby commands ahead of PATH. These are source-shape checks only; they do
not prove correct JSON escaping, PowerShell execution or actual host status.

The same positive, per-fragment and missing-file cases are retained in
`tools/public_contracts/tests/status_source.rs`, which invokes the actual shell
scripts. Its Cargo regression passed and is admitted by the native proof plan.
Direct Bash validator declarations were refused by the installed allowlist;
that attempt is preserved in local receipts, not claimed as successful admission.

## Retained PVF runner data processing

The retained PVF runner remains registered in the conditional v0.91.6 lane
selector. Its inline Python plan construction, changed-path matching and JSON
report encoding now use native helpers. Lane execution stays in the existing
shell scheduler. Lane declaration order, glob/prefix matching, credential and
worktree gates, status precedence and report fields are preserved. Newline/tab/
carriage-return fields that cannot safely fit its TSV plan are explicitly refused.
JSON whitespace/key order may change; report field values and scheduling declaration order do
not. The manifest validator still targets its retained v0.91.4 schema.

The original shell fixture suite passed against the new runner before replacement
of that suite. Two native groups preserve the original fixture cases, parallel
starts, plan-only nonexecution, credential refusal/explicit allowance, release
gate precedence, skipped nonmatching lanes, invalid-manifest refusal, JSON escaping
and path matching. The actual runner test uses failing interpreter traps. Both
groups and strict Clippy passed; the shell test entrypoint now runs these native
regressions. This does not assert execution frequency or qualify private lanes.

## Retired v0.91.7 CSM and Soak2 shell validators

Removed eight old status/matrix shell scripts containing inline Python and their
five entries in the v0.91.6 lane manifest. The remaining three had no outside
executable references. Current `select_validation_lanes.py` defaults to the
public manifest and rejects the old manifest's private validation mode. Thus
old-manifest registration alone is not a current execution requirement; earlier
slice notes recording those registrations must not be read as proof of active
selection. Historical CSM/Soak2 reports remain unchanged and source custody is
recorded. Live Runtime qualification remains the Runtime owner's responsibility.
No native replacement for these historical replay checks is added.

## Static retired CSM diagnostic

`ensure_csm_binary.sh` remains an explicit compatibility refusal. Its fixed JSON
payload now uses a literal string, eliminating Python serialization without
changing output bytes or accepted arguments. No runtime implementation, lookup
or build is restored. The original nine-case test passed before editing.
The native regression invokes the actual shell helper and preserves JSON/file/
human diagnostics, help and invalid-option checks, with failing Cargo/CSM/Python/
Ruby commands and fake source overrides. It passed without invoking any trap.
The shell regression entrypoint now invokes that test through Cargo; only the
test harness may compile, never the compatibility helper itself.

## Retired unused CI logging wrapper

Removed `run_ci_step_with_log.sh` and its self-test. Tracked stem references
outside historical/inventory records were confined to that test and path
selectors in the rejected v0.91.6 manifest; no current workflow or public CI
entrypoint invokes it. Those stale selectors are removed. Existing CI logging
and artifact retention are unchanged. Exact original source/test identities
preserve the retired helper's stdout/stderr capture and redaction behavior for
historical inspection; no new implementation is added.

## Retired Group-D historical aggregate and owner adapters

Retired the #1160 Cargo aggregate, its manifest/lock and three Python helper/test
files. No current public CI or public selector invokes the aggregate. Its own
CI routing test names a shell test already retired; the current CI explicitly
runs native path/coverage/interface regressions. The builder route was registered
only in the rejected private v0.91.6 manifest; that entry is removed. Current
builder guides retain their pinned Infrastructure instruction links and record
adapter retirement. README/PVF historical evidence and the parser-bounds fixture
remain; no historical report is regenerated and no owner qualification is claimed.
This removes public wrappers around private fixtures, not private owner tests.

## Native validation caller context

The selector, manager and inventory shell adapters pass their checkout root to
the native helper through a leading `--repo-root DIR` option. Direct native
calls retain the compiled source root by default; an explicit root must resolve
to an existing directory. Only the leading option is consumed, so later option
values remain data. This selects public validation source context and grants no
native lifecycle admission or owner authority.

The CI interface tests now exercise the actual shell adapters and a freshly
built native helper instead of copying retired Python implementations. All 12
original interface assertions remain. The complete CI contract suite passed
84 tests with Python and Ruby execution denied by the operating system; strict
Clippy and formatting checks passed. This repairs the caller proof only. The
legacy manager scenarios, remaining interpreter callers and supported-platform
acceptance remain part of the full #1352 obligation.

## Nessus local portable-plan extraction

The remote runner's eight local portable-plan field reads now use the native
metadata helper. Strings, positive resource budgets and optional cancellation
paths retain their validated-plan values; malformed types explicitly refuse.
Thirty-two original-expression/native stdout comparisons match, including
quotes, Unicode, newlines and missing/null cancellation. Five helper groups pass
under OS interpreter denial and strict Clippy passes. The actual wrapper also
consumed the native fields under denial, then intentionally refused an invalid
executor before creating or launching a remote script, using a synthetic plan
producer. No remote job ran. Pre-toolchain resource, summary, timeout and artifact
Python inside the remote execution path remains unresolved; this partial port
does not establish runner or supported-platform acceptance.

## Staged native remote-log redactor

The metadata helper now provides `nessus-lane-data redact-text`, a pure
stdin/stdout transformation. It does not traverse files, publish logs or launch
the remote runner. The original remote Python redaction caller remains in place;
switching it still requires a qualified native Linux helper and bootstrap route.

The retained transformation at revision
`cfc7d4d2fc705d60fc7944f0fd9a81e6a2a093ad` in
`adl/tools/run_nessus_remote_validation.sh` supplies the comparison oracle.
Forty-four representative original/native byte comparisons pass, including
lossy UTF-8, universal newlines, POSIX basenames, ordered substitutions, Unicode
word/space/case differences and overlapping candidates. Initial Unicode
mismatches and the independent overlap finding were corrected and their failed
evidence retained. Eight native groups pass under interpreter denial, strict
Clippy passes, and independent review closed the bounded findings. This is
staged component proof, not completed caller migration, universal Unicode
equivalence or remote/platform qualification.

The staged Unix `nessus-lane-data publish-logs SOURCE DESTINATION` helper also
preserves the original immediate-file copy contract: hidden files are included,
subdirectories and the three process/cancellation markers are excluded, existing
destination modes remain and new files use default creation permissions. Six
original/native comparisons match file bytes, modes and untouched entries.
It streams file data and emits no log contents. Under the required exclusive,
nonconcurrent directory ownership, linked roots/inputs, multiply linked outputs
and cross-name source/output aliases explicitly refuse before writes. Independent
review closed the cross-name hardlink finding. Eleven helper groups now pass
under interpreter denial and strict Clippy. The original remote copy caller is
still unswitched; qualified Linux bootstrap/intake remains required.

The staged `write-summary` action preserves the retained 26-field writer,
strict string booleans, cleanup detail, eleven log references and cache fields.
Eighteen original/native comparisons match parsed JSON across status/exit-code/
cleanup variants and absent/populated cache logs. String redaction preserves
embedded CRLF; only file-text redaction normalizes newlines. JSON Unicode escape
encoding may differ, so this is semantic rather than byte equality. Integer
inputs are signed 64-bit values, conservatively refusing Python-sized integers
outside that range; the ordinary shell-generated values fit it.

The retained cache parser checks `Compile requests` before `Compile requests
executed`, so the latter overwrites the former field. This known prefix behavior
is preserved and explicitly regression-tested, not presented as a corrected
performance counter. Fourteen staged helper groups pass under interpreter
denial and strict Clippy; independent review found no actionable findings in
the bounded port. The original summary caller remains unswitched and the Linux
bootstrap/intake and full remote integration obligations remain open.

## Local Nessus controller clocks and summary display

Three local wall-clock reads and the final non-portable summary display now use
the native helper. A source build resolves it once with one Cargo job and checks
its compiled checkout against the caller. The controller copies it into owned
scratch, sets mode 0700, compares bytes and checks the copy before using it.
An active run therefore does not depend on disposable build-cache contents.
This selects a development data helper, not an installed lifecycle owner.

Three native groups verify checkout refusal, Unix-millisecond units, sorted
ASCII JSON display and the actual local controller with fake SSH. The fixture
discards remote script bytes and deletes only its own disposable build-helper
copy; the controller still finishes its clock/display path. The three groups
and existing helper/encoder groups pass under interpreter denial and strict
Clippy; independent review found no actionable findings. No remote script ran.
Portable-result Python paths and remote bootstrap remain unqualified; the
source-build route requires Rust/Cargo locally.

The local transport-failure writer now uses the native helper as well. Its
eleven-field payload, unobserved-cleanup status and full-path masking preserve
the original contract; 24 original/native output files match byte for byte.
The actual-controller fixtures cover successful fetch, fetch failure after
successful transport (exit without fallback), and failed transport with failed
fetch (native fallback retaining the transport exit). Eighteen helper/controller
groups pass under interpreter denial and strict Clippy. Independent review
found no actionable findings. These fake-SSH cases do not execute remote script
bytes or qualify remote cleanup, portable execution or a Linux bootstrap.

## Remote Nessus bootstrap migration (not platform qualification)

The remote wrapper now uses native data actions for summary encoding, log
redaction, APT text masking and the Linux physical-memory fallback. It requires
an explicit pre-existing guest helper via `--remote-data-helper` and
`--remote-data-helper-sha256` (or their documented environment variables).
The helper is a data utility, never C-SDLC lifecycle authority. An artifact's
hash and ELF header alone do not qualify it: the operator must select a Linux
artifact whose exact producer, source, checksums and platform acceptance were
independently qualified. No such installed Linux acceptance is claimed here.
The wrapper neither downloads nor installs a helper and has no interpreter
fallback. Its bounded effect-free protocol probe precedes guest run-directory,
APT, Git and provider effects. Helper paths/ancestors must be real, root- or
current-user-owned and not group/world writable. The selected bytes and path
must remain stable; hostile privileged or same-UID replacement is outside this
cooperative custody contract. Explicit local fixtures additionally permit a
root-owned sticky scratch ancestor and the local native executable format.

Shell remains responsible for explicitly selected execution, APT changes and
restoration. APT masking itself is a bounded stdin/stdout data transformation.
The summary writer preserves sorted ASCII JSON; original/native semantic
comparisons remain the established field-contract evidence. Redaction uses the
retained ordering and Unicode behavior and excludes the three control markers.
No raw log publication follows a redaction or restoration failure. Failure of
restoration, publication-directory creation, copying or summary writing keeps
private run custody; an original nonzero exit is preserved, while a previously
successful run becomes failed. A failed restore cannot delete its backup.

Local component tests execute the generated script against an owned temporary
fixture, refuse a false helper hash before effects, preserve a synthetic
pre-APT toolchain failure, and exercise both failure-path corrections. Fake SSH
controller tests still consume rather than execute guest bytes. These tests do
not qualify SSH, WSL/Linux, actual APT restoration, remote cancellation or an
installed helper. Those platform and final denominator gates remain open.

### Nessus-manager consumer assertions

`test_run_validation_manager_nessus_lane.sh` now uses the fixed native
`nessus-lane-data verify-manager-run PROFILE SUMMARY CHANGED_FILES` action for
its JSON assertions. It preserves the original first-row semantics, selected
Nessus routing, retained public-source lane/command, summary runner/ref/status,
and both exclusions of local changed-file inputs from the remote command.
Actual arrays are required where the original indexed lists. The checker reads
only data, emits no output on success and identifies fixed field names rather
than packet contents or caller paths on failure.

Twenty-four retained original/native cases agree on acceptance, including every
field mutation, wrong types, empty or object-shaped runs and changed-path
collisions. Twelve native lane-data groups pass and focused strict Clippy is
clean. This establishes only the assertion port, not a completed shell/guest
integration or platform acceptance. The full consumer still needs the explicit
qualified guest helper selection described above; the historical Python-backed
owner fixtures remain separate from this port.

### Complete local Nessus shell fixture migration

All sixteen Python blocks in `test_run_nessus_remote_validation.sh` now use
fixed `nessus-fixture` data actions. These generate the same request and four
variants, retain the original ordered command-profile bytes and SHA-256, and
check the same summary, builder, portable-result, transport, timeout and
cancellation fields. Whole-container comparisons retain the original small
numeric/boolean JSON equality; explicit boolean identity assertions stay strict.
The request field order outside the command profile is not a byte-equality
claim. New outputs are create-only mode 0600, and input/output data is bounded
to 1 MiB. Unknown actions and unexpected profile shapes refuse. There is no
command-evaluation, provider, signing or lifecycle interface in these actions.

A total of 266 retained original/current-native cases agree on acceptance or
request JSON/digest content. Five native fixture groups cover generation,
negative field/type/shape cases, private output refusal and the exact shell
fakes. Fake Cargo requires the mandatory source manifest/binary selections;
fake timeout accepts only the selected helper's fixed protocol probe. Neither
fake establishes a real toolchain, remote timeout or installed helper claim.

The actual complete wrapper and manager shell fixtures both pass locally under
Python/Ruby denial, with no intercepted interpreter attempts. They use temporary
Git repositories and fake SSH, APT and Docker; the selected native helper is a
source-bound private fixture copy. Scratch must have the trusted ancestry that
the production helper check requires. These are controlled macOS local-executor
proofs, including cancellation, timeout, redaction, builder and transport failure,
not Linux/WSL/SSH qualification or provider acceptance. The initial macOS memory
refusal and subsequent integration failure are retained separately. The memory
fallback now uses the same original `sysconf` page-size times physical-pages
conversion on Linux and macOS, without changing its units or requested budget.

The failed-log-transfer case retains diagnostic truth without accepting a partial
archive. A known nonzero log-fetch result on an already failed run selects an
explicit receipt writer: outcome, exit and observed cleanup are preserved,
redaction and fallback claims are false, and partial bytes remain untouched in
caller custody. The canonical-result verifier still refuses this unaccepted
receipt. Normal completed-archive inspection remains strict and bounded; a
malformed completed archive is still an error. Six native portable-data groups
include the original refusal and the new failed-transfer custody controls.

The whole-tree guard and its enforcement are transferred to ADL #1455 and are
not delivered by #1352. See [the approved scope](1352-scope-and-carryover.md)
and [exact guard source custody](1455-guard-custody.json).
