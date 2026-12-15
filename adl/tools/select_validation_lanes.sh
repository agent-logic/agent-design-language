#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec cargo run --locked --quiet --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --bin adl-public-contracts -- validation-selector --repo-root "$ROOT" "$@"
