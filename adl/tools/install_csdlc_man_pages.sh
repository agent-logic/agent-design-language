#!/usr/bin/env bash
# Read-only manual discovery; package admission belongs to native C-SDLC.
set -euo pipefail
if [[ $# != 2 || "$1" != "--stable-bin-dir" || -z "$2" ]]; then
  echo 'usage: install_csdlc_man_pages.sh --stable-bin-dir DIRECTORY_CONTAINING_SELECTED_CSDLC' >&2
  exit 2
fi
refuse() {
  echo "csdlc manual lookup refused: $1" >&2
  echo 'Use native csdlc package-install --request REVIEWED_REQUEST.json with an authenticated exact owner package; then use its returned executable directory. ADL source builds and manual copies are not a substitute.' >&2
  exit 2
}
# Resolve directory aliases and a bounded chain of executable symlinks without
# GNU-only realpath flags or an interpreter. No directory or file is written.
resolve_file() {
  local path="$1" directory target count=0
  while :; do
    directory="$(cd -P -- "$(dirname -- "$path")" && pwd)" || return 1
    path="$directory/$(basename -- "$path")"
    if [[ ! -L "$path" ]]; then
      [[ -e "$path" ]] || return 1
      printf '%s\n' "$path"
      return 0
    fi
    count=$((count + 1))
    [[ $count -le 128 ]] || return 1
    target="$(readlink -- "$path")" || return 1
    if [[ "$target" = /* ]]; then path="$target"; else path="$directory/$target"; fi
  done
}
executable="$(resolve_file "$2/csdlc")" || refuse 'selected executable is missing or cyclic'
package="$(dirname -- "$(dirname -- "$executable")")"
[[ "$(basename -- "$executable")" == csdlc && "$(basename -- "$(dirname -- "$executable")")" == bin && "$(basename -- "$package")" == installed && -f "$executable" && -x "$executable" ]] || refuse 'selected executable is not an installed owner-package entrypoint'
manual="$package/resources/docs/csdlc-v3/man"
for path in "$package/manifest.json" "$manual/man1/csdlc.1" "$manual/man1/csdlc-workflow.1" "$manual/man1/csdlc-requests.1"; do
  resolved="$(resolve_file "$path")" || refuse 'package manual or manifest is missing'
  [[ "$resolved" == "$path" && -f "$path" ]] || refuse 'package manual or manifest is missing or aliased'
done
printf 'csdlc package manual directory: %s\n' "$manual"
printf 'export MANPATH=%q:"${MANPATH:-}"\n' "$manual"
echo 'Run man csdlc-workflow. This lookup neither authenticates nor activates the package; native admission remains required.'
