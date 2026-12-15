# Public native delivery, interpreter limits and retained source custody

## Status

Proposed documentation of the required ADL #1352 boundary under #1429. #1352 remains open and was explicitly deferred to v0.93.3. Its predecessor deliveries and source inventory do not establish interpreter-free platform acceptance. No new language budget, exception or implementation permission is selected here; the existing zero-file exception policy is recorded below.

## Context

Public ADL owns language/contracts and CLI dispatch after private owners were split. Historical execution sources and evidence remain valuable, but requiring sibling private repositories or restoring obsolete interpreters would undermine independent public use. Linguist percentages and renamed or embedded payloads cannot prove removal.

## Decision proposed for recording

Preserve the public behavior and exact source-retirement custody contract while implementing required supported behavior natively. Normal public build, CI, package/install and validation must not require project access to Ruby or Python. No tracked executable Ruby, disguised payload, fallback download or interpreter wrapper is accepted as a workaround. The existing approved Python exception budget is zero files. Any later exception requires an explicit exact path/count, owner, purpose, sunset and operator acceptance; unlisted or expired exceptions refuse. This record approves no exception.

The final guard must inspect extensions, executable shebangs, shell-inline code, subprocess launches, Rust adapters and maintained distribution contents while distinguishing immutable documentary references. Reconcile all predecessor dispositions and retain original identity/evidence rather than hiding historical residue with ignore or language attributes. Public validation remains independent of private owner checkout availability.

## Alternatives and rationale

Changing Linguist classification reports presentation, not execution dependencies. Deleting source before its owned successor is proved loses evidence and behavior. Restoring private implementation to make public tests pass reverses repository ownership. Native supported implementations plus explicit historical custody preserve the public boundary while making remaining acceptance measurable.

## Consequences, compatibility and rollback

Documentation cannot certify zero interpreter dependence from lexical counts. Exact supported environments must execute normal public lanes without interpreter availability; missing platform proof remains a blocker. Rollback preserves source identities, custody and supported behavior; it does not re-enable obsolete operational authority or erase failed acceptance runs. Owner #48 retains implementation responsibility; this documentation does not duplicate it.

## Supersession and ownership

Complements accepted ADR0052 modular execution and ADR0043 binary taxonomy. No accepted historical record is superseded. ADL #1275 adapter reconciliation applies existing native lifecycle and repository ownership rather than creating another authority owner; ADR0086/0087 and current authority documentation continue to govern.

## Source evidence

- [ADL #1352](https://github.com/agent-logic/agent-design-language/issues/1352), full source-retirement requirements and operator deferral, observed through gh on 2026-12-01.
- [Public source-retirement contract](https://github.com/agent-logic/agent-design-language/blob/ab00bc0a0535864d09693eeda8e00bfad37ef040/tools/source_retirement/README.md) and native validator tree at the same revision.
- [ADL #1275](https://github.com/agent-logic/agent-design-language/issues/1275), scoped post-split adapters and native bootstrap/reconciliation obligations; closed state does not establish every future installation.
- [Repository map](https://github.com/agent-logic/agent-design-language/blob/ab00bc0a0535864d09693eeda8e00bfad37ef040/docs/REPOSITORIES.md).

## Validation and approval boundary

Issue requirements and source paths inspected; no language guard, build, package, platform proof or native lifecycle repair executed. Exact implementation/review/installed evidence remains #1352 work. This proposed ADR records its required boundary, not completion or newly approved exceptions. Independent decision/source comparison remains required before completeness.

## Existing zero-exception policy and unfinished execution

The [cleanup inventory contract](https://github.com/agent-logic/agent-design-language/blob/11fc8cafbccca6d897ad28318bf26b92b182337c/docs/language-cleanup/README.md) explicitly selects a **zero-file** Python exception budget. Its [machine inventory](https://github.com/agent-logic/agent-design-language/blob/11fc8cafbccca6d897ad28318bf26b92b182337c/docs/language-cleanup/inventory.json) preserves that policy independently of later source counts. No missing future exception decision is permission to retain an interpreter prerequisite.

[Utility delivery #1351](https://github.com/agent-logic/agent-design-language/blob/11fc8cafbccca6d897ad28318bf26b92b182337c/docs/language-cleanup/UTILITY_DELIVERY.md) is explicitly an operator-requested checkpoint, not full cleanup or exception approval. Its 27-file Python count is historical. This audit's bound source tree has 26 tracked .py paths and no .rb paths; this lexical observation proves neither execution dependence nor interpreter-free compliance. It changes no approved exception budget and authorizes no deletion. Owner #48 still owns the actual remaining utility/inline-interpreter dispositions, recurrence guard and platform proof under #1352.

The selected policy is documented as Proposed ADR coverage even while implementation and qualification remain unfinished. A later nonzero exception or changed supported execution boundary requires an explicit owner/operator decision and corresponding ADR update; it cannot be inferred from a checkpoint merge or a passing inventory check.
