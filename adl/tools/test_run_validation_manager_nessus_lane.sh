#!/usr/bin/env bash
# PVF local_contract: controlled native data/helper and temporary Git fixtures;
# fake SSH/APT/Docker, bounded local CPU/disk, no provider/platform qualification.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SCRIPT="$ROOT/adl/tools/run_validation_manager_nessus_lane.sh"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

# Local test artifacts only, never an installed/qualified guest selection.
TMP="$(cd "$TMP" && pwd -P)"
source_helper="$(cargo run --locked --quiet --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" --bin adl-public-contracts -- nessus-lane-data self-executable "$ROOT")"
fixture_helper="$TMP/native-data-helper"
cp "$source_helper" "$fixture_helper"
chmod 700 "$fixture_helper"
cmp "$source_helper" "$fixture_helper"
export ADL_NESSUS_DATA_HELPER="$fixture_helper"
export ADL_NESSUS_DATA_HELPER_SHA256="$(shasum -a 256 "$fixture_helper" | cut -d ' ' -f 1)"
export ADL_NESSUS_FIXTURE_NATIVE_HELPER="$fixture_helper"
export ADL_NESSUS_FIXTURE_NATIVE_MANIFEST="$ROOT/tools/public_contracts/Cargo.toml"
native=("$fixture_helper" nessus-fixture)

assert_file() {
  local path="$1"
  if [[ ! -f "$path" ]]; then
    echo "expected file to exist: $path" >&2
    exit 1
  fi
}

origin_src="$TMP/origin-src"
origin_bare="$TMP/origin.git"
mkdir -p "$origin_src"
git -C "$origin_src" init -q
git -C "$origin_src" branch -M main
mkdir -p "$origin_src/adl/tools"
# The original private provider/pr-fast fixture is superseded by the retained
# public full-source command. Its filter-rewrite scenario is a separate historical
# obligation, not a claim made by this public consumer test.
cat >"$origin_src/adl/tools/batched_checks.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
printf 'public batch fixture ran\n'
EOF
chmod +x "$origin_src/adl/tools/batched_checks.sh"
git -C "$origin_src" add adl/tools/batched_checks.sh
git -C "$origin_src" -c user.name=Codex -c user.email=codex@example.com commit -q -m "fixture"
git clone -q --bare "$origin_src" "$origin_bare"

fake_bin="$TMP/fake-bin"
mkdir -p "$fake_bin"
cat >"$fake_bin/rustc" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
if [[ "${1:-}" == "--version" ]]; then
  echo "rustc 1.96.0 (fixture)"
else
  echo "rustc fixture"
fi
EOF
cat >"$fake_bin/cargo" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
if [[ "${1:-}" == "--version" ]]; then echo "cargo 1.96.0 (fixture)"; exit 0; fi
[[ "${1:-}" == run ]] || exit 92
shift
manifest_selected=false
binary_selected=false
while [[ "${1:-}" != -- ]]; do
  case "${1:-}" in
    --locked|--quiet) shift ;;
    --manifest-path) [[ "$manifest_selected" == false && "${2:-}" == "$ADL_NESSUS_FIXTURE_NATIVE_MANIFEST" ]] || exit 92; manifest_selected=true; shift 2 ;;
    --bin) [[ "$binary_selected" == false && "${2:-}" == adl-public-contracts ]] || exit 92; binary_selected=true; shift 2 ;;
    --jobs) [[ "${2:-}" == 1 ]] || exit 92; shift 2 ;;
    *) exit 92 ;;
  esac
done
[[ "$manifest_selected" == true && "$binary_selected" == true ]] || exit 92
shift
case "${1:-}" in nessus-lane-data|validation-manager) ;; *) exit 92 ;; esac
exec "$ADL_NESSUS_FIXTURE_NATIVE_HELPER" "$@"
EOF
cat >"$fake_bin/sccache" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
case "${1:-}" in
  --version)
    echo "sccache 0.16.0"
    ;;
  --zero-stats)
    exit 0
    ;;
  --show-stats)
    cat <<'STATS'
Compile requests                      7
Compile requests executed             3
Cache hits                            4
Cache misses                          3
STATS
    ;;
  *)
    echo "unexpected sccache invocation: $*" >&2
    exit 1
    ;;
esac
EOF
cat >"$fake_bin/apt-get" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
echo "apt-get update fixture ok"
EOF
cat >"$fake_bin/timeout" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
[[ "$#" == 4 && "$1" == 5 && "$2" == "$ADL_NESSUS_FIXTURE_NATIVE_HELPER" && "$3" == nessus-bootstrap && "$4" == protocol ]] || exit 92
shift
exec "$@"
EOF
chmod +x "$fake_bin/"*

sources="$TMP/sources.list"
kubernetes="$TMP/kubernetes.list"
cat >"$sources" <<'EOF'
deb https://apt.releases.hashicorp.com focal main
EOF
cat >"$kubernetes" <<'EOF'
deb https://apt.kubernetes.io/ kubernetes-xenial main
EOF

changed="$TMP/changed-files.txt"
printf 'M\tadl/src/main.rs\n' >"$changed"

ADL_NESSUS_REMOTE_EXECUTOR=local \
ADL_NESSUS_REMOTE_ROOT="$TMP/remote-root" \
ADL_NESSUS_REMOTE_REPO_URL="$origin_bare" \
ADL_NESSUS_REMOTE_GIT_REF=origin/main \
ADL_NESSUS_APT_SOURCES_LIST="$sources" \
ADL_NESSUS_APT_KUBERNETES_LIST="$kubernetes" \
PATH="$fake_bin:$PATH" \
bash "$SCRIPT" \
  --changed-files "$changed" \
  --remote-artifact-dir "$TMP/artifacts" \
  --remote-git-ref origin/main \
  --build-action-log-dir "$TMP/build-action-logs" \
  --run \
  --json \
  --report-out "$TMP/report.json" >"$TMP/out.json"

assert_file "$TMP/report.json"
assert_file "$TMP/artifacts/summary.json"
if [[ -e "$TMP/remote-root/agent-design-language/.adl/tmp/validation-manager-nessus-changed-files.txt" ]]; then
  echo "full public command unexpectedly materialized a changed-files manifest" >&2
  exit 1
fi
cargo run --locked --quiet --manifest-path "$ROOT/tools/public_contracts/Cargo.toml" \
  --bin adl-public-contracts -- nessus-lane-data verify-manager-run \
  "$TMP/report.json" "$TMP/artifacts/summary.json" "$changed"

docs_only="$TMP/docs-only.txt"
printf 'M\tdocs/README.md\n' >"$docs_only"
if bash "$SCRIPT" \
  --changed-files "$docs_only" \
  --remote-command "printf no-remote-docs" \
  --run >"$TMP/docs.out" 2>"$TMP/docs.err"; then
  echo "expected docs-only Nessus lane request to fail closed" >&2
  exit 1
fi
grep -F "requested remote runner is not eligible" "$TMP/docs.err" >/dev/null

echo "PASS test_run_validation_manager_nessus_lane"
