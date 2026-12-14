# Proposal: ship the brief drift gate as a podras verb

## Why

The committed-render drift gate exists only inside podras's own repository
(`scripts/guards/brief-drift.sh` + a justfile recipe; requirement "Committed render drift
gate" scopes it to "the repository"). Consumer repositories that adopt podras — where the
agent-session evidence shows renders being regenerated and committed (bogart's five
commit gates include none for render drift) — have no drift gate at all, so a stale
`BRIEF.md`/`BRIEF.json` pair can be committed silently. ddl-managed repos get a
`ddl-brief-drift` hook; everything else gets nothing.

## What Changes

- Add `podras brief --check [YYYY-MM-DD]`: regenerate the render pair into a temporary
  directory at the committed render's recorded evaluation date (or the given date),
  normalize volatile and clone-local fields, diff, and exit `0` on match / `1` on drift
  naming the divergent artifact on stderr / `2` on usage or dependency errors — the exact
  contract the guard script implements today.
- Port the script's semantics into the Rust binary (single implementation); the podras
  repository's `scripts/guards/brief-drift.sh` becomes a thin wrapper that delegates to
  the verb, keeping the existing lefthook stanza and exit-code contract unchanged.
- The gate stays opt-in: consumer repos wire one command (`podras brief --check`) into
  lefthook/CI.

## Capabilities

### Modified Capabilities

- `brief-v1` — ADDED requirement "Brief drift check verb" alongside the existing
  "Committed render drift gate" (script) requirement.

## Impact

- Affected specs: `brief-v1` (one ADDED requirement).
- Affected code: `src/main.rs` (`--check` flag on `BriefArgs`, conflicts with `--write`,
  `--json`, `--out-dir`), `src/commands.rs` + a new check module (as-of resolution,
  normalization, diff, exit codes), `scripts/guards/brief-drift.sh` (delegation wrapper),
  `tests/drift_gate.rs`.
- Compatibility: podras's own gate behavior is unchanged (script wraps the verb);
  consumer repos gain a previously unavailable check.
