#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

# Local metadata only. Remote pre-toolchain execution remains a separate port.
portable_plan_field() {
  printf '%s' "$PORTABLE_PLAN" | cargo run --locked --quiet \
    --manifest-path "$ROOT_DIR/tools/public_contracts/Cargo.toml" \
    --bin adl-public-contracts -- nessus-lane-data portable-field "$1"
}

usage() {
  cat <<'EOF'
Usage:
  adl/tools/run_nessus_remote_validation.sh --command <shell-command> [options]

Options:
  --command <shell-command>        Command to run inside the remote ADL checkout. Required.
  --portable-request <path>       Portable request JSON; mutually exclusive with --command.
  --portable-runner <path>        adl-remote-validation binary for portable requests.
  --executor <ssh|local>           Execution transport. Defaults to ssh. local is for bounded contract tests.
  --host <host>                    Remote host. Defaults to nessus.local.
  --ssh-user <user>                SSH login user. Defaults to danie.
  --wsl-user <user>                WSL Linux user. Defaults to root.
  --remote-root <path>             Remote workspace root. Defaults to /root/adl-remote-runner.
  --repo-url <url>                 Git remote used to materialize/refresh the checkout.
  --git-ref <ref>                  Git ref to fetch and check out. Defaults to origin/main.
  --run-id <id>                    Deterministic run id. Defaults to UTC timestamp.
  --local-artifact-dir <path>      Optional local artifact directory for fetched summary + log tarball.
  --summary-name <name>            Remote summary filename. Defaults to summary.json.
  --remote-data-helper <path>      Pre-existing qualified native guest data helper.
  --remote-data-helper-sha256 <hex> Exact SHA-256 of that helper artifact.
  --builder-image <image>          Optional ADL builder image used to execute the command.
  --builder-runtime <auto|docker|podman>
                                   Container runtime for --builder-image. Defaults to auto.
  --builder-pull-policy <missing|always|never>
                                   Pull behavior for --builder-image. Defaults to missing.
                                   Use never for preloaded local tags.
  --help                           Show this help.

Environment overrides:
  ADL_NESSUS_REMOTE_EXECUTOR
  ADL_NESSUS_DATA_HELPER
  ADL_NESSUS_DATA_HELPER_SHA256
  ADL_NESSUS_REMOTE_HOST
  ADL_NESSUS_REMOTE_SSH_USER
  ADL_NESSUS_REMOTE_WSL_USER
  ADL_NESSUS_REMOTE_ROOT
  ADL_NESSUS_REMOTE_REPO_URL
  ADL_NESSUS_REMOTE_GIT_REF
  ADL_NESSUS_REMOTE_ARTIFACT_DIR
  ADL_NESSUS_BUILDER_IMAGE
  ADL_NESSUS_BUILDER_RUNTIME
  ADL_NESSUS_BUILDER_PULL_POLICY
  ADL_NESSUS_APT_SOURCES_LIST
  ADL_NESSUS_APT_KUBERNETES_LIST
  SSH_BIN
EOF
}

timestamp_id() {
  date -u +"%Y%m%d-%H%M%S"
}

quote_remote_single() {
  printf "%s" "$1" | sed "s/'/'\"'\"'/g"
}

COMMAND_STRING=""
COMMAND_EXPLICIT=false
PORTABLE_REQUEST=""
PORTABLE_RUNNER="${ADL_REMOTE_VALIDATION_BIN:-}"
PORTABLE_EXPECTED_REVISION=""
PORTABLE_CPU_CORES=""
PORTABLE_MEMORY_MIB=""
PORTABLE_TIMEOUT_SECONDS=""
PORTABLE_CANCELLATION_FILE=""
PORTABLE_FALLBACK="disabled"
EXECUTOR="${ADL_NESSUS_REMOTE_EXECUTOR:-ssh}"
HOST="${ADL_NESSUS_REMOTE_HOST:-nessus.local}"
SSH_USER="${ADL_NESSUS_REMOTE_SSH_USER:-danie}"
WSL_USER="${ADL_NESSUS_REMOTE_WSL_USER:-root}"
REMOTE_ROOT="${ADL_NESSUS_REMOTE_ROOT:-/root/adl-remote-runner}"
REPO_URL="${ADL_NESSUS_REMOTE_REPO_URL:-https://github.com/agent-logic/agent-design-language.git}"
GIT_REF="${ADL_NESSUS_REMOTE_GIT_REF:-origin/main}"
RUN_ID=""
LOCAL_ARTIFACT_DIR="${ADL_NESSUS_REMOTE_ARTIFACT_DIR:-}"
SUMMARY_NAME="summary.json"
BUILDER_IMAGE="${ADL_NESSUS_BUILDER_IMAGE:-}"
BUILDER_RUNTIME="${ADL_NESSUS_BUILDER_RUNTIME:-auto}"
BUILDER_PULL_POLICY="${ADL_NESSUS_BUILDER_PULL_POLICY:-missing}"
SSH_BIN="${SSH_BIN:-ssh}"
REMOTE_DATA_HELPER="${ADL_NESSUS_DATA_HELPER:-}"
REMOTE_DATA_HELPER_SHA256="${ADL_NESSUS_DATA_HELPER_SHA256:-}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --command)
      COMMAND_STRING="${2:-}"
      COMMAND_EXPLICIT=true
      shift 2
      ;;
    --portable-request)
      PORTABLE_REQUEST="${2:-}"
      shift 2
      ;;
    --portable-runner)
      PORTABLE_RUNNER="${2:-}"
      shift 2
      ;;
    --remote-data-helper)
      REMOTE_DATA_HELPER="${2:-}"
      shift 2
      ;;
    --remote-data-helper-sha256)
      REMOTE_DATA_HELPER_SHA256="${2:-}"
      shift 2
      ;;
    --executor)
      EXECUTOR="${2:-}"
      shift 2
      ;;
    --host)
      HOST="${2:-}"
      shift 2
      ;;
    --ssh-user)
      SSH_USER="${2:-}"
      shift 2
      ;;
    --wsl-user)
      WSL_USER="${2:-}"
      shift 2
      ;;
    --remote-root)
      REMOTE_ROOT="${2:-}"
      shift 2
      ;;
    --repo-url)
      REPO_URL="${2:-}"
      shift 2
      ;;
    --git-ref)
      GIT_REF="${2:-}"
      shift 2
      ;;
    --run-id)
      RUN_ID="${2:-}"
      shift 2
      ;;
    --local-artifact-dir)
      LOCAL_ARTIFACT_DIR="${2:-}"
      shift 2
      ;;
    --summary-name)
      SUMMARY_NAME="${2:-}"
      shift 2
      ;;
    --builder-image)
      BUILDER_IMAGE="${2:-}"
      shift 2
      ;;
    --builder-runtime)
      BUILDER_RUNTIME="${2:-}"
      shift 2
      ;;
    --builder-pull-policy)
      BUILDER_PULL_POLICY="${2:-}"
      shift 2
      ;;
    --help)
      usage
      exit 0
      ;;
    *)
      echo "run_nessus_remote_validation: unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if [[ -n "$PORTABLE_REQUEST" ]]; then
  if [[ "$COMMAND_EXPLICIT" == true ]]; then
    echo "run_nessus_remote_validation: --portable-request and --command are mutually exclusive" >&2
    exit 2
  fi
  if [[ ! -x "$PORTABLE_RUNNER" ]]; then
    echo "run_nessus_remote_validation: portable runner is missing or not executable" >&2
    exit 2
  fi
  PORTABLE_PLAN="$($PORTABLE_RUNNER adapter-plan nessus "$PORTABLE_REQUEST")" || {
    echo "run_nessus_remote_validation: portable request was rejected" >&2
    exit 2
  }
  COMMAND_STRING="$(portable_plan_field shell_command)"
  GIT_REF="$(portable_plan_field source_ref)"
  PORTABLE_EXPECTED_REVISION="$(portable_plan_field revision)"
  PORTABLE_CPU_CORES="$(portable_plan_field cpu_cores)"
  PORTABLE_MEMORY_MIB="$(portable_plan_field memory_mib)"
  PORTABLE_TIMEOUT_SECONDS="$(portable_plan_field timeout_seconds)"
  PORTABLE_CANCELLATION_FILE="$(portable_plan_field cancellation_file)"
  PORTABLE_FALLBACK="$(portable_plan_field fallback)"
fi

if [[ -z "$COMMAND_STRING" ]]; then
  echo "run_nessus_remote_validation: --command or --portable-request is required" >&2
  usage >&2
  exit 2
fi

if [[ "$EXECUTOR" != "ssh" && "$EXECUTOR" != "local" ]]; then
  echo "run_nessus_remote_validation: unsupported --executor '$EXECUTOR' (expected ssh or local)" >&2
  exit 2
fi

if [[ "$BUILDER_RUNTIME" != "auto" && "$BUILDER_RUNTIME" != "docker" && "$BUILDER_RUNTIME" != "podman" ]]; then
  echo "run_nessus_remote_validation: unsupported --builder-runtime '$BUILDER_RUNTIME' (expected auto, docker, or podman)" >&2
  exit 2
fi

if [[ "$BUILDER_PULL_POLICY" != "missing" && "$BUILDER_PULL_POLICY" != "always" && "$BUILDER_PULL_POLICY" != "never" ]]; then
  echo "run_nessus_remote_validation: unsupported --builder-pull-policy '$BUILDER_PULL_POLICY' (expected missing, always, or never)" >&2
  exit 2
fi

if [[ "$REMOTE_DATA_HELPER" != /* || "$REMOTE_DATA_HELPER" == *$'\n'* || "$REMOTE_DATA_HELPER" == *\\* ||
      ! "$REMOTE_DATA_HELPER_SHA256" =~ ^[0-9a-f]{64}$ ]]; then
  echo "run_nessus_remote_validation: select an absolute qualified native data helper and exact SHA-256" >&2
  exit 2
fi

if [[ -z "$RUN_ID" ]]; then
  RUN_ID="$(timestamp_id)"
fi

if [[ -n "$PORTABLE_CANCELLATION_FILE" && -e "$ROOT_DIR/$PORTABLE_CANCELLATION_FILE" ]]; then
  echo "run_nessus_remote_validation: cancellation requested before remote execution" >&2
  exit 130
fi

COMMAND_B64="$(printf "%s" "$COMMAND_STRING" | base64 | tr -d '\n')"
TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/adl-nessus-remote-validation.XXXXXX")"
REMOTE_SCRIPT="$TMP_DIR/remote_runner.sh"
trap 'rm -rf "$TMP_DIR"' EXIT

cat >"$REMOTE_SCRIPT" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail

REMOTE_ROOT="$1"
REPO_URL="$2"
GIT_REF="$3"
RUN_ID="$4"
COMMAND_B64="$5"
SUMMARY_NAME="$6"
BUILDER_IMAGE="$7"
BUILDER_RUNTIME="$8"
BUILDER_PULL_POLICY="$9"
REQUIRED_CPU_CORES="${10}"
REQUIRED_MEMORY_MIB="${11}"
TIMEOUT_SECONDS="${12}"
EXPECTED_REVISION="${13}"
REMOTE_NATIVE_HELPER="${14}"
REMOTE_NATIVE_HELPER_SHA256="${15}"
EXECUTION_KIND="${16}"
RUN_ROOT_OWNED=false
APT_SOURCES_LIST="${ADL_NESSUS_APT_SOURCES_LIST:-/etc/apt/sources.list}"
APT_KUBERNETES_LIST="${ADL_NESSUS_APT_KUBERNETES_LIST:-/etc/apt/sources.list.d/kubernetes.list}"
COMMAND_STRING="$(printf '%s' "$COMMAND_B64" | base64 -d)"
RUN_ROOT="$REMOTE_ROOT/transient/$RUN_ID"
PUBLISH_ROOT="$REMOTE_ROOT/logs/$RUN_ID"
REPO_DIR="$REMOTE_ROOT/agent-design-language"
CACHE_ROOT="$REMOTE_ROOT/cache"
TARGET_DIR="$CACHE_ROOT/target"
SCCACHE_DIR="$CACHE_ROOT/sccache"
SUMMARY_PATH="$PUBLISH_ROOT/$SUMMARY_NAME"
WINDOWS_IDENTITY_FILE="$RUN_ROOT/windows-identity.txt"
WSL_IDENTITY_FILE="$RUN_ROOT/wsl-identity.txt"
STATUS="failed"
FAILURE_CLASS="validation"
RESOLVED_COMMIT="unknown"
COMMAND_EXIT=1
COMMAND_PID=""
ACTIVE_CONTAINER_NAME=""
COMMAND_CLEANUP_ATTEMPTED=false
COMMAND_CLEANUP_COMPLETE=false
RESOLVED_BUILDER_RUNTIME="none"
BUILDER_IMAGE_LOCAL_PRESENT=false
BUILDER_IMAGE_PULL_ATTEMPTED=false
APT_MASKED=false
HASHICORP_MASKED=false
KUBERNETES_BACKUP=""
SOURCES_BACKUP=""
START_EPOCH="$(date +%s)"
START_ISO="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
CANCELLATION_MARKER="$RUN_ROOT/cancel.request"
TIMEOUT_MARKER="$RUN_ROOT/timeout.request"
RUNNER_PID_FILE="$RUN_ROOT/runner.pid"


restore_apt_sources() {
  local restore_failed=false
  if [[ -n "$KUBERNETES_BACKUP" && -f "$KUBERNETES_BACKUP" ]]; then
    mv "$KUBERNETES_BACKUP" "$APT_KUBERNETES_LIST" || restore_failed=true
  fi
  if [[ -n "$SOURCES_BACKUP" && -f "$SOURCES_BACKUP" ]]; then
    mv "$SOURCES_BACKUP" "$APT_SOURCES_LIST" || restore_failed=true
  fi
  [[ "$restore_failed" == false ]]
}

write_summary() {
  local exit_code="$1"
  local end_epoch elapsed end_iso
  end_epoch="$(date +%s)"
  elapsed="$((end_epoch - START_EPOCH))"
  end_iso="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  "$REMOTE_NATIVE_HELPER" nessus-lane-data write-summary \
    "$SUMMARY_PATH" "$RUN_ID" "$STATUS" "$exit_code" "$START_ISO" "$end_iso" "$elapsed" \
    "$REPO_URL" "$GIT_REF" "$RESOLVED_COMMIT" "$COMMAND_STRING" "$REMOTE_ROOT" "$PUBLISH_ROOT" \
    "$REPO_DIR" "$TARGET_DIR" "$SCCACHE_DIR" "$BUILDER_IMAGE" "$BUILDER_RUNTIME" "$RESOLVED_BUILDER_RUNTIME" \
    "$BUILDER_PULL_POLICY" "$BUILDER_IMAGE_LOCAL_PRESENT" "$BUILDER_IMAGE_PULL_ATTEMPTED" \
    "$APT_SOURCES_LIST" "$APT_KUBERNETES_LIST" "$FAILURE_CLASS" \
    "$COMMAND_CLEANUP_ATTEMPTED" "$COMMAND_CLEANUP_COMPLETE"
}

terminate_active_command() {
  COMMAND_CLEANUP_ATTEMPTED=true
  local container_cleanup_complete=true
  if [[ -n "$ACTIVE_CONTAINER_NAME" ]]; then
    "$RESOLVED_BUILDER_RUNTIME" rm -f "$ACTIVE_CONTAINER_NAME" >/dev/null 2>&1 || container_cleanup_complete=false
  fi
  if [[ -n "$COMMAND_PID" ]] && kill -0 "$COMMAND_PID" 2>/dev/null; then
    kill -TERM -- "-$COMMAND_PID" 2>/dev/null || kill -TERM "$COMMAND_PID" 2>/dev/null || true
    for _ in $(seq 1 50); do
      kill -0 "$COMMAND_PID" 2>/dev/null || break
      sleep 0.1
    done
    if kill -0 "$COMMAND_PID" 2>/dev/null; then
      kill -KILL -- "-$COMMAND_PID" 2>/dev/null || kill -KILL "$COMMAND_PID" 2>/dev/null || true
    fi
    wait "$COMMAND_PID" 2>/dev/null || true
  fi
  if { [[ -z "$COMMAND_PID" ]] || ! kill -0 "$COMMAND_PID" 2>/dev/null; } && \
    [[ "$container_cleanup_complete" == true ]]; then
    COMMAND_CLEANUP_COMPLETE=true
  fi
}

handle_control_signal() {
  if [[ -e "$TIMEOUT_MARKER" ]]; then
    STATUS="timed_out"
    FAILURE_CLASS="timeout"
    COMMAND_EXIT=124
  else
    STATUS="cancelled"
    FAILURE_CLASS="cancelled"
    COMMAND_EXIT=130
  fi
  terminate_active_command
  exit "$COMMAND_EXIT"
}

redact_retained_logs() {
  "$REMOTE_NATIVE_HELPER" nessus-bootstrap redact-logs "$RUN_ROOT"
}

finish() {
  local exit_code="$1" metadata_ok=true
  trap - EXIT
  set +e
  # Never touch a colliding or unowned original run directory.
  if [[ "$RUN_ROOT_OWNED" != true ]]; then
    (( exit_code != 0 )) || exit_code=2
    exit "$exit_code"
  fi
  if [[ -z "$BUILDER_IMAGE" ]] && command -v sccache >/dev/null 2>&1; then
    sccache --show-stats >"$RUN_ROOT/sccache-stats.log" 2>&1
  fi
  if ! restore_apt_sources; then
    metadata_ok=false
    echo "APT restoration failed; private backups retained" >&2
    if (( exit_code == 0 )); then STATUS=failed; FAILURE_CLASS=apt_restoration; exit_code=1; fi
  fi
  # A failed restore retains byte-exact private configuration backups.
  if [[ "$metadata_ok" == true ]] && ! redact_retained_logs; then
    metadata_ok=false
    echo "native remote log redaction failed; private run data retained" >&2
    if (( exit_code == 0 )); then STATUS=failed; FAILURE_CLASS=redaction; exit_code=1; fi
  fi
  if ! mkdir -m 700 -p "$PUBLISH_ROOT"; then
    metadata_ok=false
    echo "remote publication directory creation failed; private run data retained" >&2
    if (( exit_code == 0 )); then STATUS=failed; FAILURE_CLASS=artifact_publication; exit_code=1; fi
  fi
  if [[ "$metadata_ok" == true ]]; then
    if ! "$REMOTE_NATIVE_HELPER" nessus-lane-data publish-logs "$RUN_ROOT" "$PUBLISH_ROOT"; then
      metadata_ok=false
      echo "native remote log publication failed; private run data retained" >&2
      if (( exit_code == 0 )); then STATUS=failed; FAILURE_CLASS=artifact_publication; exit_code=1; fi
    fi
  fi
  if ! write_summary "$exit_code"; then
    metadata_ok=false
    echo "native remote summary failed; private run data retained" >&2
    (( exit_code != 0 )) || exit_code=1
  fi
  if [[ "$metadata_ok" == true && ( -z "$COMMAND_PID" || "$COMMAND_CLEANUP_COMPLETE" == true ) ]]; then
    rm -rf "$RUN_ROOT"
  fi
  exit "$exit_code"
}

verify_native_helper() {
  local candidate="$REMOTE_NATIVE_HELPER" owner mode actual probe
  [[ -f "$candidate" && -x "$candidate" && ! -L "$candidate" ]] || return 2
  while :; do
    [[ ! -L "$candidate" ]] || return 2
    if [[ "$EXECUTION_KIND" == local && "$(uname -s)" == Darwin ]]; then
      read -r owner mode <<<"$(stat -f '%u %Lp' "$candidate")"
    else
      read -r owner mode <<<"$(stat -c '%u %a' "$candidate")"
    fi
    [[ "$owner" == 0 || "$owner" == "$(id -u)" ]] || return 2
    [[ "$mode" =~ ^[0-7]{3,4}$ ]] || return 2
    if (( (8#$mode & 0022) != 0 )); then
      # Explicit local fixtures may use the OS's root-owned sticky scratch parent.
      [[ "$EXECUTION_KIND" == local && "$owner" == 0 ]] && (( (8#$mode & 01000) != 0 )) || return 2
    fi
    [[ "$candidate" != / ]] || break
    candidate="$(dirname "$candidate")"
  done
  if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "$REMOTE_NATIVE_HELPER")"
  elif [[ "$EXECUTION_KIND" == local ]] && command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "$REMOTE_NATIVE_HELPER")"
  else return 2
  fi
  [[ "${actual%% *}" == "$REMOTE_NATIVE_HELPER_SHA256" ]] || return 2
  case "$(od -An -tx1 -N4 "$REMOTE_NATIVE_HELPER" | tr -d ' \n')" in
    7f454c46) ;;
    cffaedfe|cefaedfe|feedfacf|feedface|cafebabe|bebafeca|cafebabf|bfbafeca) [[ "$EXECUTION_KIND" == local ]] || return 2 ;;
    *) return 2 ;;
  esac
  command -v timeout >/dev/null 2>&1 || return 2
  probe="$(timeout 5 "$REMOTE_NATIVE_HELPER" nessus-bootstrap protocol)" || return 2
  [[ "$probe" == adl.nessus.bootstrap_data.v1 ]] || return 2
}

if ! verify_native_helper; then
  echo "native guest data helper identity or protocol refused before run effects" >&2
  exit 2
fi
# Helper bytes/path must remain stable; hostile privileged or same-UID writers
# are outside the selected-artifact custody contract. No install/download occurs.
[[ ! -e "$RUN_ROOT" && ! -e "$PUBLISH_ROOT" ]] || { echo "original run path already exists; no replay" >&2; exit 2; }

trap 'finish $?' EXIT
trap 'handle_control_signal' TERM INT HUP

umask 077
mkdir -p "$REMOTE_ROOT/transient" "$CACHE_ROOT" "$TARGET_DIR" "$SCCACHE_DIR"
mkdir -m 700 "$RUN_ROOT"
RUN_ROOT_OWNED=true
printf '%s\n' "$$" >"$RUNNER_PID_FILE"

if [[ -n "$REQUIRED_CPU_CORES" ]]; then
  if command -v nproc >/dev/null 2>&1; then
    AVAILABLE_CPU="$(nproc)"
  else
    AVAILABLE_CPU="$(getconf _NPROCESSORS_ONLN)"
  fi
  if [[ -r /proc/meminfo ]]; then
    AVAILABLE_MEMORY_MIB="$(awk '/MemTotal:/ { print int($2 / 1024) }' /proc/meminfo)"
  else
    AVAILABLE_MEMORY_MIB="$("$REMOTE_NATIVE_HELPER" nessus-bootstrap memory-mib)"
  fi
  if (( AVAILABLE_CPU < REQUIRED_CPU_CORES || AVAILABLE_MEMORY_MIB < REQUIRED_MEMORY_MIB )); then
    echo "remote machine does not satisfy portable CPU/memory request" >&2
    exit 2
  fi
fi


printf '%s\n' "${ADL_NESSUS_WINDOWS_IDENTITY:-unknown}" >"$WINDOWS_IDENTITY_FILE"
whoami >"$WSL_IDENTITY_FILE"
{
  echo "whoami=$(whoami)"
  echo "uname=$(uname -s)"
  echo "kernel=$(uname -r)"
  if command -v nproc >/dev/null 2>&1; then
    echo "cpus=$(nproc)"
  fi
  if command -v free >/dev/null 2>&1; then
    free -h
  fi
} >"$RUN_ROOT/host-facts.log" 2>&1

if [[ -f "$HOME/.cargo/env" ]]; then
  # Non-login WSL shells need the Cargo toolchain path restored explicitly.
  # The proven interactive path already had rust/cargo/sccache available.
  # The wrapper preserves that truth for automation without assuming systemwide
  # installation.
  # shellcheck disable=SC1090
  . "$HOME/.cargo/env"
fi

command -v git >/dev/null 2>&1

resolve_builder_runtime() {
  if [[ -z "$BUILDER_IMAGE" ]]; then
    RESOLVED_BUILDER_RUNTIME="none"
    return 0
  fi
  if [[ "$BUILDER_RUNTIME" == "docker" || "$BUILDER_RUNTIME" == "podman" ]]; then
    command -v "$BUILDER_RUNTIME" >/dev/null 2>&1
    RESOLVED_BUILDER_RUNTIME="$BUILDER_RUNTIME"
    return 0
  fi
  if command -v docker >/dev/null 2>&1; then
    RESOLVED_BUILDER_RUNTIME="docker"
    return 0
  fi
  if command -v podman >/dev/null 2>&1; then
    RESOLVED_BUILDER_RUNTIME="podman"
    return 0
  fi
  echo "ADL builder image requested but neither docker nor podman is available" >&2
  return 2
}

run_in_builder_image() {
  local command="$1"
  if [[ -n "$ACTIVE_CONTAINER_NAME" ]]; then
    "$RESOLVED_BUILDER_RUNTIME" run --rm --name "$ACTIVE_CONTAINER_NAME" \
      -v "$REPO_DIR:/workspace" \
      -v "$TARGET_DIR:/workspace/target" \
      -v "$SCCACHE_DIR:/cache/sccache" \
      -e CARGO_TARGET_DIR=/workspace/target \
      -e SCCACHE_DIR=/cache/sccache \
      -e RUSTC_WRAPPER=sccache \
      -w /workspace \
      "$BUILDER_IMAGE" \
      "$command"
    return
  fi
  "$RESOLVED_BUILDER_RUNTIME" run --rm \
    -v "$REPO_DIR:/workspace" \
    -v "$TARGET_DIR:/workspace/target" \
    -v "$SCCACHE_DIR:/cache/sccache" \
    -e CARGO_TARGET_DIR=/workspace/target \
    -e SCCACHE_DIR=/cache/sccache \
    -e RUSTC_WRAPPER=sccache \
    -w /workspace \
    "$BUILDER_IMAGE" \
    "$command"
}

ensure_builder_image_available() {
  if [[ -z "$BUILDER_IMAGE" ]]; then
    return 0
  fi

  if "$RESOLVED_BUILDER_RUNTIME" image inspect "$BUILDER_IMAGE" >/dev/null 2>&1; then
    BUILDER_IMAGE_LOCAL_PRESENT=true
  fi

  case "$BUILDER_PULL_POLICY" in
    never)
      if [[ "$BUILDER_IMAGE_LOCAL_PRESENT" == true ]]; then
        printf 'skipped: builder pull policy never and image already present\n' >"$RUN_ROOT/builder-image-pull.log"
        return 0
      fi
      printf 'failed: builder pull policy never and image not present locally: %s\n' "$BUILDER_IMAGE" >"$RUN_ROOT/builder-image-pull.log"
      echo "ADL builder image '$BUILDER_IMAGE' is not present locally and builder pull policy is never" >&2
      return 2
      ;;
    always)
      BUILDER_IMAGE_PULL_ATTEMPTED=true
      "$RESOLVED_BUILDER_RUNTIME" pull "$BUILDER_IMAGE" >"$RUN_ROOT/builder-image-pull.log" 2>&1
      ;;
    missing)
      if [[ "$BUILDER_IMAGE_LOCAL_PRESENT" == true ]]; then
        printf 'skipped: builder image already present locally\n' >"$RUN_ROOT/builder-image-pull.log"
      else
        BUILDER_IMAGE_PULL_ATTEMPTED=true
        "$RESOLVED_BUILDER_RUNTIME" pull "$BUILDER_IMAGE" >"$RUN_ROOT/builder-image-pull.log" 2>&1
      fi
      ;;
  esac

  if "$RESOLVED_BUILDER_RUNTIME" image inspect "$BUILDER_IMAGE" >/dev/null 2>&1; then
    BUILDER_IMAGE_LOCAL_PRESENT=true
  fi
}

preflight_raw_host_command() {
  if [[ -n "$BUILDER_IMAGE" ]]; then
    return 0
  fi
  if [[ ( "$COMMAND_STRING" == *"nextest"* || "$COMMAND_STRING" == *"run_pr_fast_test_lane.sh"* ) ]] \
    && ! cargo nextest --version >/dev/null 2>&1; then
    printf 'failed: command requires cargo nextest but raw host lacks cargo-nextest; set ADL_NESSUS_BUILDER_IMAGE or install cargo-nextest\n' >"$RUN_ROOT/preflight.log"
    echo "run_nessus_remote_validation: command requires cargo nextest but raw host lacks cargo-nextest; set ADL_NESSUS_BUILDER_IMAGE or install cargo-nextest" >&2
    return 2
  fi
}

resolve_builder_runtime
if [[ -n "$BUILDER_IMAGE" ]]; then
  ensure_builder_image_available
  run_in_builder_image "rustc --version" >"$RUN_ROOT/rustc-version.log" 2>&1
  run_in_builder_image "cargo --version" >"$RUN_ROOT/cargo-version.log" 2>&1
  run_in_builder_image "cargo nextest --version" >"$RUN_ROOT/nextest-version.log" 2>&1
  run_in_builder_image "sccache --version" >"$RUN_ROOT/sccache-version.log" 2>&1
  run_in_builder_image "sccache --zero-stats >/dev/null 2>&1 || true" >/dev/null 2>&1 || true
else
  command -v rustc >/dev/null 2>&1
  command -v cargo >/dev/null 2>&1
  command -v sccache >/dev/null 2>&1

  rustc --version >"$RUN_ROOT/rustc-version.log" 2>&1
  cargo --version >"$RUN_ROOT/cargo-version.log" 2>&1
  preflight_raw_host_command
  sccache --version >"$RUN_ROOT/sccache-version.log" 2>&1
  sccache --zero-stats >/dev/null 2>&1 || true
fi

if [[ -z "$BUILDER_IMAGE" ]]; then
  if [[ -f "$APT_KUBERNETES_LIST" ]]; then
    KUBERNETES_BACKUP="$RUN_ROOT/kubernetes.list.backup"
    mv "$APT_KUBERNETES_LIST" "$KUBERNETES_BACKUP"
    APT_MASKED=true
  fi
  if [[ -f "$APT_SOURCES_LIST" ]] && grep -q 'apt.releases.hashicorp.com' "$APT_SOURCES_LIST"; then
    SOURCES_BACKUP="$RUN_ROOT/sources.list.backup"
    cp "$APT_SOURCES_LIST" "$SOURCES_BACKUP"
    "$REMOTE_NATIVE_HELPER" nessus-bootstrap mask-apt-text <"$APT_SOURCES_LIST" >"$RUN_ROOT/masked-sources.list"
    cat "$RUN_ROOT/masked-sources.list" >"$APT_SOURCES_LIST"
    HASHICORP_MASKED=true
  fi
  apt-get update >"$RUN_ROOT/apt-update.log" 2>&1
else
  printf 'skipped: builder image mode uses container toolchain\n' >"$RUN_ROOT/apt-update.log"
fi

mkdir -p "$REMOTE_ROOT"
if [[ ! -d "$REPO_DIR/.git" ]]; then
  git clone "$REPO_URL" "$REPO_DIR" >"$RUN_ROOT/git-clone.log" 2>&1
fi

git -C "$REPO_DIR" reset --hard HEAD >"$RUN_ROOT/git-reset.log" 2>&1
git -C "$REPO_DIR" clean -fd >"$RUN_ROOT/git-clean.log" 2>&1
git -C "$REPO_DIR" fetch origin --prune >"$RUN_ROOT/git-fetch.log" 2>&1
CHECKOUT_REF="$GIT_REF"
REMOTE_REF="${GIT_REF#refs/heads/}"
if git -C "$REPO_DIR" show-ref --verify --quiet "refs/remotes/origin/$REMOTE_REF"; then
  CHECKOUT_REF="origin/$REMOTE_REF"
fi
git -C "$REPO_DIR" checkout --detach "$CHECKOUT_REF" >"$RUN_ROOT/git-checkout.log" 2>&1
RESOLVED_COMMIT="$(git -C "$REPO_DIR" rev-parse HEAD)"
if [[ -n "$EXPECTED_REVISION" && "$RESOLVED_COMMIT" != "$EXPECTED_REVISION" ]]; then
  echo "resolved revision does not match portable request" >&2
  exit 2
fi

export CARGO_TARGET_DIR="$TARGET_DIR"
export SCCACHE_DIR
export RUSTC_WRAPPER="sccache"
if [[ -z "$BUILDER_IMAGE" ]]; then
  if [[ -x "$REPO_DIR/adl/tools/rust_cache_env.sh" ]]; then
    ADL_RUST_CACHE_TARGET_DIR="$TARGET_DIR" \
    ADL_RUST_CACHE_SCCACHE_DIR="$SCCACHE_DIR" \
    ADL_RUST_CACHE_REQUIRE_SCCACHE=1 \
    ADL_RUST_CACHE_USE_LLD=auto \
      bash "$REPO_DIR/adl/tools/rust_cache_env.sh" write-shell-env "$RUN_ROOT/rust-cache-env.sh"
    # shellcheck disable=SC1090
    . "$RUN_ROOT/rust-cache-env.sh"
  else
    printf 'skipped: cloned ref does not contain adl/tools/rust_cache_env.sh\n' >"$RUN_ROOT/rust-cache-env.log"
  fi
fi

RUN_COMMAND="$COMMAND_STRING"
if [[ -n "$BUILDER_IMAGE" ]]; then
  ACTIVE_CONTAINER_NAME="adl-nessus-${RUN_ID//[^a-zA-Z0-9_.-]/-}"
  ACTIVE_CONTAINER_NAME="${ACTIVE_CONTAINER_NAME:0:63}"
  run_in_builder_image "$RUN_COMMAND" >"$RUN_ROOT/command.log" 2>&1 &
else
  if command -v setsid >/dev/null 2>&1; then
    setsid bash -lc "cd '$REPO_DIR' && $RUN_COMMAND" >"$RUN_ROOT/command.log" 2>&1 &
  else
    bash -lc "cd '$REPO_DIR' && $RUN_COMMAND" >"$RUN_ROOT/command.log" 2>&1 &
  fi
fi
COMMAND_PID=$!
while kill -0 "$COMMAND_PID" 2>/dev/null; do
  if [[ -e "$CANCELLATION_MARKER" ]]; then
    STATUS="cancelled"
    FAILURE_CLASS="cancelled"
    COMMAND_EXIT=130
    terminate_active_command
    break
  fi
  if [[ -n "$TIMEOUT_SECONDS" ]] && (( $(date +%s) - START_EPOCH >= TIMEOUT_SECONDS )); then
    STATUS="timed_out"
    FAILURE_CLASS="timeout"
    COMMAND_EXIT=124
    terminate_active_command
    break
  fi
  sleep 0.1
done
if [[ "$COMMAND_EXIT" -ne 124 && "$COMMAND_EXIT" -ne 130 ]]; then
  set +e
  wait "$COMMAND_PID"
  COMMAND_EXIT=$?
  set -e
  COMMAND_CLEANUP_ATTEMPTED=true
  COMMAND_CLEANUP_COMPLETE=true
  if [[ "$COMMAND_EXIT" -eq 0 ]]; then
    STATUS="passed"
    FAILURE_CLASS="none"
  else
    STATUS="failed"
    FAILURE_CLASS="validation"
  fi
fi
if [[ -n "$BUILDER_IMAGE" ]]; then
  run_in_builder_image "sccache --show-stats" >"$RUN_ROOT/sccache-stats.log" 2>&1 || true
fi

exit "$COMMAND_EXIT"
EOF
chmod +x "$REMOTE_SCRIPT"

REMOTE_SUMMARY_PATH="$REMOTE_ROOT/logs/$RUN_ID/$SUMMARY_NAME"
REMOTE_RUN_ROOT="$REMOTE_ROOT/transient/$RUN_ID"
REMOTE_PUBLISH_ROOT="$REMOTE_ROOT/logs/$RUN_ID"
LOCAL_SUMMARY_PATH=""

run_remote() {
  if [[ "$EXECUTOR" == "ssh" ]]; then
    local remote_cmd
    remote_cmd="wsl.exe -u $WSL_USER -- bash -s -- '$(quote_remote_single "$REMOTE_ROOT")' '$(quote_remote_single "$REPO_URL")' '$(quote_remote_single "$GIT_REF")' '$(quote_remote_single "$RUN_ID")' '$(quote_remote_single "$COMMAND_B64")' '$(quote_remote_single "$SUMMARY_NAME")' '$(quote_remote_single "$BUILDER_IMAGE")' '$(quote_remote_single "$BUILDER_RUNTIME")' '$(quote_remote_single "$BUILDER_PULL_POLICY")' '$(quote_remote_single "$PORTABLE_CPU_CORES")' '$(quote_remote_single "$PORTABLE_MEMORY_MIB")' '$(quote_remote_single "$PORTABLE_TIMEOUT_SECONDS")' '$(quote_remote_single "$PORTABLE_EXPECTED_REVISION")' '$(quote_remote_single "$REMOTE_DATA_HELPER")' '$(quote_remote_single "$REMOTE_DATA_HELPER_SHA256")' '$(quote_remote_single "$EXECUTOR")'"
    "$SSH_BIN" -o BatchMode=yes -o ConnectTimeout=15 "${SSH_USER}@${HOST}" "$remote_cmd" <"$REMOTE_SCRIPT"
  else
    ADL_NESSUS_WINDOWS_IDENTITY="local-executor" bash "$REMOTE_SCRIPT" \
      "$REMOTE_ROOT" "$REPO_URL" "$GIT_REF" "$RUN_ID" "$COMMAND_B64" "$SUMMARY_NAME" "$BUILDER_IMAGE" "$BUILDER_RUNTIME" "$BUILDER_PULL_POLICY" "$PORTABLE_CPU_CORES" "$PORTABLE_MEMORY_MIB" "$PORTABLE_TIMEOUT_SECONDS" "$PORTABLE_EXPECTED_REVISION" "$REMOTE_DATA_HELPER" "$REMOTE_DATA_HELPER_SHA256" "$EXECUTOR"
  fi
}

fetch_summary() {
  local destination="$1"
  if [[ "$EXECUTOR" == "ssh" ]]; then
    local remote_cmd
    remote_cmd="wsl.exe -u $WSL_USER -- bash -lc 'cat '\''$(quote_remote_single "$REMOTE_SUMMARY_PATH")'\'''"
    "$SSH_BIN" -o BatchMode=yes -o ConnectTimeout=15 "${SSH_USER}@${HOST}" "$remote_cmd" >"$destination"
  else
    cp "$REMOTE_SUMMARY_PATH" "$destination"
  fi
}

fetch_logs_tarball() {
  local destination="$1"
  if [[ "$EXECUTOR" == "ssh" ]]; then
    local remote_cmd
    remote_cmd="wsl.exe -u $WSL_USER -- bash -lc 'tar -C '\''$(quote_remote_single "$REMOTE_PUBLISH_ROOT")'\'' -czf - .'"
    "$SSH_BIN" -o BatchMode=yes -o ConnectTimeout=15 "${SSH_USER}@${HOST}" "$remote_cmd" >"$destination"
  else
    tar -C "$REMOTE_PUBLISH_ROOT" -czf "$destination" .
  fi
}

write_transport_failure_summary() {
  local destination="$1"
  "$LOCAL_NATIVE_HELPER" nessus-lane-data write-transport-failure \
    "$destination" "$RUN_ID" "$RUN_EXIT" "$COMMAND_STRING" "$EXECUTOR" "$HOST" "$SSH_USER" \
    "$REMOTE_ROOT" "$REMOTE_SUMMARY_PATH" "$REMOTE_RUN_ROOT" "$REPO_URL" "$GIT_REF"
}
# Resolve once from this source checkout. The cached executable is a data helper,
# not an installed lifecycle owner; no PATH or interpreter fallback is selected.
BUILT_NATIVE_HELPER="$(cargo run --locked --quiet --jobs 1 \
  --manifest-path "$ROOT_DIR/tools/public_contracts/Cargo.toml" \
  --bin adl-public-contracts -- nessus-lane-data self-executable "$ROOT_DIR")"
LOCAL_NATIVE_HELPER="$TMP_DIR/native-data-helper"
cp "$BUILT_NATIVE_HELPER" "$LOCAL_NATIVE_HELPER"
chmod 700 "$LOCAL_NATIVE_HELPER"
cmp -s "$BUILT_NATIVE_HELPER" "$LOCAL_NATIVE_HELPER"
"$LOCAL_NATIVE_HELPER" nessus-lane-data self-executable "$ROOT_DIR" >/dev/null
STARTED_UNIX_MS="$("$LOCAL_NATIVE_HELPER" nessus-lane-data unix-ms)"
signal_remote_stop() {
  local reason="$1"
  local marker="$REMOTE_RUN_ROOT/${reason}.request"
  local pid_file="$REMOTE_RUN_ROOT/runner.pid"
  if [[ "$EXECUTOR" == "ssh" ]]; then
    local remote_cmd
    remote_cmd="wsl.exe -u $WSL_USER -- bash -lc 'mkdir -p '\''$(quote_remote_single "$REMOTE_RUN_ROOT")'\''; touch '\''$(quote_remote_single "$marker")'\''; if [[ -s '\''$(quote_remote_single "$pid_file")'\'' ]]; then kill -TERM \$(cat '\''$(quote_remote_single "$pid_file")'\'') 2>/dev/null || true; fi'"
    "$SSH_BIN" -o BatchMode=yes -o ConnectTimeout=15 "${SSH_USER}@${HOST}" "$remote_cmd" >/dev/null 2>&1 || return 1
  else
    mkdir -p "$REMOTE_RUN_ROOT"
    touch "$marker"
    if [[ -s "$pid_file" ]]; then
      kill -TERM "$(cat "$pid_file")" 2>/dev/null || true
    fi
  fi
}

set +e
run_remote &
TRANSPORT_PID=$!
set -e
CONTROL_EXIT=""
while kill -0 "$TRANSPORT_PID" 2>/dev/null; do
  if [[ -n "$PORTABLE_CANCELLATION_FILE" && -e "$ROOT_DIR/$PORTABLE_CANCELLATION_FILE" ]]; then
    CONTROL_EXIT=130
    signal_remote_stop cancel || true
    break
  fi
  if [[ -n "$PORTABLE_TIMEOUT_SECONDS" ]] && \
    (( $("$LOCAL_NATIVE_HELPER" nessus-lane-data unix-ms) - STARTED_UNIX_MS >= PORTABLE_TIMEOUT_SECONDS * 1000 )); then
    CONTROL_EXIT=124
    signal_remote_stop timeout || true
    break
  fi
  sleep 0.1
done
if [[ -n "$CONTROL_EXIT" ]]; then
  for _ in $(seq 1 50); do
    kill -0 "$TRANSPORT_PID" 2>/dev/null || break
    sleep 0.1
  done
  if kill -0 "$TRANSPORT_PID" 2>/dev/null; then
    kill -TERM "$TRANSPORT_PID" 2>/dev/null || true
  fi
fi
set +e
wait "$TRANSPORT_PID"
RUN_EXIT=$?
set -e
if [[ -n "$CONTROL_EXIT" ]]; then
  RUN_EXIT="$CONTROL_EXIT"
fi
FINISHED_UNIX_MS="$("$LOCAL_NATIVE_HELPER" nessus-lane-data unix-ms)"

SUMMARY_FETCH_OK=true
if [[ -n "$LOCAL_ARTIFACT_DIR" ]]; then
  mkdir -p "$LOCAL_ARTIFACT_DIR"
  LOCAL_SUMMARY_PATH="$LOCAL_ARTIFACT_DIR/$SUMMARY_NAME"
else
  LOCAL_SUMMARY_PATH="$TMP_DIR/$SUMMARY_NAME"
fi

set +e
fetch_summary "$LOCAL_SUMMARY_PATH"
SUMMARY_FETCH_RC=$?
set -e
if [[ "$SUMMARY_FETCH_RC" -ne 0 ]]; then
  SUMMARY_FETCH_OK=false
  if [[ "$RUN_EXIT" -ne 0 ]]; then
    write_transport_failure_summary "$LOCAL_SUMMARY_PATH"
  else
    echo "run_nessus_remote_validation: failed to fetch remote summary from $REMOTE_SUMMARY_PATH" >&2
    exit "$SUMMARY_FETCH_RC"
  fi
fi

PORTABLE_EXECUTION_ACTION=write-portable-execution
if [[ -n "$LOCAL_ARTIFACT_DIR" ]]; then
  set +e
  fetch_logs_tarball "$LOCAL_ARTIFACT_DIR/run-logs.tar.gz"
  LOG_FETCH_RC=$?
  set -e
  if [[ "$LOG_FETCH_RC" -ne 0 && "$RUN_EXIT" -eq 0 ]]; then
    echo "run_nessus_remote_validation: failed to fetch remote log tarball from $REMOTE_RUN_ROOT" >&2
    exit "$LOG_FETCH_RC"
  fi
  if [[ "$LOG_FETCH_RC" -ne 0 ]]; then
    # Keep partial transfer bytes in caller custody, never as validated logs.
    PORTABLE_EXECUTION_ACTION=write-portable-execution-after-log-fetch-failure
  fi
fi

if [[ -n "$PORTABLE_REQUEST" ]]; then
  PORTABLE_ARTIFACT_ROOT="${LOCAL_ARTIFACT_DIR:-$TMP_DIR}/portable-artifacts"
  PORTABLE_EXECUTION="${LOCAL_ARTIFACT_DIR:-$TMP_DIR}/portable-execution.json"
  PORTABLE_RESULT="${LOCAL_ARTIFACT_DIR:-$TMP_DIR}/portable-result.json"
  mkdir -m 700 -p "$PORTABLE_ARTIFACT_ROOT"
  "$LOCAL_NATIVE_HELPER" nessus-lane-data write-portable-artifact \
    "$PORTABLE_REQUEST" "$LOCAL_SUMMARY_PATH" "$PORTABLE_ARTIFACT_ROOT"
  "$LOCAL_NATIVE_HELPER" nessus-lane-data "$PORTABLE_EXECUTION_ACTION" \
    "$PORTABLE_EXECUTION" "$PORTABLE_REQUEST" "$PORTABLE_EXPECTED_REVISION" \
    "$STARTED_UNIX_MS" "$FINISHED_UNIX_MS" "$RUN_EXIT" "$SUMMARY_FETCH_OK" "$EXECUTOR" \
    "$LOCAL_SUMMARY_PATH" "${LOCAL_ARTIFACT_DIR:-$TMP_DIR}/run-logs.tar.gz"
  "$PORTABLE_RUNNER" canonical-result "$PORTABLE_REQUEST" "$PORTABLE_EXECUTION" "$PORTABLE_ARTIFACT_ROOT" >"$PORTABLE_RESULT"
  cat "$PORTABLE_RESULT"
else
  "$LOCAL_NATIVE_HELPER" nessus-lane-data format-summary "$LOCAL_SUMMARY_PATH"
fi

if [[ "$RUN_EXIT" -ne 0 ]]; then
  if [[ "$SUMMARY_FETCH_OK" == true ]]; then
    echo "run_nessus_remote_validation: remote command failed (see summary above)" >&2
  else
    echo "run_nessus_remote_validation: transport failed before remote summary was available; fallback summary written locally" >&2
  fi
fi

exit "$RUN_EXIT"
