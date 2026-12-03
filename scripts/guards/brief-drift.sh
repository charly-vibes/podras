#!/usr/bin/env bash
# Purpose: fail when committed BRIEF.md / BRIEF.json no longer match a regeneration.
#
# Responsibilities:
# - no-op when the repository has no committed renders; refuse a half-present pair;
# - regenerate both renders into a temporary directory at the committed render's
#   evaluation date (or an explicit date);
# - normalize volatile and clone-local fields, then diff content;
# - exit 0 on a match, 1 on drift (naming the artifact), 2 on usage/dependency errors;
# - never write the working tree.
#
# Rationale: a committed render is only reviewable if drift between it and its
# inputs fails loudly. Regeneration targets a temp directory because `podras
# brief --write` defaults to the repository root; the committed render records
# its own evaluation date in `as_of`, so the gate compares the same clock the
# render was built with instead of drifting with today.
#
# Usage: scripts/guards/brief-drift.sh [YYYY-MM-DD]
#   The date argument overrides $PODRAS_DRIFT_AS_OF, which overrides the
#   recorded `.data.as_of` (falling back to the date prefix of
#   `.data.generated_at` for renders written before as_of was recorded).
#   $PODRAS_BIN selects the podras binary; the default is the repository's
#   target/debug/podras when executable, else `podras` from PATH.
#
# Opt-in wiring: see the commented `brief-drift` stanza in lefthook.yml.

set -euo pipefail

readonly MARKDOWN=BRIEF.md
readonly JSON=BRIEF.json
readonly CAPS_MARKDOWN=CAPABILITIES.md
readonly CAPS_JSON=CAPABILITIES.json

err() {
    printf 'brief-drift: %s\n' "$*" >&2
}

usage() {
    printf 'usage: %s [YYYY-MM-DD]\n' "${0##*/}" >&2
}

if [[ $# -gt 1 ]]; then
    usage
    exit 2
fi

root=$(git rev-parse --show-toplevel 2>/dev/null) || {
    err "not inside a git repository"
    exit 2
}
cd "$root"

if [[ ! -e $MARKDOWN && ! -e $JSON && ! -e $CAPS_MARKDOWN && ! -e $CAPS_JSON ]]; then
    printf 'brief-drift: no committed renders (%s, %s); nothing to check\n' "$MARKDOWN" "$JSON"
    exit 0
fi
if [[ ( -e $MARKDOWN || -e $JSON ) && ( ! -e $MARKDOWN || ! -e $JSON ) ]]; then
    err "incomplete committed renders: $MARKDOWN and $JSON must exist together"
    exit 1
fi
if [[ ( -e $CAPS_MARKDOWN || -e $CAPS_JSON ) && ( ! -e $CAPS_MARKDOWN || ! -e $CAPS_JSON ) ]]; then
    err "incomplete committed capabilities renders: $CAPS_MARKDOWN and $CAPS_JSON must exist together"
    exit 1
fi

command -v jq >/dev/null 2>&1 || {
    err "jq is required to normalize committed renders"
    exit 2
}

podras_bin=${PODRAS_BIN:-}
if [[ -z $podras_bin ]]; then
    # Prefer the repository's own build under test, then the PATH binary.
    if [[ -x $root/target/debug/podras ]]; then
        podras_bin=$root/target/debug/podras
    else
        podras_bin=podras
    fi
fi
if [[ $podras_bin == */* ]]; then
    [[ -x $podras_bin ]] || {
        err "podras binary is not executable: $podras_bin"
        exit 2
    }
else
    command -v "$podras_bin" >/dev/null 2>&1 || {
        err "podras binary not found: $podras_bin (set PODRAS_BIN)"
        exit 2
    }
fi

# The explicit date argument overrides $PODRAS_DRIFT_AS_OF, which overrides
# each render's own recorded evaluation date.
as_of_arg=${1:-${PODRAS_DRIFT_AS_OF:-}}
if [[ -n $as_of_arg && ! $as_of_arg =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]]; then
    err "invalid evaluation date '$as_of_arg' (expected YYYY-MM-DD)"
    exit 2
fi

tmp=$(mktemp -d "${TMPDIR:-/tmp}/podras-brief-drift.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

# Resolve one gate's evaluation date: the explicit date, else the render's
# recorded `.data.as_of` (falling back to the date prefix of
# `.data.generated_at` for renders written before as_of was recorded).
resolve_as_of() {
    local json=$1
    if [[ -n $as_of_arg ]]; then
        printf '%s' "$as_of_arg"
        return 0
    fi
    local recorded
    recorded=$(jq -r '(.data.as_of // (.data.generated_at | .[0:10])) // empty' "$json") || return 2
    if [[ -z $recorded ]]; then
        return 2
    fi
    printf '%s' "$recorded"
}

# Gate the committed brief pair: regenerate at the recorded evaluation date and
# diff normalized content. Returns 0 on match, 1 on drift, 2 on usage errors.
gate_brief() {
    local as_of
    as_of=$(resolve_as_of "$JSON") || {
        err "cannot read .data.as_of from $JSON; pass YYYY-MM-DD or set PODRAS_DRIFT_AS_OF"
        return 2
    }

    local tree_before
    tree_before=$(git status --porcelain)

    local render_log render_status
    render_log=$("$podras_bin" brief --write --as-of "$as_of" --out-dir "$tmp" 2>&1) &&
        render_status=0 || render_status=$?
    if ((render_status != 0)); then
        if ((render_status == 2)); then
            err "podras rejected the invocation or evaluation date '$as_of':"
            printf '%s\n' "$render_log" >&2
            return 2
        fi
        err "podras brief --write --out-dir failed (exit $render_status):"
        printf '%s\n' "$render_log" >&2
        return 1
    fi
    if [[ ! -e $tmp/$MARKDOWN || ! -e $tmp/$JSON ]]; then
        err "regeneration produced no render pair in $tmp"
        return 1
    fi

    # JSON normalization: drop the wall-clock stamp, the content hash, per-source
    # warnings, and clone-local provenance (the curation file mtime, per-source
    # observed_at/staleness, and absolute-path details) from every row.
    normalize_json() {
        # Git recency is HEAD-relative by construction: every commit moves the
        # recent list, head_sha, and the recent-omission count, so a render made
        # one commit earlier can never content-match a render of the new HEAD.
        # Those fields are normalized out; everything else — identity, roadmap,
        # curation sections, cli_version — must match exactly.
        jq 'del(.data.generated_at, .data.source_hash, .data.warnings, .meta.author)
            | del(.data.recent, .data.head_sha, .data.truncation.omitted_counts.recent)
            | del(.data.curation.updated_at)
            | (.data.sources[]? |= del(.observed_at, .staleness, .detail))' "$1"
    }

    # Markdown normalization: compare the narrative through the health section and
    # stop at the final sources/freshness section, whose mtimes and stamp are
    # clone-local. The Recent section is HEAD-relative (see normalize_json) and is
    # skipped whole. This detects content drift, not freshness or recency drift.
    normalize_markdown() {
        awk '
            /^## Sources & freshness/ { exit }
            /^Freshness: generated_at / { next }
            /^## Recent/ { in_recent = 1; next }
            /^## / { in_recent = 0 }
            in_recent { next }
            { print }
        ' "$1"
    }

    if ! normalize_json "$root/$JSON" >"$tmp/$JSON.committed.norm"; then
        err "cannot normalize committed $JSON"
        return 1
    fi
    if ! normalize_json "$tmp/$JSON" >"$tmp/$JSON.regenerated.norm"; then
        err "cannot normalize regenerated $JSON"
        return 1
    fi
    if ! normalize_markdown "$root/$MARKDOWN" >"$tmp/$MARKDOWN.committed.norm"; then
        err "cannot normalize committed $MARKDOWN"
        return 1
    fi
    if ! normalize_markdown "$tmp/$MARKDOWN" >"$tmp/$MARKDOWN.regenerated.norm"; then
        err "cannot normalize regenerated $MARKDOWN"
        return 1
    fi

    local drift_count=0 artifact
    for artifact in "$MARKDOWN" "$JSON"; do
        if ! diff -u \
            --label "$artifact (committed)" \
            --label "$artifact (regenerated)" \
            "$tmp/$artifact.committed.norm" \
            "$tmp/$artifact.regenerated.norm" >"$tmp/$artifact.diff"; then
            drift_count=$((drift_count + 1))
        fi
    done

    local tree_after
    tree_after=$(git status --porcelain)
    if [[ $tree_before != "$tree_after" ]]; then
        err "the gate changed the working tree; it must never write the repository"
        return 1
    fi

    if ((drift_count > 0)); then
        for artifact in "$MARKDOWN" "$JSON"; do
            if [[ -s $tmp/$artifact.diff ]]; then
                err "$artifact drifted from a fresh render at $as_of"
                cat "$tmp/$artifact.diff" >&2
            fi
        done
        err "re-run: podras brief --write --as-of $as_of"
        return 1
    fi

    printf 'brief-drift: %s and %s match a fresh render at %s\n' "$MARKDOWN" "$JSON" "$as_of"
    return 0
}

# Gate the committed capabilities pair. Both artifacts are pure functions of
# the lens, so the JSON normalization only drops the genesis wrapper's
# `generated_at` and the markdown is diffed whole. Returns the same codes as
# gate_brief.
gate_caps() {
    local as_of
    as_of=$(resolve_as_of "$CAPS_JSON") || {
        err "cannot read .data.as_of from $CAPS_JSON; pass YYYY-MM-DD or set PODRAS_DRIFT_AS_OF"
        return 2
    }

    local tree_before
    tree_before=$(git status --porcelain)

    local render_log render_status
    render_log=$("$podras_bin" capabilities --write --as-of "$as_of" --out-dir "$tmp" 2>&1) &&
        render_status=0 || render_status=$?
    if ((render_status != 0)); then
        if ((render_status == 2)); then
            err "podras rejected the invocation or evaluation date '$as_of':"
            printf '%s\n' "$render_log" >&2
            return 2
        fi
        err "podras capabilities --write --out-dir failed (exit $render_status):"
        printf '%s\n' "$render_log" >&2
        return 1
    fi
    if [[ ! -e $tmp/$CAPS_MARKDOWN || ! -e $tmp/$CAPS_JSON ]]; then
        err "regeneration produced no capabilities pair in $tmp"
        return 1
    fi

    # Normalization: drop the wrapper's wall-clock stamp; the rest of the
    # envelope and the whole markdown narrative are deterministic functions of
    # the lens, so they diff as-is.
    if ! jq 'del(.data.generated_at)' "$root/$CAPS_JSON" >"$tmp/$CAPS_JSON.committed.norm"; then
        err "cannot normalize committed $CAPS_JSON"
        return 1
    fi
    if ! jq 'del(.data.generated_at)' "$tmp/$CAPS_JSON" >"$tmp/$CAPS_JSON.regenerated.norm"; then
        err "cannot normalize regenerated $CAPS_JSON"
        return 1
    fi

    local drift_count=0 artifact
    if ! diff -u \
        --label "$CAPS_MARKDOWN (committed)" \
        --label "$CAPS_MARKDOWN (regenerated)" \
        "$root/$CAPS_MARKDOWN" \
        "$tmp/$CAPS_MARKDOWN" >"$tmp/$CAPS_MARKDOWN.diff"; then
        drift_count=$((drift_count + 1))
    fi
    if ! diff -u \
        --label "$CAPS_JSON (committed)" \
        --label "$CAPS_JSON (regenerated)" \
        "$tmp/$CAPS_JSON.committed.norm" \
        "$tmp/$CAPS_JSON.regenerated.norm" >"$tmp/$CAPS_JSON.diff"; then
        drift_count=$((drift_count + 1))
    fi

    local tree_after
    tree_after=$(git status --porcelain)
    if [[ $tree_before != "$tree_after" ]]; then
        err "the gate changed the working tree; it must never write the repository"
        return 1
    fi

    if ((drift_count > 0)); then
        for artifact in "$CAPS_MARKDOWN" "$CAPS_JSON"; do
            if [[ -s $tmp/$artifact.diff ]]; then
                err "$artifact drifted from a fresh render at $as_of"
                cat "$tmp/$artifact.diff" >&2
            fi
        done
        err "re-run: podras capabilities --write --as-of $as_of"
        return 1
    fi

    printf 'brief-drift: %s and %s match a fresh render at %s\n' "$CAPS_MARKDOWN" "$CAPS_JSON" "$as_of"
    return 0
}

if [[ -e $MARKDOWN || -e $JSON ]]; then
    gate_brief || exit $?
fi
if [[ -e $CAPS_MARKDOWN || -e $CAPS_JSON ]]; then
    gate_caps || exit $?
fi
exit 0
