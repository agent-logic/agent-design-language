#!/usr/bin/env bash
set -euo pipefail
# PVF: exact tracked report/metric reproduction, governance inputs and tamper fixtures.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
exec cargo test --locked --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --test first_proof
