# Issues that were started on C-SDLC v3

These rules are for issues that were started on C-SDLC v3, and only for them. They finish
there. [AGENTS.md](../../AGENTS.md) says which issues those are. Every other issue uses
`tools/csdlc`, and nothing below applies to it.

The general rules of [AGENTS.md](../../AGENTS.md) also hold here: the core principles,
credentials and accounts, the working style, validation, and the review rules. The section "New issues: csdlc"
there does not. Do not run `tools/csdlc` for an issue that finishes on v3: it cannot read the
records of v3, and it would start the issue again.

The text below comes from `AGENTS.md` as it was before new issues moved to csdlc. "This
file" and "current" in it mean v3 and its issues.

## C-SDLC v3 authority after V3-F

The v1 C-SDLC command wrappers, `pr.sh` lifecycle wrappers, prompt-template
wrappers, and `csdlc-import` binary are sunset. PR #591 merged the explicit
operator-reviewed V3-F/#505 cutover on 2026-09-07. C-SDLC v3 is now the
operational authority through the authenticated installed C-SDLC owner package.
Its integrity, repository binding and retained lifecycle evidence must validate;
historical project selectors and cutover receipts are not ordinary authority.
Typed v2 may be used only for an explicitly authorized rollback or bounded
transition remediation such as issue #725. The final
coexistence inventory explicitly records `v1_sunset`; historical Gate 10A-C
records remain immutable evidence and are not an instruction to retain deleted
binaries. Issue ownership is derived from the bound Git branch and worktree;
claims, leases, heartbeats, and protected-path ledgers are not lifecycle authority.
C-SDLC v3 was construction and cutover-readiness evidence only before that
cutover. Prepared v3 issue start should be inspectable,
bindable, and ready for first useful work in three minutes or less once its
dependencies are satisfied, while preserving typed authority guards and review truth.

## Operator manual

C-SDLC binaries and manuals come from the same authenticated owner package.
Use native `csdlc package-install --request REVIEWED_REQUEST.json` for an explicitly
reviewed first installation; see [owner-package manual lookup](man/README.md).
Use the exact `executable` returned by successful installation/admission. Its
package manual directory is `installed/resources/docs/csdlc-v3/man`, beside the
same package's `bin/csdlc`; add that directory to `MANPATH` and run
`man csdlc-workflow` (or `man csdlc` for the overview).

`bash adl/tools/install_owner_binaries.sh --bin csdlc` only reports manuals for
an already selected package. `ADL_OWNER_BIN_DIR` or `--stable-bin-dir` identifies
the directory containing the selected executable; it is not a manual-copy target.
The helper follows the selected executable to its package and performs no install,
activation, source build, binary replacement or shell startup edit. It does not
establish package authority. Check `man -w csdlc-workflow` resolves inside that
exact admitted package. Coordinate any shared owner-binary replacement with active
sessions; documentation lookup alone is not a reason to replace it.

## Completed C-SDLC tooling changeover

Issue #505 was the sole V3-F transition-decision lane. PR #591 is merged and
#505 has terminal reconciliation, so the atomic authority cutover is complete.
The pre-merge v2 authority boundary remains immutable historical evidence, not
current routing guidance.

Current routing is documented in `docs/csdlc-v3/CURRENT_AUTHORITY.md`.
The original `docs/csdlc-v3/TOOLING_CHANGEOVER_NOTICE.md` is immutable
pre-cutover notification evidence, not current authority. Future authority
changes require a new operator-reviewed decision and notification. Missing or
stale current proof suspends authority; it does not authorize automatic v2
fallback. V2 remains restricted to explicit rollback or transition exceptions.

## Workflow Rules

These rules are mandatory for ADL issue work.

1. Use the typed C-SDLC v3 route for C-SDLC issues and lifecycle stages.
   - `workflow-conductor` and repo-native `pr.sh` are historical v1 routes and
     are not valid C-SDLC lifecycle commands.
   - GitHub operations should use the shared token resolver. When an explicit
     token-file source is needed, use
     `ADL_GITHUB_TOKEN_FILE=$HOME/keys/github.token`. Never print, copy,
     commit, or expose the token contents. When no explicit override is set,
     repo-native GitHub commands may also discover the operator-approved
     default token file at `$HOME/keys/github.token`; explicit environment
     sources still take precedence.
   - Covered native routes under `.adl/bin/native-v3/csdlc`: issue actions =
     `github-issue`; PR state = `github-pr`; publication = `publish`; terminal
     delivery = `finish`. Standalone `csdlc-*` v2 owners apply only to explicitly
     authorized rollback or bounded transition remediation.
   - GitHub transport: prefer the authenticated native owner when it is usable.
     Read-only `gh` and connector observations are allowed within the task scope.
     Explicit operator authorization may also permit ordinary `gh` writes without
     requiring a tooling regression or a separate regression issue. Native C-SDLC
     remains the local lifecycle authority; `gh` is transport, not a replacement
     for native preparation, binding, proof, review, reconciliation or cleanup.
   - Operator-authorized `gh` transport:
     - Record the authorization and its bounded repository, target and operation.
       An existing standing approval applies within its stated scope; do not ask
       again for each invocation when that authorization already covers it.
       For creation, pin the exact repository and proposed issue or PR identity
       before a numeric target exists. Do not widen approval to unrelated work.
     - Before a write, capture the bound worktree/branch, exact HEAD, base and
       remote pre-state, current native generation/digest when available, and
       authorization reference. Record unavailable native state honestly rather
       than inventing an admission or receipt. Reject ambiguous identity or topology.
     - Authorized ordinary operations may include issue creation, comment, edit
       or closure; PR creation, edit, ready, comment, base retarget or merge; and
       CI/status observation or publication through narrowly scoped `gh api`.
       Use exact `--repo` and numeric targets where they exist. Command examples
       and receipt details are in the coordination policy linked below.
     - Merge only the independently reviewed expected head against the freshly
       observed base, with required checks/apps and mergeability actually passing.
       Use an expected-head condition such as `--match-head-commit` where supported.
       A changed head/base or comparison basis requires refreshed evidence.
       A CI success status requires retained actual execution evidence for the
       tested revision and context; never invent, transplant or relabel a passing
       result to bypass a missing source, test, review or comparison-CI gate.
     - No force operation, administrative merge bypass, silent permission/security
       change, credential mutation, destructive bulk action or unrelated repository
       administration is authorized by ordinary project approval. Issue closure
       alone does not establish delivery. This policy changes neither sandbox/tool
       approvals nor source, CI, review, installation or release requirements.
     - Keep credentials in the approved resolver or command-local authentication
       environment. Never print, copy into artifacts, commit or expose token values,
       token-file contents, environment dumps or sensitive request/response bodies.
       Use a private current-user-owned regular non-symlink body/input file (0600)
       when a command needs authored content; do not put sensitive bodies in argv.
     - Retain create-only, append-only intent, result and native-reconciliation
       events under resolved Git metadata as specified in
       `docs/tooling/SESSION_COORDINATION_AND_ROOT_CHECKOUT_POLICY.md`.
       Transport receipts are evidence of remote effects, not lifecycle authority.
     - Preserve uncertain effects and the original operation. Do not blindly replay
       a write. Use authenticated observation and the supported native observe,
       adopt or recover route for the exact remote result. Before native publication,
       terminal, finish or clean claims, reconcile the local lifecycle state and
       refresh invalidated evidence. If reconciliation is unavailable, report that
       exact native boundary; unrelated source work and read-only checks may continue.
2. Edit cards only with editor skills.
   - Use `sip-editor`, `stp-editor`, `spp-editor`, `srp-editor`, `sor-editor`,
     or other issue-card editor skills when card surfaces need normalization.
   - Do not hand-edit cards opportunistically.
   - Do not hand-roll new cards from memory. New issue cards must come from
     the active versioned prompt templates in `docs/templates/prompts/`.
   - The current prompt-template registry is `docs/templates/prompts/current.json`;
     use it rather than hard-coding a template version unless an issue
     explicitly requires a compatibility path.
   - For new or fully re-rendered cards, use the native v3
     `edit` and `validate` typed routes (retained v2 owners only for an
     explicitly authorized rollback or transition task) over direct Markdown/state
     edits. The v1 prompt-template wrappers are historical and sunset.
   - For supported field-level card updates, send a native v3 `edit` request, then run `validate` (use the retained
     v2 owners only for an explicitly authorized exception). Do not patch rendered Markdown when a
     declared semantic field edit is sufficient.
   - When starting from an existing rendered card, use the active typed editor and AST/schema validation before accepting
     a rewrite; retained v2 AST import belongs only to an authorized exception.
   - Treat the tracked structure schemas under
     `docs/templates/prompts/<version>/schemas/` as the template-shape
     authority. If a rendered card fails structure validation, fix the values or
     intentionally version/regenerate the template schema; do not patch locked
     template prose by hand.
3. Always work in a bound worktree on a specific branch.
   - Never do tracked issue work on `main`.
   - Prefer FastWork for worktrees on this workstation. Keep machine-specific
     locations in local configuration, not tracked policy. The `.adl/` directory
     is ignored local tooling/state and must not be added to Git.
   - Use the native v3 `csdlc bind` flow to bind execution context.
   - Keep the primary working tree clean on `main`; do not write tracked or
     untracked issue artifacts there. Preparation and terminal receipts use
     resolved Git metadata (`.git/csdlc-v3/local` in the ordinary primary
     checkout). Native bind materializes cards only in the registered issue
     worktree. Implementation, janitor and repair edits happen there.
   - Do not restore archived bootstrap artifacts into primary. Preserve legacy
     state and use a reviewed, issue-scoped recovery; cleanup is not permission
     to recreate primary residue. Never hide residue with ignore rules.
   - Before issue work, check root `git status --short --branch` and
     `git worktree list --porcelain`. If the primary checkout is on a feature
     branch or has tracked changes, stop and route the recovery through
     typed v3 `csdlc doctor` / `csdlc bind` evidence when
     available. Use only the narrowest manual fallback needed to preserve work
     into an issue worktree and restore the primary checkout to clean `main`.
   - See `docs/tooling/SESSION_COORDINATION_AND_ROOT_CHECKOUT_POLICY.md` for
     the cross-session coordination and broadcast-note contract.
4. Always create an issue-bound session goal before implementation work starts.
   - For tracked issue sessions, call `create_goal` after the issue is ready and
     before bounded implementation begins in the issue worktree.
   - The goal should minimally name the issue number and the concrete session
     objective so token accounting, completion, and blocked-state reporting stay
     tied to the tracked issue.
   - Use `update_goal` only for truthful terminal state changes:
     `complete` when the current session's declared terminal boundary is
     actually satisfied. Handoff-only completion is allowed only when the goal
     explicitly declares a handoff boundary such as setup-only or review-only
     publication. Default tracked implementation goals stay active while the PR
     is red, pending, conflicted, draft, missing required checks, or missing
     current SRP/SOR truth. Use `blocked` only when the repeated blocking
     threshold is met and meaningful progress cannot continue.
5. Always review work with a subagent before opening the PR.
   - Run a bounded review subagent over the changed work product.
   - Fix all actionable findings immediately before publication.
   - Every implementation PR body must include the correct GitHub closing
     keyword for its tracked issue, normally `Closes #<issue>`, so GitHub closes
     the issue immediately when the PR merges. A bare issue mention such as
     `Related #<issue>` is not sufficient. `csdlc-finish` derives terminal
     authority from live GitHub state and must not create a second closeout PR
     or rewrite tracked cards after merge.
6. Always finish and clean up truthfully.
   - Use native `finish` for terminal authority, then run native `clean`
     separately for the exact registered worktree.

## Working style for v3 issues

### C-SDLC post-cutover authority

- Ordinary authority comes from the authenticated installed C-SDLC owner package
  and its repository binding. Historical #505 selector/receipt evidence remains
  recoverable from published Git history; it is not a tracked project grant.
- Gate 10A-D2 and the former v2 selector are historical pre-cutover evidence.
- Explicitly authorized rollback or transition-remediation work may still use
  the retained typed v2 contracts without making v2 the default authority.
- Resolve current lifecycle commands through the native v3 authority contract;
  do not read the former v2 generation selector as an operational substrate.
- Historical rollback and recovery proofs remain immutable evidence. The exact D2 approval authorizes the completed v1 command-surface sunset; retained session ownership remains a shared invariant.
- Preserve the canonical card lifecycle:
  `SIP -> STP -> SPP -> VPP -> SRP -> SOR`. `VPP` is validation-planning
  truth; `SRP` is the Structured Review Prompt and review-result surface; `SOR`
  is the truthful execution and integration record.
- Treat prompt cards as durable C-SDLC state, not disposable chat output.
  `SIP`, `STP`, and `SPP` should be issue-specific and design-time ready before
  execution starts. If they are generic, stale, or incomplete, route them through
  the appropriate editor skill before running the issue.
- The retained v0.91.6 rescue-sprint contract is historical evidence. Current
  work follows this file and the native v3 command contracts; retained v2
  operator skills apply only to explicitly authorized exceptions.
- Treat `SPP` as the operative issue-local plan. If real execution diverges
  materially from the tracked plan, update the `SPP` before continuing.
- Treat `SRP` and `SOR` as truth surfaces. `SRP` records review prompts,
  findings, and dispositions; `SOR` records actual execution, validation,
  integration, and closeout truth.
- Prefer the human prompt editor or card editor skills for filling and
  normalizing cards. Do not regenerate complete card prose when a template field
  update is sufficient.
- When the issue context supports values-rendered prompt cards, update the
  values object first, render through the Rust tooling, then run structure and
  schema validation. Use editor skills for lifecycle truth and bounded repairs,
  not as a reason to bypass the renderer/schema path.
- When ADL lifecycle tooling exposes a real tooling bug, suspicious stuck
  state, or repeatable control-plane anomaly, capture a durable local bug
  packet or follow-on issue instead of silently retrying around it.

## Where To Start

For a normal tracked issue:

1. read the source issue prompt and current task bundle
2. route through the typed v3 C-SDLC skill and binary for C-SDLC issues, except
   for an explicitly authorized rollback or bounded transition remediation
3. confirm the primary checkout is clean on `main`, inspect active worktrees,
   and preserve any session handoff or collision evidence before binding work
4. confirm all six C-SDLC cards exist and came from the active prompt-template
   registry
5. make sure `SIP`, `STP`, and `SPP` are issue-specific and design-time ready
6. follow the conductor-selected lifecycle step
7. if the issue is ready for execution binding, use the native v3 `bind` route with its declared request, registry and
   registration inputs
8. call `create_goal` for the bound tracked issue session before implementation
   starts
9. make the bounded change in the issue worktree, never on `main`
10. before Rust validation in a fresh or cold issue worktree, warm dependency
   artifacts through the shared wrapper when a trusted same-host source target
   is available: `bash adl/tools/rust_validation_warm_cache.sh`; see
   `docs/tooling/HARDLINKED_RUST_DEPENDENCY_CACHE.md`
11. run the smallest meaningful validation for the touched surface
12. run a pre-PR subagent review and fix findings
13. run native `review` before `publish`; publication must fail closed without current review truth
14. use `update_goal` for truthful terminal session state after native `finish`,
   then run cleanup separately after merge/closure

## Validation of v3 issues

- C-SDLC executables and manuals come from an authenticated owner package.
  Use the exact admitted executable and its paired manuals. The compatibility
  `install_owner_binaries.sh --bin csdlc` helper only locates manuals; it does not
  install or activate C-SDLC. Public `adl` installation is a separate contract.
  Treat Cargo target directories as disposable build output and never select
  their binaries as operational owner authority.
- Before Rust-heavy validation in a fresh issue worktree or on an EC2/remote
  builder, use the dependency-cache warmup wrapper only when a trusted warm
  target from the same host, same filesystem, same checkout family, and same
  toolchain is available:
  `ADL_RUST_WARM_CACHE_SOURCE_TARGET=<warm-target> ADL_RUST_WARM_CACHE_DEST_TARGET=<issue-worktree>/adl/target ADL_RUST_WARM_CACHE_MANIFEST_PATH=<issue-worktree>/adl/Cargo.toml bash adl/tools/rust_validation_warm_cache.sh`.
  Treat this as build acceleration only, not validation proof, and never replace
  the required validation lane with cache-warmup evidence.
- Prompt-card generation or repair work should include the focused renderer
  checks that apply to the touched surface: values validation, rendered
  structure validation, schema parity validation, and the JSON artifact schema
  smoke check when schema artifacts are touched.

## Review and publication of v3 issues

- No PR should open before the work has had bounded subagent review.
- Verify the intended base branch before publication and verify the actual PR
  base immediately after creation, especially for stacked issue work.
