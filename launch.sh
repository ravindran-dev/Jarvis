#!/usr/bin/env bash
# Start the client from any directory without changing the caller's directory.
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
JARVIS_BIN="$SCRIPT_DIR/target/debug/jarvis"
REBUILD=0
if [ "${1:-}" = "--rebuild" ]; then
    REBUILD=1
    shift
fi

# Cargo replays cached warnings even with --quiet. Build only on first use or
# explicit request, and keep compiler output in a log unless the build fails.
if [ ! -x "$JARVIS_BIN" ] || [ "$REBUILD" -eq 1 ]; then
    BUILD_LOG="$SCRIPT_DIR/target/jarvis-build.log"
    mkdir -p "$SCRIPT_DIR/target"
    if ! cargo build --manifest-path "$SCRIPT_DIR/Cargo.toml" \
        --target-dir "$SCRIPT_DIR/target" --bin jarvis >"$BUILD_LOG" 2>&1; then
        cat "$BUILD_LOG" >&2
        exit 1
    fi
fi

if [ "$#" -eq 0 ]; then
    set -- monitor
fi
exec "$JARVIS_BIN" "$@"
