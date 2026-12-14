# Native language recurrence guard boundaries

ADL #1352 remains incomplete. Passing focused recurrence fixtures is not final
whole-tree, package, CI, installation or supported-platform acceptance. The Python
exception budget remains zero; native process classifications are not permission
to retain executable interpreter source.

The Bash source route uses tree-sitter-bash 0.25.1. It examines actual command
names and execution boundaries instead of treating ordinary quoted arguments as
commands. Rust and JavaScript retain their native syntax-tree routes. Historical
Markdown/data text remains inert, while executable interpreter shebangs still
refuse regardless of filename.

Bash fixtures cover escaped/concatenated/encoded or unresolved executable names;
explicit wrappers, aliases and path bindings; eval and shell command strings;
stdin pipeline/heredoc modes; find execution vectors; generated interpreter
shebangs; and opaque base64 decoder boundaries. Unknown dynamic targets, relevant
wrapper operands, source payloads and unsupported syntax refuse classification.
A known shell consumes its heredoc as executable source; a quoted heredoc passed
to a data writer remains data. Unquoted command substitutions still execute and
are inspected. First-line interpreter shebang payloads are separately refused.

The focused suite has 13 native groups and passes under interpreter denial.
Independent findings concerning shell stdin modes and dynamic/static find
execution operands were fixed and regression-covered. Nesting/source bounds
refuse rather than silently omitting inspection. These are representative
recurrence checks, not a complete proof of arbitrary shell program behavior.

The exact source audit at `07ffcbf6609072a9d9c9c0df63c8b3c7aa906c5f`, before the
Bash syntax-tree change, refused 206 candidates: 68 dynamic native callbacks,
134 lexical launch matches, two interpreter source files and their two shebangs.
Those matches included inert test text; they were not all proven executable
launches. No final acceptance was inferred. Remaining work includes actual source
obligations, bounded native callback classification, embedded evaluation
boundaries, maintained-package reconciliation and exact-head platform proof.
