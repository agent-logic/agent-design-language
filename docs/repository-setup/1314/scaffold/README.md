# atec

Private Agent Logic coding repository, initialized under
[ADL #1314](https://github.com/agent-logic/agent-design-language/issues/1314).

Product requirements and the implementation language have not been selected.
This initial scaffold provides contribution guidance and repository hygiene
checks; it does not implement an application.

## Start contributing

Clone `https://github.com/agent-logic/atec.git` into `/Volumes/FastWork/atec`.
Keep issue worktrees under `/Volumes/FastWork/atec-worktrees` and all local
build outputs and scratch on FastWork. Read [CONTRIBUTING.md](CONTRIBUTING.md),
[AGENTS.md](AGENTS.md), and [SECURITY.md](SECURITY.md) before making changes.

The bootstrap check requires Git and Python 3.9 or later, with no third-party
packages:

```sh
rustc --edition=2021 tools/check_repository.rs -o .git/check-repository && .git/check-repository
git diff --check
```

GitHub Actions runs the same repository hygiene check on pull requests and
pushes to `main`. Add stack-specific builds and meaningful behavioral tests
with the first implementation issue. Select requirements, language, tooling,
and licensing explicitly before introducing dependencies or distributing code.
