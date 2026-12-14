# Design

## Context

The drift gate exists as ~150 lines of bash (`scripts/guards/brief-drift.sh`): it resolves
the evaluation date (arg → `PODRAS_DRIFT_AS_OF` → recorded `as_of` → `generated_at` date
prefix), regenerates via `PODRAS_BIN` into a temp dir, normalizes volatile and clone-local
fields, diffs, and encodes exit codes `0`/`1`/`2`. It is wired opt-in via a lefthook
stanza in podras's repo only. Consumer repos cannot reuse it without copying the script —
none do (bogart's gates: ah-check-strict, ah-gate, pretender-gate, sad-gate,
spec-corpus-gate; ddl-managed repos use a separate `ddl-brief-drift` hook).

## Goals / Non-Goals

**Goals:**

- One command any adopted repository can gate on: `podras brief --check`.
- Byte-identical verdicts with today's script on the same inputs (no one-time gate flap).
- Single implementation after migration (script delegates).

**Non-Goals:**

- Not a health check in `podras doctor` (doctor reports health; a gate needs an exit-code
  contract and must stay composable in hooks without envelope parsing).
- No JSON output for the check result (exit code + stderr artifact name is the interface;
  a machine-readable check report is a follow-up if needed).
- No auto-fix or re-render in place (`--write` already owns that).

## Decisions

- **Decision: `--check` flag on `podras brief`, not a new verb or doctor check.** It
  operates on brief renders, reuses the brief renderer and `--as-of` machinery, and keeps
  `podras brief`'s surface coherent (`--write` writes, `--check` verifies). clap
  `conflicts_with_all(["write", "json", "out_dir"])` makes misuse a usage error (exit 2).
  - Alternatives: `podras doctor --include brief-drift` (rejected — doctor's contract is
    a health report with layered verdicts, not gate exit codes); standalone
    `podras drift` verb (rejected — fragments the CLI for one flag's worth of behavior).
- **Decision: port semantics, keep the script as wrapper.** The Rust implementation
  reproduces the script's date resolution, normalization set, and exit codes; the script
  shrinks to exec `PODRAS_BIN brief --check "$@"`. This keeps podras's own lefthook
  stanza, CI, and any external callers working with zero edits, and leaves one active
  implementation.
  - Risk: a subtle normalization difference flips the gate on podras's own repo at merge.
    Mitigation: a parity test runs the verb and (pre-change) script outputs against the
    same fixtures in `tests/drift_gate.rs`; the migration commit shows the podras repo's
    gate green.
- **Decision: stdout stays empty on success.** Gates compose in hooks where stdout noise
  is a hazard; diagnostics go to stderr. The envelope form is explicitly out of scope.

## Risks / Trade-offs

- Two implementations during the transition commit (script + verb). Mitigation: the
  delegation rewrite lands in the same change, before release.
- Repos with renders written before `as_of` was recorded rely on the
  `generated_at`-prefix fallback — port that fallback verbatim, with a fixture.

## Migration Plan

1. Land the verb + parity tests (script unchanged; both implementations active in-tree).
2. Flip the script to delegation; podras repo gate must stay green in CI.
3. Consumer repos opt in by adding one lefthook/CI line: `podras brief --check`.
4. Rollback: restore the script body from git history; the verb is additive.

## Open Questions

- None blocking.
