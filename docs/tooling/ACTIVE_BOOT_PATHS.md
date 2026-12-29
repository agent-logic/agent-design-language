> Runtime source paths and in-tree build commands below are historical references after ADL #1223. Current execution requires the separately qualified Runtime owner; retaining this document does not qualify the original procedure.

# Active boot paths

> **Which process:** the C-SDLC v3 commands and rules on this page are only for the issues that were
> started on v3 and finish there. Every other issue uses `tools/csdlc`.
> [AGENTS.md](../../AGENTS.md#which-process-an-issue-uses) says which issue uses which.

This table is the current subsystem map. It separates lifecycle authority from
ADL product commands and Runtime processes; the presence of several Rust
binaries does not imply several C-SDLC control planes.

| Subsystem | Ordinary entrypoint | Installed/generated location | Source owner | Selector or configuration authority | Classification |
|---|---|---|---|---|---|
| Issue process of every other issue (C-SDLC v4) | `tools/csdlc` | `.git/csdlc-tool` | [csdlc](https://github.com/agent-logic/csdlc) | the version in `tools/csdlc` and the cards on GitHub | active for all issues that do not finish on v3 |
| C-SDLC issue preparation, binding, editing, validation, diagnosis, scheduling, and eligibility | `.adl/bin/native-v3/csdlc <route> --request <file>` | authenticated repository launcher: `.adl/bin/native-v3/csdlc`; canonical stable install destination: `.adl/bin/csdlc` | Cognitive-SDLC owner repository | authenticated installed owner package, repository binding, lifecycle evidence and worktree registration | active lifecycle authority |
| C-SDLC review, GitHub issue/PR operations, publication, finish, and cleanup | `.adl/bin/native-v3/csdlc review`, `github-issue`, `github-pr`, `publish`, `finish`, and `clean` | authenticated repository launcher: `.adl/bin/native-v3/csdlc`; canonical stable install destination: `.adl/bin/csdlc` | Cognitive-SDLC owner repository | the same installed package and binding plus exact-head remote or terminal evidence | active lifecycle authority |
| ADL language/compiler CLI | `adl` | `.adl/bin/adl` | `adl/src/main.rs` and `adl/src/cli/` | ADL source/configuration supplied to the requested product command | product surface, not C-SDLC authority |
| Polis service and Runtime API control | `csm runtime-v3 <route>` | `.adl/runtime-v3/current/bin/csm` for the permanent Wuji installation; `.adl/bin/csm` for generated developer tooling | `adl/src/bin/csm.rs` and `adl/src/cli/csm_runtime_v3_cmd.rs` | the active Runtime init/configuration file and service-manager state described by the [Runtime source runbook](https://github.com/agent-logic/agent-logic-runtime/blob/0c5b129decab8ab71738e19967c46d39b5f4afad/docs/tooling/START_CSM_RUNBOOK.md) | product/runtime control surface, not C-SDLC authority |
| Runtime Guardian | started and supervised by the `csm runtime-v3` service path | `.adl/runtime-v3/current/bin/adl-runtime-guardian` | `adl-runtime/src/bin/adl-runtime-guardian.rs` | Runtime init file, service-manager environment, and Guardian supervision contract | product/runtime process |
| Runtime kernel and HTTPS/WSS API | started by Guardian; not an independent lifecycle route | `.adl/runtime-v3/current/bin/adl-runtime-kernel` | `adl-runtime-kernel/src/bin/adl-runtime-kernel.rs` | Runtime init file plus kernel-owned authenticated API and state configuration | product/runtime process |
| Retained C-SDLC v2 | no ordinary entrypoint | `.adl/bin/csdlc-v2/` when deliberately installed for an approved exception | `csdlc-v2/` | explicit operator-authorized rollback or bounded transition-remediation contract only | retained rollback/transition-only source |
| Historical wrappers, notices, fixtures, and review packets | no executable current route | historical tracked paths only | their source-time owners | immutable source-time context | historical evidence |

## Lifecycle invariant

`ordinary_lifecycle_entrypoint: .adl/bin/native-v3/csdlc`

For the issues that finish on v3, native C-SDLC v3 is the only ordinary lifecycle path. A missing or stale
selector, receipt, exact-head proof, or reconciliation suspends authority; it
does not authorize fallback to v2. Retained v2 may be invoked only after the
explicit exception named above. Historical examples remain evidence and must
not be followed as current instructions.

## Installation and verification

The authenticated repository launcher is generated at
`.adl/bin/native-v3/csdlc`. The native v3 installation and cutover contracts
write the stable installed artifact only to `.adl/bin/csdlc`; these are two
locations for the same lifecycle owner, not two authorities. Verify provenance
before use. ADL product owner binaries are installed separately by
`adl/tools/install_owner_binaries.sh`; that script does not grant C-SDLC
authority. The permanent Runtime installation is governed by
[the Runtime source runbook](https://github.com/agent-logic/agent-logic-runtime/blob/0c5b129decab8ab71738e19967c46d39b5f4afad/docs/tooling/START_CSM_RUNBOOK.md).
This source-custody link does not verify an installed artifact or a live service.

The focused authority contract is:

```sh
cargo test --manifest-path csdlc-v3/Cargo.toml --test command_manifest
```

It verifies the canonical selector, actual native v3 help, this denominator,
the source paths above, and rejection of stale ordinary-v2 guidance while
allowing explicitly labelled rollback and historical text.
