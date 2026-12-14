# Design

## Context

Three layers already measure currency and none enforces it: the declared threshold table
(beads 7, git 7, openspec 14, whisper 14, curation 14; `src/freshness.rs`), the
per-source `staleness` enum in the envelope, and health layering that downgrades stale
mandatory sources to amber. Session evidence says advisory staleness does not drive
behavior: one of four stale-visible sessions refreshed; bogart committed against a
three-day-old beads export; the 12-01 housekeeping session diagnosed amber drift only
after the user asked. Meanwhile the spec pins `podras brief` as fault-resistant — it
must never exit non-zero on a degraded source — so the blocking signal cannot live in
the brief's exit code.

## Goals / Non-Goals

**Goals:**

- One hookable command that turns "stale" into a blocking exit code: `podras brief --fresh`.
- Zero new staleness logic — reuse the pipeline's per-source results.
- Actionable failure: stderr names source, observed_at, threshold, and the refresh command.

**Non-Goals:**

- No auto-refresh: podras is read-only over sources; `bd export` belongs to bd. The hint
  is the integration point, not an invocation.
- No JSON report for the gate (exit code + stderr is the hook interface, symmetric with
  `--check`).
- No change to `podras brief` defaults, thresholds, or health layering.
- Not a doctor check — same reasoning as the drift check (doctor reports health; gates
  need exit codes).

## Decisions

- **Decision: separate `--fresh` mode on `brief`, never enforcement inside `brief`.**
  The fault-resistance requirement is load-bearing for degraded-source robustness; a
  gate is a different invocation with a different contract. This mirrors the
  render-drift/check split: `--check` verifies renders against inputs, `--fresh`
  verifies inputs against the clock.
  - Alternative: make staleness configurable per repo to tighten/loosen thresholds.
    Rejected for now — one declared table is a spec property ("exactly once"); per-repo
    tuning is a future change if fleets need it.
- **Decision: default set is all five declared sources; arguments narrow.** Rot-safe
  default; wiring sites opt out explicitly (`--fresh beads curation`) for sources whose
  lag is expected (whisper in quiet repos).
- **Decision: exit-code classes mirror `scripts/guards/brief-drift.sh`:** `1` = the
  checked condition failed (stale), `2` = cannot evaluate (unknown selected source,
  usage, conflicts). Unknown-mandatory failing as `2` rather than `1` keeps the signal
  distinct: stale means "refresh it", unknown means "installation broken".
- **Decision: hints are a static table beside the thresholds** (`src/freshness.rs`):
  beads → `bd export -o .beads/issues.jsonl`; curation → `podras focus <id>` (re-focus
  re-confirms); git/openspec/whisper → computed live at read time, hint names the
  expected source file. One table, one doc.

## Risks / Trade-offs

- Gate noise when wired over the full default set in slow repos (whisper 14d is the
  likely offender). Mitigation: narrowing at the wiring site; the scenario pins that
  unselected stale sources pass.
- A gate can only bite where wired — it does not stop a mid-session agent from
  proceeding on stale data. That gap is the AGENTS.md block's job (advisory); the gate's
  job is to make committed, pushed state never rest on stale inputs. Both layers were
  missing one half each.
- `--fresh --as-of` combination: allowed and desirable (deterministic re-evaluation in
  tests); only render-producing and gate modes conflict.

## Migration Plan

1. Land the verb with tests; no wiring changes anywhere.
2. Document the recipe next to `add-brief-drift-check`'s (one lefthook/CI line).
3. Rollback: revert the flag; additive change, no data effects.

## Open Questions

- Should the freshness gate eventually be composite (`podras gate` running `--check` and
  `--fresh` in one hook line)? Deferred — two opt-in lines are fine until a repo wants
  both.
