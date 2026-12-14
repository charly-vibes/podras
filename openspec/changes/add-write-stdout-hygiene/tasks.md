# Tasks

## 1. Format plumbing (red → green)

- [ ] 1.1 RED: in `tests/cli_brief.rs`, add `piped_brief_defaults_to_envelope`: run `podras brief` with stdout piped, no flags; assert stdout parses as the envelope (`.ok == true`). Fails at HEAD (narrative text on stdout).
- [ ] 1.2 Implement the effective-format resolution in `src/main.rs`: each lens dispatch arm (`Brief`, `Roadmap`, `Capabilities`, `Harvest`) computes `json = args.json || (!global_human && format_is_json)` from the already-resolved `format` and passes it down. Global `--human` forces `json = false`.
- [ ] 1.3 GREEN: 1.1 passes; add sibling assertions for `podras roadmap`, `podras capabilities`, `podras harvest` piped defaults.

## 2. Stream split for `--write` (red → green)

- [ ] 2.1 RED: in `tests/cli_brief.rs`, add `write_envelope_splits_streams`: piped `podras brief --write` → stdout parses as envelope with `.ok == true`; stderr contains `wrote BRIEF.md, BRIEF.json`; both render files exist and match a fresh render.
- [ ] 2.2 Implement: `print_written` writes the report with `eprintln!` when the effective format is JSON, keeps `println!` in Human mode (`src/commands.rs`).
- [ ] 2.3 GREEN: 2.1 passes; existing `tests/drift_gate.rs` and `tests/brief.rs` remain green.

## 3. Human-mode and schema invariants

- [ ] 3.1 Add `human_overrides_auto_detect`: piped `podras brief --human` prints the narrative (starts with `# Project status brief`), not an envelope.
- [ ] 3.2 Re-run the `envelope_schema_conform` test: piped-default envelopes validate against `podras schema`; no schema change required.
- [ ] 3.3 TTY spot check: `podras brief` on a TTY still prints the narrative.

## 4. Docs and release note

- [ ] 4.1 Update the lens verbs' `--help` wording only if the resolved semantics differ from the existing auto-detect text (`src/main.rs:30-33`) — expected: no change needed.
- [ ] 4.2 Release note: "piped lens verbs now emit JSON envelopes by default; pass `--human` for narrative output."
