#!/usr/bin/env bash
set -euo pipefail
# PVF: isolated metadata regressions followed by the real retained-packet gate.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cargo test --locked --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --test demo_coverage
exec bash "$ROOT/adl/tools/validate_v092_demo_proof_coverage.sh" --root "$ROOT"
