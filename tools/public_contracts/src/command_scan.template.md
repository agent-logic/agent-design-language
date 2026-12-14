# Active Command Reference Scan

Historical baseline: issue #3735; its v0.91.5 snapshot remains unchanged.
Status: generated_scan_report

## Summary

This report implements the `#3628` active-bundle scan gate for the
toolkit-simplification sprint. It scans the current repo surfaces for
legacy command-family references and classifies matching command-family
hits as `active`, `historical`, or `unknown` using the path classes
defined for shim-cut review.

Deletion or fail-closed shim cuts remain blocked while any relevant
`active` or `unknown` references remain unrouted.

## Generation Command

```bash
bash adl/tools/generate_active_command_reference_scan.sh
bash adl/tools/generate_active_command_reference_scan.sh --check
```

## Scan Inputs

- `AGENTS.md`
- `docs/templates/`
- `adl/tools/skills/`
- `docs/planning/`
- `docs/milestones/v0.91.5/`
- `.adl/v0.91.5/tasks/`
- `.adl/v0.91.5/bodies/`
- `.adl/cards/`
- `adl/tools/`

## Unique Evidence Totals

- `active`: {{ACTIVE}}
- `historical`: {{HISTORICAL}}
- `unknown`: {{UNKNOWN}}

## Command Family Hit Totals

| Command family | Active | Historical | Unknown |
| --- | --- | --- | --- |
{{FAMILIES}}
## Findings

| Command reference | Path | Line | Class | Required action before deletion | Preferred owner | Evidence excerpt |
| --- | --- | --- | --- | --- | --- | --- |
{{FINDINGS}}
## Deletion Recommendation

- Do not delete or fail-close any scanned command family while `active` findings remain.
- Route every `unknown` finding through a bounded follow-on before compatibility removal.
- Treat `historical` findings as readability evidence, not as executable dependencies.

## Known Classification Rules

- `AGENTS.md`, prompt templates, skills, planning docs, open issue bodies, and task bundles classify as `active`.
- `adl/tools/` scripts and active validation/demo helpers classify as `active` unless a later issue carves out an explicit historical-fixture rule.
- `docs/milestones/v0.91.5/review/` and older closed-milestone evidence classify as `historical`.
- `docs/milestones/v0.91.5/` outside review packets and `.adl/cards/` classify as `unknown` until a later issue narrows them further.
- Unique evidence totals count one row per path/line/class; command-family hit totals may overlap when one source line names multiple legacy families.

## Non-Claims

- This issue does not delete any compatibility shim.
- This issue does not rewrite historical records solely to remove old command strings.
- This issue does not claim every `unknown` reference is unsafe; it only routes them for future review.
