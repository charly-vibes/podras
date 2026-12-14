# Tasks

## 1. Verb surface (red → green)

- [ ] 1.1 RED: in `tests/fresh_gate.rs` (new), add `fresh_gate_rejects_conflicting_flags`: `podras brief --fresh --write` exits `2`, writes nothing. Fails at HEAD (flag does not exist).
- [ ] 1.2 Implement `--fresh [SOURCE...]` on `BriefArgs` with `conflicts_with_all(["write", "out_dir", "check", "json"])` (`src/main.rs`); unknown source names in the argument list are a usage error (`2`).

## 2. Gate verdict (red → green)

- [ ] 2.1 RED: add `fresh_gate_passes`: all-fresh fixture → exit `0`, empty stdout.
- [ ] 2.2 Implement the gate path: run the normal brief pipeline for the evaluation date (honoring `--as-of`), filter per-source `staleness` over the selected set (`src/commands.rs`, reusing `src/freshness.rs`).
- [ ] 2.3 GREEN: 2.1 passes.
- [ ] 2.4 RED→GREEN: `fresh_gate_fails_with_hint` — beads observed 10 days prior: gate exits `1`, stderr contains `beads`, `stale`, the observed date, and `bd export`; the same fixture's `podras brief` exits `0`.
- [ ] 2.5 RED→GREEN: `fresh_gate_unknown_exits_2` — selected beads with no export present: exit `2`, stderr names `beads` unknown.
- [ ] 2.6 RED→GREEN: `fresh_gate_narrows_set` — `--fresh beads` with stale whisper exits `0`.

## 3. Hints and invariants

- [ ] 3.1 Add the static hint table in `src/freshness.rs` beside the threshold table: beads → `bd export -o .beads/issues.jsonl`; curation → `podras focus <id>`; git/openspec/whisper → expected source path hint. One test asserts every declared source has a hint.
- [ ] 3.2 Invariant test: `podras brief` on a fixture with two stale sources exits `0` with amber-named reasons — the gate alone enforces (fault-resistance preserved).

## 4. Docs

- [ ] 4.1 Document the gate recipe (one lefthook/CI line) next to the drift-check recipe; include the narrowing example (`--fresh beads curation`).
- [ ] 4.2 Release note: "podras brief --fresh: opt-in source-currency gate; stale sources exit 1 with refresh hints."
