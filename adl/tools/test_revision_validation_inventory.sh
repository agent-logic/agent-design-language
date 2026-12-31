#!/usr/bin/env bash
set -euo pipefail
# PVF: local Git/transcript/metadata integrity and snapshot safety; no project build.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec cargo test --locked --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --test revision_inventory
