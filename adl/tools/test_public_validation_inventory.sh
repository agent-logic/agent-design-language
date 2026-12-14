#!/usr/bin/env bash
set -euo pipefail
# PVF: public lexical/surface metadata only; retired Runtime source suite stays retired.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec cargo test --locked --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --test validation_inventory
