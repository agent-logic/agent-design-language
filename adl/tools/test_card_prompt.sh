#!/usr/bin/env bash
set -euo pipefail

# Original v2 command/Gate2/Gate4 assertions retain their independent owner/historical
# dispositions. This script proves local wrapper absence/schema guards only.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

if [[ -e adl/tools/card_prompt.sh ]]; then
  echo "assertion failed: sunset card-prompt wrapper was restored" >&2
  exit 1
fi

# The active registry owns the template version; retained v2 history does not pin it.
cargo run --locked --quiet --manifest-path "$ROOT_DIR/tools/public_contracts/Cargo.toml" --bin adl-public-contracts -- prompt-schemas --active-registry >/dev/null
test ! -f csdlc-v2/operator/skills/csdlc-v2-card-editor/SKILL.md

echo "PASS: retained local wrapper absence/schema guards only; no native edit, validation, or lifecycle equivalence claimed"
