# Tasks

## 1. Verb surface (red → green)

- [ ] 1.1 RED: in `tests/drift_gate.rs`, add `check_noop_without_renders`: fixture repo with no committed renders → `podras brief --check` exits `0`, writes nothing; fixture with only `BRIEF.md` → exits `2`. Fails at HEAD (flag does not exist).
- [ ] 1.2 Implement `--check` on `BriefArgs` with `conflicts_with_all(["write", "json", "out_dir"])` (`src/main.rs`); unknown-flag misuse exits `2`.
- [ ] 1.3 GREEN: 1.1 passes.

## 2. Port the gate semantics (red → green)

- [ ] 2.1 RED: add `check_detects_stale_render`: committed pair passes (`0`, empty stdout), add a commit without re-rendering → exit `1`, stderr names the divergent artifact, `BRIEF.md`/`BRIEF.json` byte-identical before and after.
- [ ] 2.2 Port date resolution from `scripts/guards/brief-drift.sh`: explicit arg → `PODRAS_DRIFT_AS_OF` → recorded `as_of` → `generated_at` date prefix; add `check_explicit_date_wins` and a pre-`as_of` render fixture.
- [ ] 2.3 Port volatile/clone-local normalization verbatim; add a fixture whose clone-local fields differ but content matches (exit `0`).
- [ ] 2.4 GREEN: all §2 tests pass; render pair never written (assert byte-identity in every test).

## 3. Script delegation (same change)

- [ ] 3.1 Rewrite `scripts/guards/brief-drift.sh` to exec `PODRAS_BIN brief --check "$@"`, preserving exit codes and stderr prefix (`brief-drift:`).
- [ ] 3.2 `just brief-drift` green in the podras repo; existing `tests/drift_gate.rs` script tests pass unchanged (they exercise the wrapper now).
- [ ] 3.3 Delete any parity scaffolding from §2 that compared script vs verb — one implementation remains.

## 4. Docs

- [ ] 4.1 Document the gate recipe for consumer repos (one lefthook/CI line: `podras brief --check`) in `book`/`docs` next to the adoption guide.
- [ ] 4.2 Release note: "podras brief --check: committed-render drift gate, previously podras-repo-only, now available in every adopted repository."
