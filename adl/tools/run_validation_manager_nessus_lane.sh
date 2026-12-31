#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
MANAGER="$ROOT/adl/tools/validation_manager.sh"

CHANGED_FILES=""
BASE="origin/main"
HEAD="HEAD"
INCLUDE_WORKING_TREE=false
REMOTE_COMMAND=""
REMOTE_ARTIFACT_DIR=""
REMOTE_GIT_REF=""
REPORT_OUT=""
BUILD_ACTION_LOG_DIR=""
RUN=false
JSON=false

usage() {
  cat <<'USAGE'
Usage:
  adl/tools/run_validation_manager_nessus_lane.sh [--changed-files <path> | --include-working-tree] [options]

Options:
  --changed-files <path>       Changed-file list used by the validation manager.
  --base <ref>                 Base ref when --changed-files is not supplied.
  --head <ref>                 Head ref when --changed-files is not supplied.
  --include-working-tree       Select lanes from the current working tree.
  --remote-command <command>   Explicit command for Nessus. Defaults to the single selected local lane command.
  --remote-artifact-dir <dir>  Local directory for fetched Nessus summary and log bundle.
  --remote-git-ref <ref>       Git ref checked out by the Nessus runner.
  --report-out <path>          Write validation-manager JSON report.
  --build-action-log-dir <dir> Write manager action logs to the selected directory.
  --run                        Execute the selected Nessus lane.
  --json                       Print JSON instead of text.
  -h, --help                   Show this help.
USAGE
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --changed-files)
      CHANGED_FILES="${2:-}"
      shift 2
      ;;
    --base)
      BASE="${2:-}"
      shift 2
      ;;
    --head)
      HEAD="${2:-}"
      shift 2
      ;;
    --include-working-tree)
      INCLUDE_WORKING_TREE=true
      shift
      ;;
    --remote-command)
      REMOTE_COMMAND="${2:-}"
      shift 2
      ;;
    --remote-artifact-dir)
      REMOTE_ARTIFACT_DIR="${2:-}"
      shift 2
      ;;
    --remote-git-ref)
      REMOTE_GIT_REF="${2:-}"
      shift 2
      ;;
    --report-out)
      REPORT_OUT="${2:-}"
      shift 2
      ;;
    --build-action-log-dir)
      BUILD_ACTION_LOG_DIR="${2:-}"
      shift 2
      ;;
    --run)
      RUN=true
      shift
      ;;
    --json)
      JSON=true
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "run_validation_manager_nessus_lane: unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if [[ -n "$CHANGED_FILES" && "$INCLUDE_WORKING_TREE" == true ]]; then
  echo "run_validation_manager_nessus_lane: use either --changed-files or --include-working-tree, not both" >&2
  exit 2
fi

selector_args=()
if [[ -n "$CHANGED_FILES" ]]; then
  selector_args+=(--changed-files "$CHANGED_FILES")
elif [[ "$INCLUDE_WORKING_TREE" == true ]]; then
  selector_args+=(--include-working-tree)
else
  selector_args+=(--base "$BASE" --head "$HEAD")
fi

tmpdir="$(mktemp -d "${TMPDIR:-/tmp}/adl-validation-manager-nessus.XXXXXX")"
trap 'rm -rf "$tmpdir"' EXIT

if [[ -n "$REMOTE_GIT_REF" ]]; then
  export ADL_NESSUS_REMOTE_GIT_REF="$REMOTE_GIT_REF"
fi

if [[ -z "$REMOTE_COMMAND" ]]; then
  profile_path="$tmpdir/profile.json"
  "$MANAGER" "${selector_args[@]}" --json >"$profile_path"
  REMOTE_COMMAND="$(cargo run --locked --quiet --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --bin adl-public-contracts -- nessus-lane-data selected "$profile_path"
)"
  # The exact public batch runs the complete public source scope and consumes
  # no changed-file input. Keep the original rewrite/refusal for filtered lanes.
  if [[ -n "$CHANGED_FILES" && "$REMOTE_COMMAND" != "bash adl/tools/batched_checks.sh" ]]; then
    REMOTE_COMMAND="$(cargo run --locked --quiet --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --bin adl-public-contracts -- nessus-lane-data rewrite "$REMOTE_COMMAND" "$CHANGED_FILES"
)"
  fi
fi

manager_args=("${selector_args[@]}" --remote-runner nessus --remote-command "$REMOTE_COMMAND")
if [[ -n "$REMOTE_ARTIFACT_DIR" ]]; then
  manager_args+=(--remote-artifact-dir "$REMOTE_ARTIFACT_DIR")
fi
if [[ -n "$REPORT_OUT" ]]; then
  manager_args+=(--report-out "$REPORT_OUT")
fi
if [[ -n "$BUILD_ACTION_LOG_DIR" ]]; then
  manager_args+=(--build-action-log-dir "$BUILD_ACTION_LOG_DIR")
fi
if [[ "$RUN" == true ]]; then
  manager_args+=(--run)
fi
if [[ "$JSON" == true ]]; then
  manager_args+=(--json)
fi

exec "$MANAGER" "${manager_args[@]}"
