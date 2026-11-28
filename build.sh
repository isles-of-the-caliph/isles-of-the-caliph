#!/usr/bin/env bash
# Build the shared Windows game payload and the native Linux installer.
set -euo pipefail
cd -- "$(dirname -- "$0")"
case "${1:-release}" in
  release) flags=() ;;
  debug) flags=(--debug) ;;
  *) echo "Usage: ./build.sh [release|debug]" >&2; exit 2 ;;
esac
if (( $# > 1 )); then echo "Usage: ./build.sh [release|debug]" >&2; exit 2; fi
python3 tools/build_runtime.py "${flags[@]}"
python3 tools/package_release.py --platform linux "${flags[@]}"
python3 tools/build_installer.py linux --prebuilt-runtime --gui "${flags[@]}"
