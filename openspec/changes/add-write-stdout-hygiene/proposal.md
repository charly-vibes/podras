# Proposal: honor the documented output-format auto-detect on every lens verb

## Why

`podras brief --write` piped into `jq` fails with `jq: parse error` / exit 5 because the CLI
prints the human progress line `wrote BRIEF.md, BRIEF.json` on stdout. This was observed three
times in agent sessions (funkalization 2026-11-27, genesis 2026-11-25 twice) and again on
2026-12-14 (vandelay, v0.4.0). Root cause: `src/main.rs` resolves the genesis `CliFormat`
auto-detect ("on non-TTY output ... JSON envelopes by default", `src/main.rs:30-33`) but the
`Brief`/`Roadmap`/`Capabilities`/`Harvest` dispatch arms pass only the subcommand's own
`args.json` (`src/main.rs:278-314`), so the documented default is dead for every lens verb.

## What Changes

- Plumb the resolved output format into the four lens verbs (`brief`, `roadmap`,
  `capabilities`, `harvest`) so the effective format is: explicit subcommand `--json` wins,
  else the global auto-detect (`JSON` when stdout is not a TTY, `Human` on a TTY), and the
  global `--human` forces the narrative.
- `podras brief --write` (and the other `--write` verbs) keep writing both renders first,
  then emit the typed envelope on stdout whenever the effective format is JSON; the
  `wrote <md>, <json>` report line moves to stderr in JSON mode (stdout in Human mode) so
  piped stdout carries only envelope bytes.
- No envelope schema change: the written-paths report stays out of the typed envelope.

## Capabilities

### Modified Capabilities

- `brief-v1` — `Typed agent envelope` requirement gains the non-TTY default and the
  `--write` stdout/stderr split.

### Notes

- `capabilities` has no archived spec yet (delta lands with `add-capabilities-lens`
  archive); the code fix covers it, no delta here.
- `roadmap` re-emits the brief envelope (`roadmap-v1` "Read-only lens with an agent-facing
  surface"), so fixing the shared emit path covers it without a `roadmap-v1` delta.

## Impact

- Affected specs: `brief-v1` (one MODIFIED requirement).
- Affected code: `src/main.rs` (dispatch arms), `src/commands.rs` (`emit_brief`,
  `print_written` and the roadmap/capabilities/harvest emit paths), tests under `tests/`.
- Compatibility: scripts that today parse the human `wrote ...` line from piped stdout must
  move to `--json` (already the documented contract) or read stderr; TTY human output is
  unchanged.
