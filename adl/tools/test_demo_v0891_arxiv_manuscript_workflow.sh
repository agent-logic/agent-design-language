#!/usr/bin/env bash
set -euo pipefail
# PVF: retained packet reproduction/source integrity; no drafting or submission.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec cargo test --locked --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --test arxiv_workflow
