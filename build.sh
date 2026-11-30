#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
case "${1:-all}" in
  all) flavors=(release debug) ;;
  release|debug) flavors=("$1") ;;
  *) echo "Usage: ./build.sh [all|release|debug]" >&2; exit 2 ;;
esac
if (( $# > 1 )); then echo "Usage: ./build.sh [all|release|debug]" >&2; exit 2; fi
if [[ ${ISLES_BUILD_SHELL:-} != 1 ]]; then
  if ! command -v nix >/dev/null; then
    echo "Install Nix on x86_64 Linux or WSL2 to build all downloads." >&2
    exit 1
  fi
  exec nix --extra-experimental-features 'nix-command flakes' develop --no-update-lock-file --command ./build.sh "$@"
fi

for flavor in "${flavors[@]}"; do
  flags=()
  if [[ $flavor == debug ]]; then flags+=(--debug); fi
  python3 tools/build_runtime.py "${flags[@]}"
  for platform in linux windows; do
    python3 tools/package_release.py --platform "$platform" "${flags[@]}"
    python3 tools/build_installer.py "$platform" --prebuilt-runtime --gui "${flags[@]}"
  done
done
