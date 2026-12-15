#!/usr/bin/env bash
set -euo pipefail
# PVF: actual public source and synthetic line/cluster metadata; no refactor claim.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec cargo test --locked --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --test module_navigability
