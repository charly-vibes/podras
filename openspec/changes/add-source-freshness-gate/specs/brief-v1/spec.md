# Spec Delta: brief-v1 source freshness gate

## ADDED Requirements

### Requirement: Source freshness gate verdict

`podras brief --fresh [SOURCE...]` SHALL evaluate the declared freshness threshold table
over the selected sources — all declared sources by default, narrowed by the source
arguments — and SHALL exit `0` only when every selected source is `fresh`. Any selected
`stale` source SHALL exit `1` with stderr naming the source, its `observed_at`, its
threshold, and its refresh hint.

#### Scenario: fresh_gate_passes

- **WHEN** `podras brief --fresh` runs in a fixture repository whose declared sources are all fresh
- **THEN** it exits `0` with empty stdout

#### Scenario: fresh_gate_fails_with_hint

- **WHEN** `podras brief --fresh` runs in a fixture repository whose beads export was observed ten days ago (threshold 7), and `podras brief` runs in the same repository
- **THEN** the gate exits `1` with stderr naming `beads`, `stale`, the observed date, and the `bd export` refresh hint, while `podras brief` itself exits `0`

#### Scenario: fresh_gate_narrows_set

- **WHEN** `podras brief --fresh beads` runs in a fixture repository with a stale whisper source and fresh beads
- **THEN** it exits `0` — unselected stale sources do not fail the gate

### Requirement: Source freshness gate safety and scope

A selected source whose status is `unknown` SHALL exit `2`. `podras brief --fresh` SHALL
never write the working tree, SHALL emit nothing on stdout in the passing case, SHALL
conflict with `--write`, `--out-dir`, `--check`, and `--json`, and SHALL leave `podras
brief` itself exiting `0` under stale sources — the gate enforces, the brief only
reports. Refresh hints SHALL be one static per-source table beside the threshold table.
Gate wiring in lefthook/CI remains opt-in.

#### Scenario: fresh_gate_unknown_exits_2

- **WHEN** `podras brief --fresh beads` runs in a repository with no beads export at all
- **THEN** it exits `2` naming `beads` as unknown on stderr

#### Scenario: fresh_gate_rejects_conflicting_flags

- **WHEN** `podras brief --fresh --write` runs
- **THEN** the invocation is rejected as a usage error with exit `2` and no render is written
