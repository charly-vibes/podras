#!/usr/bin/env bash
# Purpose: delegate the committed-render drift gate to `podras brief --check`.
#
# Responsibilities:
# - resolve the podras binary: $PODRAS_BIN, else the repository's
#   target/debug/podras when executable, else `podras` from PATH;
# - exec `brief --check` with all arguments unchanged.
#
# Exit codes and diagnostics are owned by the verb: 0 on match, 1 on drift
# (naming the divergent artifact on stderr), 2 on usage or dependency errors.
# Every verb diagnostic already carries the `brief-drift:` stderr prefix, so
# the wrapper adds nothing and stays a pure delegation.
#
# Rationale: the gate implementation moved into the binary so every adopted
# repository can run `podras brief --check` directly; this wrapper keeps the
# historical entry point and podras's own lefthook stanza working with one
# implementation remaining.
#
# Usage: scripts/guards/brief-drift.sh [YYYY-MM-DD]
#   $PODRAS_BIN selects the podras binary.
#
# Opt-in wiring: see the commented `brief-drift` stanza in lefthook.yml.

set -euo pipefail

root=$(git rev-parse --show-toplevel 2>/dev/null) || root=$PWD

bin=${PODRAS_BIN:-}
if [[ -z $bin ]]; then
    if [[ -x $root/target/debug/podras ]]; then
        bin=$root/target/debug/podras
    else
        bin=podras
    fi
fi
if [[ $bin == */* ]]; then
    [[ -x $bin ]] || {
        printf 'brief-drift: podras binary is not executable: %s\n' "$bin" >&2
        exit 2
    }
elif ! command -v "$bin" >/dev/null 2>&1; then
    printf 'brief-drift: podras binary not found: %s (set PODRAS_BIN)\n' "$bin" >&2
    exit 2
fi

exec "$bin" brief --check "$@"
