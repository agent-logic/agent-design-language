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

The focused suite has 27 native groups and passes under interpreter denial.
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

Node inline (`-e`/`--eval`, print, attached and repeated short options) and
stdin/heredoc JavaScript payloads are inspected as JavaScript. Positional data
after `--` is not code. Interactive stdin remains a source boundary even when
inline code is also present. Preload/import/loader boundaries and unsupported
Node execution options refuse pending classification.

Known global eval/Function calls and simple aliases inspect literal source;
unknown bodies refuse. Mixed evaluator aliases preserve every possible source
argument position. Known evaluator call/apply/bind methods and escaped method
references explicitly require review. Ordinary strings and unrelated object
methods remain inert. JavaScript inspection bounds source to 8 MiB, syntax depth
to 256, nodes to 500,000, embedded evaluation to 16 and alias closure to 16 passes;
exceeding a bound refuses. This is not whole-program JavaScript equivalence.

A shared basename matcher covers interpreter versions, free-threaded Python,
known interpreter-dependent launchers and executable paths containing spaces.
Independent findings concerning attached/exact Node options and evaluator-method
dispatch were fixed and regression-covered. Rust command chains and JavaScript
process calls now preserve complete argument order: shell source operands are
inspected as code, while ordinary data and shell `$0` arguments remain data.
Rust argument reset and grouped receivers are modeled, including independent
nested commands in argument expressions. JavaScript exec/execSync shell strings
are distinguished from spawn/execFile vectors, including import/CommonJS aliases.
Shell-enabled or unresolved Node process options and unclassified interpreter
stdin require review.

Rust import/type aliases retain known Command constructor identity, including
grouped and qualified-self constructors and parenthesized alias types. Known
constructor references escaping into callable values require classification;
the guard does not assume their later arguments are safe. Alias collection is
conservative across scopes: shadowing can require review and never grants an
exemption. Unrelated File aliases, comments and historical strings remain inert.
Known builder escapes through local/assignment/struct-field stores, aggregate
wrappers, function arguments, block tails, returns, closures and match arms
require classification. Field/index projection bases and index expressions do
not erase that boundary. Terminal execution results remain data, including
chained unwrap/error propagation and aggregate projections. Independent review
closed the projection-base bypass; all 26 groups and strict Clippy passed.
Macro expansion and general name resolution remain classification obligations;
these fixtures do not establish their acceptance. This is bounded syntax
analysis, not general Rust equivalence.

Rust macro token trees now receive bounded native inspection. Known Command or
collected alias identifiers require classification even inside nested macro
definitions or invocations; literal tokens and comments remain inert. There is
no invocation-name exemption, so a shadowable `stringify!` name cannot hide a
process reference. A refusal is not a claim that the macro executes Ruby.
Raw constructor, alias and argument-method identifiers retain their normal
identities. The iterative token walk refuses above 500,000 tokens or 256 group
levels. One additional unit group checks the limits with small fixtures; it and
all 27 integration groups pass under interpreter denial and strict Clippy.
Procedural expansion, synthesized names, generated includes and general name
resolution remain unresolved; no whole-program or platform proof is inferred.

Sixteen eager process launches in native regression tests now use ordinary Rust
statements before their assertions. Argument vectors, working directories,
ordering, expected codes and all assertions remain unchanged. This exposes
execution to AST inspection rather than exempting opaque macro tokens. Dynamic
targets still require classification; no native callback waiver is introduced.

Workflow YAML is parsed by execution field: job/step run payloads are inspected
under known Bash/sh/zsh shells, including inherited defaults. Documentary name,
env and with scalars remain data. Unsupported/dynamic shells, unknown runner
defaults, reusable workflows, container/service images, and known Python/Ruby
setup actions require review. Malformed jobs/steps refuse. The classifier does
not establish transitive safety of arbitrary external actions or PowerShell/cmd
semantics. No full-tree or platform acceptance is claimed here.

Known child-process namespace and API references, assignments and static
destructuring aliases retain shell/direct execution kinds through a bounded
16-pass closure. Structured CommonJS selection preserves whitespace/comments;
grouped calls use the same reference resolver. Dynamic process properties and
call/apply/bind method dispatch require review. Foreign-module and documentary
strings remain inert. This covers bounded known aliases, not arbitrary higher-
order JavaScript execution or uninspected module dependency behavior.

The Ubuntu tooling job requires the fixture suite followed by the full-tree
`language-guard`, with no conditional or continue-on-error waiver. Both normal
public CLI and five-package scripts invoke the same guard before metadata,
schema or package work. Four workflow groups and four public helper groups pass
under interpreter denial; fake-Cargo regressions retain the schema-distribution
step and all fifteen package commands and prove a guard refusal stops both
entrypoints before toolchain/build work.

The actual entrypoints currently refuse the unresolved tree with exit 2. This
is enforced blocking, not a green CI or downstream build/install result. The
older exact-head macOS component packet predates this full-tree gate and must
not be treated as current candidate acceptance.

Qualification now shares the guard library directly: it checks a clean tracked
source snapshot before creating output, then checks every unpacked public
package before consumer compilation. Verification independently rechecks source
and hash-matched archive contents and requires source plus all five package
markers. Artifact inspection is bounded to 64 MiB and 100,000 members per tar.
The existing five-package, eight-consumer, five-negative and 21/23 UTS
denominators and macOS sandbox are retained. Current source refusal blocks this
qualification path; no new positive installed proof is claimed.

Package inspection keeps non-executable documentation as data while checking
all source extensions and interpreter headers. CommonJS `.cjs` uses the JS
parser; unsupported cmd/PowerShell script types require review. Opaque ELF,
thin/fat Mach-O (both fat widths), and PE signatures require inspection even
when renamed or non-executable. No opaque executable is classified as proven
Ruby merely from its container signature.


The tracked-source Rust guard can classify a direct integration-test launch of
`::std::env!("CARGO_BIN_EXE_name")` as a declared Cargo target. This requires
explicit, contained binary/test declarations with automatic discovery disabled;
the manifest model runs no Cargo subprocess. Unknown manifests, build scripts,
conditional targets, source reuse, include macros and namespace ambiguity retain
refusal. Direct sources omitted from the declarations also refuse classification.
The CI-contract manifest enumerates the same twelve targets as before this change.

This classification establishes a source declaration only: it does not authenticate
compiler output or executable bytes, prove availability, or qualify a platform.
Context-free and unpacked-package checks still refuse the dynamic expression.
Interpreter names, shell arguments, nested launches and stored builders retain
their existing checks. Local-contract fixtures are deterministic source/refusal
proof, with bounded local manifest and Git reads and no candidate execution;
installed and CI integration acceptance remain separate gates.
