#!/usr/bin/env bash
set -euo pipefail
# PVF: native status fixtures plus the unchanged real historical four-check gate.
# Synthetic validator success is not acceptance of the retained historical map.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cargo test --locked --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --test quality_gate_status
REPORT_DIR="$(mktemp -d "${TMPDIR:-/tmp}/adl-quality-gate-source.XXXXXX")"
if ADL_V0913_QUALITY_GATE_ONLY_CHECKS=quality_gate_doc_surface,quality_gate_packet_surface,demo_coverage_surface,demo_matrix_wp11_row \
   ADL_V0913_QUALITY_GATE_RUN_HEAVY=0 ADL_V0913_QUALITY_GATE_INSPECT_ONLY=0 ADL_V0913_QUALITY_GATE_FORCE_FAIL_CHECKS= \
   bash "$ROOT/adl/tools/demo_v0913_quality_gate.sh" "$REPORT_DIR"; then
  rm -rf -- "$REPORT_DIR"
else
  status=$?
  echo "Historical four-check gate did not pass; evidence retained: $REPORT_DIR" >&2
  exit "$status"
fi
