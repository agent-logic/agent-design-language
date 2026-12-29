# Session Coordination And Root Checkout Policy

## Purpose

ADL sessions often run in parallel. They share the same Git repository, issue
queue, local worktrees, and operator attention, but they do not automatically
share chat history or intent. This policy makes the root checkout and session
handoff rules explicit so one session does not strand another on the wrong
branch, overwrite active work, or hide important workflow state in memory.

## Current Authority

The rules about the root checkout, the work of others and handoffs hold for every issue. Where
this document names native commands, v3 state or the `gh` transport receipts, it means issues
that were started on C-SDLC v3. For every other issue, `tools/csdlc` takes their place, and
it may run from the primary checkout, which it leaves as it is. See
[which process an issue uses](../../AGENTS.md#which-process-an-issue-uses).

This document clarifies the existing workflow rules in:

- `AGENTS.md`
- `docs/tooling/C_SDLC_RESCUE_SPRINT_OPERATING_CONTRACT.md`
- `docs/onboarding.md`
- `adl/tools/skills/docs/OPERATIONAL_SKILLS_GUIDE.md`
- the typed v2 doctor/bind contracts

If this document conflicts with `AGENTS.md`, `AGENTS.md` wins until both files
are updated together.

## Root Checkout Ownership

The primary checkout is the repository root, for example:

```text
<repo-root>
```

The primary checkout must normally stay on clean `main`.

Allowed primary-checkout uses:

- read-only inspection
- issue creation and preparation using Git metadata only
- native `csdlc doctor` readiness inspection
- prep-scout issue inspection/readiness checks for a separate next-issue lane
  while the current issue is in a truthful wait state
- native `csdlc bind` from clean `main`, materializing cards in the target worktree
- fast-forwarding `main`
- checking root/worktree state before routing

Disallowed primary-checkout uses:

- tracked implementation edits
- janitor repairs to PR branches
- finish staging for an issue branch
- leaving the root checkout on a feature branch
- writing or parking any tracked or untracked issue artifacts in primary, before or after binding

Native v3 preparation state, edit completion receipts, locks and retained bind
identity live below the resolved primary Git directory at `csdlc-v3/local`.
The primary working tree is inspection-only. Native bind transfers cards to
`.csdlc/issues/<issue>` in the exact registered issue worktree;
subsequent primary preparation and edits for that issue are rejected.

Primary native finish requests must target
`.git/csdlc-v3/local/v3/issues/<issue>/terminal.json` and
`.git/csdlc-v3/local/evidence/<issue>/terminal-receipt.json` for a conventional
primary checkout. Use the resolved Git directory for a separate Git directory.
Legacy `.csdlc` terminal output paths on primary are rejected before writing.
Historical tracked receipts, including #505 authority evidence, stay immutable.

Legacy primary issue/prepared state and transaction receipts require reviewed,
issue-scoped preservation and recovery. Do not restore cleanup archives to
primary, delete another session's records, or conceal residue with ignore rules.
An archive preserves evidence; it does not complete lifecycle reconciliation.


Prep-scout exception:

- a prep scout may use the root checkout for read-only next-issue inspection
  and readiness classification while another issue is waiting
- the prep scout must not convert that root-checkout preparation pass into
  tracked implementation or hidden candidate-issue mutation on `main`
- if a candidate would require mutation before it can be called ready and there
  is no proven prep-only repo-native bind surface, stop as `needs_operator` and
  record the tooling gap instead of improvising a manual fallback
- if the candidate issue is promoted into execution, leave prep-scout mode,
  resolve `v2` with `csdlc-install`, and use the typed `csdlc-bind` request
  before any tracked edits occur

## Required Startup Check

Before starting or resuming tracked issue work, a session must check:

```bash
git status --short --branch
git worktree list --porcelain
```

Expected root state:

```text
## main...origin/main
```

If the primary checkout is not on `main`, has tracked changes, or is occupied by
an issue branch, stop before implementation. Route the recovery through typed
`csdlc-doctor` and `csdlc-bind` evidence when the issue/worktree can be
identified. Use only the narrowest manual fallback needed
to preserve work in an issue worktree, restore the primary checkout to clean
`main`, and record what moved where.

If a broad process check is needed, use the permission-safe process helper from
`docs/tooling/PERMISSION_SAFE_PROCESS_STATUS.md`; do not use broad `ps`,
`pgrep`, or `lsof` scans as workflow control.

## Git Topology Coordination

Current issue ownership is derived from observable repository state:

- the live GitHub issue and PR
- the issue branch
- the registered worktree
- the branch/worktree relationship reported by Git

Claims, leases, heartbeats, protected-path ledgers, and machine-local lock
records are not lifecycle authority. Sessions should inspect the shared Git
topology before binding, avoid a branch or worktree already in active use, and
record concise handoff notes on the issue or PR when responsibility changes.
`csdlc-doctor` and `csdlc-bind` should report this topology directly.

## Broadcast Notes

When a session changes shared workflow state, it must leave a short durable note
in the relevant issue, sprint packet, PR, or closeout record. Examples:

- root checkout repaired
- feature branch moved from root into `.worktrees/...`
- issue is active in another session
- issue is waiting on CI, review, or watcher
- raw GitHub fallback was used because repo-native tooling failed
- lifecycle wrapper stalled or failed and a bounded fallback was used

Broadcast notes should be factual, brief, and free of secrets. They should name
the issue, branch, worktree, and next expected owner/action.

For v0.91.6 rescue-sprint work, broadcast notes should also name whether the
state is active execution, watcher-owned wait, janitor repair, prep-scout
handoff, or closeout. This keeps resumed sessions from guessing whether a draft
PR is healthy, blocked, or abandoned.

## Collision Handling

When another session appears to own an issue or worktree:

1. Do not start duplicate implementation work.
2. Inspect the issue, PR, branch, and worktree state.
3. If the state is healthy, leave it alone or watch it.
4. If the state is stale or broken, record the evidence and use the typed
   doctor, shepherd, or closeout binary as appropriate.
5. If root is occupied by that work, use typed v2 doctor/bind evidence first.
   Use manual preservation only as a
   bounded fallback to move the work into an issue worktree before restoring
   root to clean `main`.

Prep-scout-specific collision rule:

- if the candidate issue already has an open PR or bound
  worktree owned by another session, classify the handoff as `collision`
  instead of beginning duplicate preparation

## Tooling Failure Handling

If a repo-native lifecycle command fails or hangs:

- stop the command rather than waiting indefinitely
- verify whether it partially created an issue, worktree, PR, or local bundle
- record the failure in the issue or a remediation issue
- use the narrowest fallback needed to preserve root checkout safety
- do not normalize the fallback into the preferred workflow

This rule exists so emergency cleanup does not become a second, undocumented
workflow.

### Operator-authorized GitHub transport

Native C-SDLC remains the local lifecycle authority. Prefer its authenticated
GitHub transport when usable. Explicit operator authorization may permit bounded
ordinary `gh` writes **without** a confirmed tooling regression or regression
issue. Existing standing approval is usable within its stated scope; do not
introduce a new permission question for every already-authorized invocation.
Read-only `gh` or connector observations require no remote-write approval.

Identify the exact repository, operation and issue/PR target before a write.
Creation instead pins the proposed identity: repository, title/body digest and,
for a PR, exact head branch/SHA and base. Capture the registered worktree/branch,
HEAD, current native generation/digest when available and authenticated remote
pre-state. Missing native state must be recorded as missing, never fabricated.
A command's existence does not authorize a different target or broader scope.

Ordinary authorized transport includes issue create/comment/edit/close, PR
create/edit/ready/comment/retarget/merge, CI/status reads and bounded `gh api`
operations. These examples illustrate ordinary shapes, not a closed flag-order
allowlist:

```text
gh issue create --repo <owner/name> --title <non-sensitive-title> --body-file <private-body-file>
gh issue edit <number> --repo <owner/name> --body-file <private-body-file>
gh pr create --repo <owner/name> --base <branch> --head <branch> --title <non-sensitive-title> --body-file <private-body-file>
gh pr ready <number> --repo <owner/name>
gh pr checks <number> --repo <owner/name>
gh run view <run-id> --repo <owner/name>
gh pr edit <number> --repo <owner/name> --base <reviewed-base>
gh pr merge <number> --repo <owner/name> --match-head-commit <reviewed-head-sha> --merge
```

Merge authorization never substitutes for current independent exact-head review,
required contexts/apps, mergeability or the correct comparison basis. Re-observe
the expected head/base before dispatch; changes invalidate dependent evidence.
Never force a merge, use an administrative bypass or mark a missing/failing
source, test, review or comparison-CI requirement as passed. CI/status publication
must bind retained actual execution evidence to its tested revision/context;
transport permission does not authorize fabricated or transplanted green checks.
Issue closure alone is not proof of completed delivery.

Ordinary project approval does not authorize force operations, administrative
bypasses, silent workflow/security/permission changes, secrets or credential
mutation, destructive bulk actions or unrelated repository administration.
Sandbox/tool approvals and source/CI/review/installation/release gates are
unchanged. Use the approved token resolver or command-local authentication;
never retain credential values, token-file contents, environment dumps, sensitive
request/response bodies or raw response bodies in receipts. Authored content uses
a current-user-owned regular non-symlink input file (0600) within private custody,
not sensitive argv or stdin text. Do not scan or duplicate secret stores.

#### Append-only transport custody and native reconciliation

Create a unique 0700 invocation directory under resolved Git metadata, for example
`<git-common-dir>/csdlc-v3/local/authorized-gh/<invocation-id>/`; obtain the Git
metadata path from Git rather than assuming `.git` is a directory. Preserve old
`.git/csdlc-v2/break-glass/` receipts as historical evidence without relocation.
Use exclusive create-new semantics for every event; never overwrite, truncate,
replace or amend an existing intent, result or reconciliation event.

- `intent.json`, before dispatch: timestamp, actor, authorization reference,
  exact repository/target/operation, safe argv, body/input digest, bound worktree,
  branch, HEAD/base, native generation/digest (or explicit unavailable reason),
  authenticated remote pre-state and intended native reconciliation route.
- `result.json`, after settlement: intent digest, timestamp, original process
  outcome and safe remote identities (number/URL/state/head/base). Distinguish
  performed, refused/no-effect and unknown; an observation timeout is not proof
  that a remote write did not happen.
- `reconciliation.json`, only after successful native observation/adoption/recovery:
  both prior event digests, exact remote post-state, native owner/operation and
  resulting generation/digest. Never invent this event from `gh` exit status.

Each event declares that no credentials or sensitive bodies are retained. Keep
body/input files private; retain only safe content or digests in durable events.
An uncertain write blocks dependent conflicting mutations: preserve its original
identity and inspect/recover it rather than issuing another write. Unrelated
source work, validation and read-only observation need not stop.

Raw GitHub results do not update native lifecycle state by themselves. Use the
supported authenticated native observe/adopt/recover route before claiming native
publication, terminal delivery, finish or cleanup, and renew any evidence invalidated
by a changed head/base/comparison. If no supported reconciliation exists, report
that exact boundary rather than hand-editing generated state or replacing an owner.

## Non-Goals

This policy does not:

- replace typed v2 lifecycle routing
- replace issue cards or closeout truth
- permit tracked work on `main`
- make chat memory authoritative
- solve all future polis governance or non-software guild occupancy rules
