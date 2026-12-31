#!/usr/bin/env bash
set -euo pipefail
# PVF: deterministic fixture report, negative inputs and CLI contracts; no workloads.
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec cargo test --locked --manifest-path "$ROOT_DIR/tools/public_contracts/Cargo.toml" --test ccc
