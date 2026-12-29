# ADL Agent Guidelines

## Applicability

The issue process and workstation policy below govern Agent Logic maintainers
and managed agent sessions. External contributors use the public
[fork-and-PR workflow](CONTRIBUTING.md#external-contributors); they do not need
private owner tools, cards or the maintainer worktree root. Maintainers
perform internal admission and delivery. General scope, evidence and code-quality
rules still apply to contributed changes. This distinction does not relax the
process for internal agents.

## Repository scope after the split

This repository owns public ADL language/contracts and CLI dispatch. Runtime,
CodeFriend and Cognitive-SDLC implementations and their validation belong to
separate owners; see [the repository map](docs/REPOSITORIES.md). Do not restore
private source or require sibling checkouts to validate public-only changes.
Historical milestone and review records retain their original scope.

This file is the repository-local operating contract for coding agents working in ADL.

## Which process an issue uses

Look at the issue first. It uses one of two processes, and never both.

- **Issues that were started on C-SDLC v3 finish on v3.** These are #1352, and those
  of #1304 to #1313, the end of v0.93.2, that are still open. Follow
  [the rules for them](docs/csdlc-v3/ISSUES_STARTED_ON_V3.md).
- **Every other issue uses `tools/csdlc`** (C-SDLC v4), as described below. This includes old
  issues that nobody has started, and the issues of v0.93.3 and later milestones. An issue that
  was only prepared on v3, and never got a branch or a worktree there, was not started. #1226 is
  one. Leave its v3 records in `.git/csdlc-v3` alone.

This list is complete. No issue joins it, so do not prepare or bind another one with v3. If an
issue that is not on it has a worktree with v3 cards in `.csdlc/issues`, or was closed on v3 and
is open again, stop and ask the owner.
A branch with the number of an issue in its name proves nothing, because the repository before
this one used the same numbers.

Some documents and milestone plans still ask for native `prepare`, `bind`, `review`, `publish`,
`finish` or `clean`, for an issue-bound goal, or for card editor skills. That is v3. For an
issue that uses `tools/csdlc`, this file takes their place. Their acceptance criteria, evidence
and approvals still hold.

## Core Principles

These are the four behavioral principles at the center of this file.

1. Think before coding.
   - Understand the goal, the acceptance surface, and the smallest safe change
     before editing.
2. Simplicity first.
   - Prefer the simplest truthful solution over cleverness, abstraction churn,
     or framework theater.
3. Make surgical changes.
   - Change only the files and behavior needed for the issue you are working
     on.
4. Stay goal-driven.
   - Keep work tied to the issue outcome, not to adjacent cleanup or tempting
     side quests.

## New issues: csdlc

Use only `tools/csdlc`. It runs the version of
[csdlc](https://github.com/agent-logic/csdlc) that this repository uses. The first run builds
it, which needs `cargo` with Rust 1.92 or newer, and `gh` with read access to that private repository. Do not use
another program called `csdlc`, such as the one in `.adl/bin`, or a skill that was written for
v3. They belong to the issues that finish on v3.

**This repository is public, and so are the cards.** `tools/csdlc` saves all cards on GitHub,
where everyone can read them: the plan, the progress, the results of the checks, the reviews and
the outcome. Keep credentials, account numbers, private paths and private product details out of
the cards, the answers of reviewers and the output of checks. Put work that has to be described with such
details into the private repository that owns it.

```sh
# A private folder for the answers, here called DIR.
mktemp -d
# Worktree, branch and plan for issue 7. The commands after this one run in that worktree.
tools/csdlc start 7 --cards DIR/plan.json
# Run the checks, and open a pull request.
CSDLC_AGENT='NAME' CSDLC_MODEL='MODEL' tools/csdlc check
# Save the progress, and prepare the four reviewers in a new folder.
tools/csdlc review --cards DIR/progress.json --into DIR/reviewers
# Save the answers. The command before this one prints it for all four.
tools/csdlc review correctness --from DIR/reviewers/correctness/answer.json --reviewer 'NAME' --model 'MODEL'
# Merge, and record the outcome.
tools/csdlc deliver --cards DIR/outcome.json
# Look at what a milestone did, and what is still in the way of its end.
tools/csdlc close 'v0.93.3'
```

The words in capitals are yours to fill in. Give your own name and model each time you run
`check`. Without `CSDLC_AGENT`, the record can name the person whose Git settings you use as
the one who did the work.

In the issue's worktree, `tools/csdlc status` names the next step at any time. Elsewhere, add
the issue's number. `tools/csdlc help cards` lists the fields of the cards, and shows a plan
and every later answer as JSON files to copy, for exactly the version that runs here. Keep
these files in DIR and outside the worktree, because `check` stops at a file that is not
committed.

- One issue, one branch from the latest `main`, one pull request. Merge it as soon as it is
  ready, and do not stack changes.
- `start` leaves the checkout alone. It creates the worktree in
  `agent-design-language-worktrees` beside the checkout, on a branch that begins with
  `csdlc/`. Never do issue work in the primary checkout, and leave the worktrees of others
  alone. If the checkout does not have `tools/csdlc` yet, run `start` from a new detached
  worktree: `git fetch origin && git worktree add --detach <folder> origin/main`.
- `check` runs only what the plan names, and opens a draft pull request. Plan the smallest
  checks that prove each acceptance criterion, as under "Validation Expectations". For a check
  with a test filter, set `expect`, because a filter that matches nothing can pass too.
- Where Cargo is set to build every folder in one place, `check` and the briefs of the
  reviewers use folders of their own. For a Cargo command that you run by hand in a worktree,
  set `CARGO_TARGET_DIR` to the folder that `check` names, for that one command. Otherwise a
  test can pass on code that was built from another worktree.
- After a passing `check`, first try to break each acceptance criterion yourself, as it is
  worded. Each review that blocks costs a round.
- Four reviewers who did none of the work each take one perspective: correctness, security,
  adversarial and policy. All four and CI must pass on the same commit. When no reviewer
  blocks, fix at once only what must not wait. Put the other findings into one new issue called
  "Minor findings of #7", with the number of yours, and name it in the answer to each finding.
- `deliver` merges. Do not merge by hand, because nothing then checks that the reviews and CI
  passed on that commit. CI skips the jobs that a change does not need. Then the first
  `deliver` marks the pull request ready and stops, and CI runs once more. Run `deliver` again
  when it has passed.
- GitHub can refuse a push that would publish a private email address, and `check` pushes only
  after all checks have run. So unless `git config user.email` already shows a GitHub no-reply
  address, take one from the account that `gh` uses, for each command that commits or merges:
  `EMAIL=$(gh api user --jq '"\(.id)+\(.login)@users.noreply.github.com"') &&
  GIT_AUTHOR_EMAIL=$EMAIL GIT_COMMITTER_EMAIL=$EMAIL git commit`. An amended commit keeps its old
  author address unless you add `--reset-author`. Do not set the address with `git config` in a
  worktree, because that changes the whole checkout.
- Once `tools/csdlc status` says that the issue is complete, remove its worktree from outside it:
  `git -C <checkout> worktree remove <worktree>`. Git deletes ignored files in it without asking,
  so first move out any that are still needed. If Git refuses because of other files, look at
  them instead of forcing it.
- `tools/csdlc` counts the time and tokens itself, from the logs that Claude Code and Codex
  keep on this machine. Only counts and times go into the cards, never text.
- To go on with an issue that was last worked on elsewhere, run
  `tools/csdlc start 7 --take-over`. If csdlc refuses cards with a field that it does not
  know, merge `origin/main` into the branch, which brings the newer version.
- `tools/csdlc close 'TITLE'` only looks at a milestone. With `--into DIR/report.md`, it also
  writes its report to that new file and closes the milestone, so use that only when the owner
  asks for it. It refuses while an issue or a pull request of the milestone is open, or while CI
  on main fails or still runs. The `ci` workflow does not run on main here, so also look at the
  checks of the last pull requests. It makes no tag, release or deployment, and does not check the
  milestone's own checklist, which still holds. v0.93.2 ends on v3, with #1312.
- Ask the owner before a release, before a change to who has access, and when the reviewers
  disagree. A decision that is known at the start belongs in the SIP card.

### The four reviewers

The agent that does the work starts four sub-agents for the reviews. This file asks for that
explicitly, for every issue. Any agent that can run commands can review.

- `tools/csdlc review --into DIR/reviewers` makes a copy of the commit and a brief for each
  one, and prints a line for each. Start each one without your conversation, and give it only
  its line. For the next round, name another new folder, such as `DIR/reviewers-2`.
- If fewer than four can run at a time, start the others as soon as one has finished.
  If Codex has `close_agent`, close the finished one first.
- When the output asks for two models, name another model for at least one reviewer. Record
  the model that really reviewed. If you cannot choose a second one, stop and tell the owner.
- After a fix, all four review the new commit. Answer their findings in `srp.resolutions` of
  `DIR/progress.json` first.

In Claude Code, use the Agent tool. In Codex, use `spawn_agent`, with `fork_turns` set to
`none` if it has that setting, because it otherwise passes on your conversation. With some
models, Codex offers no `model` setting there, and all reviewers then use yours. For a high
risk change, that is the moment to stop and tell the owner, who can start one reviewer in a
session with another model.

### In a sandbox

csdlc needs the network for GitHub, and must write to two folders outside the files of this
checkout: `.git`, and `agent-design-language-worktrees` beside the checkout. A sandbox may also
refuse writes to `~/.cargo` and `~/.rustup`. So the owner first runs `tools/csdlc status 1`
once outside it, and again when its version here changes. That builds the tool, even though it
then says that issue 1 was not started. Before every run outside the sandbox, the owner first
looks for changes in `.git/config` and `.git/hooks`, and then uses a clean checkout of main,
reads the changes to the script and deletes `.git/csdlc-tool`, because an agent can have
edited them all. Where Cargo's own settings put its target folder
outside the checkout, set `CARGO_TARGET_DIR` to a folder that the agent may write to.

Codex keeps `.git` read-only, also inside a folder that it may write to. Only the owner
decides whether to change that. It lets the agent change the hooks and settings of Git, which
run with all rights of the owner, and read the sign-in of `gh`. An agent that is refused asks,
and does not change its own permissions or look for a way around them.

## Credentials and accounts

- Keep secrets out of files, cards, logs, pull requests and command output. Never print, copy,
  commit or expose a token, also not the contents of a token file, a dump of the environment,
  or the body of a request or an answer with sensitive content.
- Without the owner's word for that exact step, do not force a push or another operation, merge
  past a failed rule with administrator rights, change permissions, security settings or
  credentials, delete or change things in bulk, or administer another repository.
- Provider credentials, when available, may also be sourced from
  operator-approved files outside the repo under `$HOME/keys/`. Do not scan,
  print, copy, commit, or expose that directory or file contents. Map the
  approved source into the expected provider environment variable only for
  the command that needs it, such as `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`,
  or `DEEPSEEK_API_KEY`. For provider-specific names such as Gemini/Google,
  follow the active provider setup docs instead of assuming aliases, and
  prefer those docs when preparing reusable local environment files.
- AWS work for ADL must default to the Agent Logic business AWS account, not
  the operator's personal/default AWS account. Use the approved business
  profile `agent-logic-admin` for AWS billing checks, runtime experiments,
  SSM, CodeBuild, SNS, EC2/Spot, storage, and other ADL-related AWS work.
  Before relying on AWS account state, verify that the profile resolves to
  the approved Agent Logic business account rather than recording a static
  account identifier in repo policy.
  Personal/default profiles such as `default` or legacy user profiles may be
  used only when the operator explicitly authorizes a bounded task against a
  personal account. Do not print, copy, commit, or expose AWS credentials or
  credential-file contents.

## Repository-specific working style

- ADL is deterministic by design. Do not introduce hidden state, undeclared
  side effects, or review-hostile magic.
- Treat model/tool output as governed work, not free authority.
- Keep milestone claims, proof claims, and review claims evidence-bound.
- Prefer repo-relative paths in artifacts and records.
- Do not silently widen issue scope.
- For process liveness or port checks, use the permission-safe helper instead
  of broad host process scans: `adl process status --pid-file <path> --json`,
  `adl process status --pid <pid> --json`, or
  `adl process status --port <port> --json`. See
  `docs/tooling/PERMISSION_SAFE_PROCESS_STATUS.md`. Do not use `ps aux`,
  `ps -ef`, broad `pgrep`, or broad `lsof` dumps as normal workflow control.
- New tests must be PVF-classifiable at authoring time. When adding a new test
  surface, make lane class, proof role, determinism posture, resource profile,
  and release-gate status explicit in the same issue/PR through the tracked
  manifest, inventory, or tightly-coupled proof packet.
- Keep tests boring. Do not push shard mechanics, CI/release-mode branching, or
  hidden routing policy down into ordinary test logic; that belongs in manifests,
  runners, and policy docs.
- Treat observability as part of workflow truth, not optional garnish. When a
  change touches workflow control-plane paths, runtime/provider execution,
  watchdog behavior, or machine-readable command output, record the relevant
  logging policy and proof in the issue artifacts.
- Preserve the current logging channel contract unless the issue explicitly
  changes it:
  - machine-readable payloads belong on stdout
  - human-oriented `adl_event` observability belongs on stderr by default
  - compatibility redirection such as `ADL_OBSERVABILITY_STDERR=0` and
    `ADL_OBSERVABILITY_LOG=<path>` must be documented truthfully when used
- Do not claim OpenTelemetry, runtime/provider correlation, heartbeat coverage,
  or JSON-safe observability beyond what the tracked proofs actually establish.

## Validation Expectations

- Run the smallest proving validation that matches the issue's outcome type.
- Do not skip required proof just because the change is small.
- Do not run broad validation reflexively when focused proof is enough.
- Separate local preflight proof from CI integration proof. Local records must
  say what ran locally, what is deferred to GitHub CI, and why that deferral is
  safe for the touched surface.
- For public ADL CLI surfaces, use `bash tools/public_adl/run_cli_ci.sh`.
  Private owner validation belongs to the separately qualified Runtime,
  CodeFriend, or C-SDLC repository lane; the retired ADL owner aggregate is
  not a current validation route.
- Keep review records and output cards truthful about what was and was not run.
- Docs-only and policy-only PVF work should prefer focused docs/path/contract/
  guardrail proof unless tracked runtime behavior changed.
- Logging- or observability-affecting work should also record the smallest
  proving checks for:
  - stdout/stderr separation when machine-readable output is involved
  - redaction and path hygiene for emitted log lines or durable log artifacts
  - compatibility-log behavior when `ADL_OBSERVABILITY_LOG` or quiet-stderr
    mode is part of the claimed workflow

## Review rules

- Findings come before summary.
- Fixes should stay within the issue's scope unless the operator explicitly
  widens it.
- If review uncovers a separate problem, open or route a follow-on issue
  instead of hiding new scope inside the current one.

## Non-Goals For This File

This root `AGENTS.md` is intentionally compact.

It is not:

- the full milestone manual
- a replacement for skill docs
- a substitute for issue cards
- the final word on nested package-specific agent guidance

## Source Baseline Used

Last reviewed: 2026-06-19.

This file was shaped from the OpenAI/source baselines named by `#2986`, plus
ADL-specific workflow policy:

- issue-named OpenAI `agents.md` GitHub baseline:
  `https://github.com/openai/agents.md`
- official OpenAI guide for `AGENTS.md` in Codex:
  `https://developers.openai.com/codex/guides/agents-md`
- practical OpenAI repository example:
  `https://github.com/openai/openai-cookbook/blob/main/AGENTS.md`
- broader open-format companion reference:
  `https://agents.md/`
- ADL's conductor, worktree, review, and closeout discipline
- ADL's shared GitHub token resolver and permission-safe process-status helper

The issue named the GitHub `openai/agents.md` baseline explicitly. That
repository now routes into the broader `agents.md` effort, so this file keeps
both the issue-named GitHub source and the live `agents.md` reference visible
for traceability.
