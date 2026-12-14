# Proposal: enforce source currency with a freshness gate

## Why

Staleness is measured everywhere and enforced nowhere. The envelope carries per-source
`staleness` against a declared threshold table (beads 7, git 7, openspec 14, whisper 14,
curation 14 days), health layering downgrades a stale mandatory source to amber — and
agent sessions proceed anyway: of the sessions where a stale source was visible, one
refreshed; bogart worked three days on a three-day-old beads export. Amber is prose, not
a signal a hook can act on. The session-review conclusion: nothing converts "stale" into
a blocking outcome, so the data rots exactly as observed.

`podras brief` itself must never enforce this — the spec pins fault resistance:
"crashing or exiting non-zero on a degraded source is a fault-resistance violation". The
enforcement point therefore has to be a separate, opt-in gate invocation, the same shape
as `add-brief-drift-check` (which covers the other decay axis: committed renders vs
inputs). Together the two gates close the rot loop: drift check keeps renders true,
freshness gate keeps inputs current.

## What Changes

- Add `podras brief --fresh [SOURCE...]`: evaluate the declared threshold table over the
  selected sources (all five by default, narrowed by argument), exit `0` when all are
  fresh, `1` when any selected source is stale (stderr names source, `observed_at`,
  threshold, and a static refresh hint), `2` when a selected source is unknown
  (absent/unreadable).
- Refresh hints per source: beads → `bd export -o .beads/issues.jsonl`; curation →
  `podras focus <id>` (re-focusing re-confirms, `src/verbs/focus.rs:30-33`); hints live
  in one static table next to the threshold table.
- No new staleness logic: the gate runs the normal brief pipeline and filters its
  per-source `staleness` results (`src/freshness.rs::evaluate_at`).

## Capabilities

### Modified Capabilities

- `brief-v1` — ADDED requirements "Source freshness gate verdict" and "Source freshness
  gate safety and scope", alongside the existing threshold/layering requirements, which
  are unchanged.

## Impact

- Affected specs: `brief-v1` (two ADDED requirements).
- Affected code: `src/main.rs` (`--fresh` on `BriefArgs`, conflicts with `--write`,
  `--out-dir`, `--check`, `--json`), `src/commands.rs` (gate path), `src/freshness.rs`
  (hint table beside the threshold table), `tests/drift_gate.rs` or a new
  `tests/fresh_gate.rs`.
- Compatibility: purely additive; `podras brief` default behavior unchanged; wiring is
  opt-in (one lefthook/CI line).
