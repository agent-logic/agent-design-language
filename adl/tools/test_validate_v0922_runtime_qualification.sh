#!/usr/bin/env bash
set -euo pipefail
# PVF: isolated synthetic admission metadata; no providers or model services.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec cargo test --locked --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --test runtime_qualification
