# Design

## Context

`src/main.rs` resolves the genesis `CliFormat` (`let format = format.format();`,
`src/main.rs:275`) but only `doctor`, `config`, and `status` consume it
(`src/main.rs:337-358`). The lens dispatch arms (`src/main.rs:278-314`) forward only
`args.json`, so `emit_brief`'s `json: bool` is false for piped invocations without an
explicit `--json`, and `print_written` (`src/commands.rs:268-282`) prints the human
`wrote ...` line to stdout regardless of pipe state. Field evidence: three agent-session
failures (`podras brief --write 2>&1 | jq` → `jq: parse error`, exit 5) plus a live
vandelay run on 2026-12-14 (v0.4.0) showing human text on piped stdout.

## Goals / Non-Goals

**Goals:**

- One resolution point for the effective output format, honored by all four lens verbs.
- Piped stdout carries only envelope bytes; progress reports never corrupt the machine channel.
- Zero envelope schema churn.

**Non-Goals:**

- Changing the envelope's typed fields (the written-paths report stays out of the envelope).
- Changing focus/park/bet action-verb output (human one-liners are their contract).
- Touching `capabilities` spec text (no archived spec exists yet).

## Decisions

- **Decision: resolve the format once in `main`, pass it down.** Each lens dispatch arm
  computes `json = args.json || (!args.human && format_is_json)` where
  `format_is_json` is the genesis auto-detect (JSON on non-TTY stdout). Explicit
  subcommand `--json` wins over everything; global `--human` wins over auto-detect.
  - Alternative considered: put the tty check inside `emit_brief`. Rejected — the check
    would then run for `--out-dir` and test harnesses identically, but emit functions
    should stay pure with respect to process-global stdout state; the boundary stays in
    `main`.
- **Decision: write-then-envelope, report to stderr.** `emit_brief` already writes renders
  before emitting (`src/commands.rs:237-239`); in JSON mode the `wrote <md>, <json>` line
  moves to `eprintln!`. Human mode keeps the current stdout line.
  - Alternative considered: add `written: [...]` to the envelope. Rejected — the envelope
    carries "only typed fields" and is schema-validated; environment paths are untyped
    noise and a schema version bump is out of scope.
- **Decision: harvest gets the same plumbing** even though it has no `--write`: piped
  `podras harvest` currently prints human text (`podras::commands::harvest(&repo,
  args.json, ...)`), same dead-default defect; fix costs one parameter.

## Risks / Trade-offs

- Scripts relying on the accidental human default of piped `brief` break. Mitigation: the
  documented contract already promised JSON-on-pipe (`--help` text, `src/main.rs:30-33`);
  the change makes code match docs. Call this out in the commit message.
- `2>&1` habits (merging stderr into the pipe) will still interleave the report line —
  unfixable at our layer; the jq scenario in the delta pipes stdout only.

## Migration Plan

1. Land format plumbing + stream split with tests (no release note yet).
2. Release note names the one behavioral break: piped lens verbs now emit envelopes by
   default; use `--human` for the old behavior.
3. Rollback: revert the dispatch arms; no data or render format changes.

## Open Questions

- None blocking; `--human` on a lens subcommand does not exist today (global only) — if
  implementers want per-verb `--human`, that is a follow-up change.
