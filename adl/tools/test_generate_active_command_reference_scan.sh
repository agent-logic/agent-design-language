#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"
bash adl/tools/generate_active_command_reference_scan.sh --self-test

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT
cat >"$tmpdir/AGENTS.md" <<'EOF'
owner_skill: workflow-conductor
Route the selected issue after readiness through the workflow_conductor owner.
VALIDATOR="$ROOT/adl/tools/validate_structured_prompt.sh"
EOF
if bash adl/tools/generate_active_command_reference_scan.sh --check --fixture-root "$tmpdir" >/dev/null 2>&1; then
  echo "active fixture unexpectedly passed" >&2
  exit 1
fi
for separator in ';' '.' ',' '—'; do
  printf 'Do not use pr.sh%s invoke workflow-conductor for the next issue.\n' "$separator" >"$tmpdir/AGENTS.md"
  if bash adl/tools/generate_active_command_reference_scan.sh --check --fixture-root "$tmpdir" >/dev/null 2>&1; then
    echo "mixed prohibition/active fixture unexpectedly passed for separator: $separator" >&2
    exit 1
  fi
done
cat >"$tmpdir/AGENTS.md" <<'EOF'
The workflow-conductor route is retired and must not be used.
[[ ! -e "$ROOT/adl/tools/review_card_surface.sh" ]]
EOF
bash adl/tools/generate_active_command_reference_scan.sh --check --fixture-root "$tmpdir"
bash adl/tools/generate_active_command_reference_scan.sh --check
echo "active command reference scan check-only gate: ok"
