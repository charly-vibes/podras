# Tasks: add-capabilities-lens

TDD throughout: every numbered task is a red→green cycle; refactorings are
separate tasks (5.x). Fixtures are throwaway repos under `tests/fixtures/`,
built by the existing fixture helpers.

## 1. Inventory reader (derived axis)

- [ ] 1.1 Red: inventory from a fixture openspec tree lists spec-directory ids
      sorted, `requirement_count` from `### Requirement:` headers, in-flight
      change ids from active (non-archive) `changes/<change>/specs/<capability>/`
      directories; include a many-deltas fixture (≥15 active deltas on one
      capability — the serviceradar shape) asserting the in-flight bound of 10
- [ ] 1.2 Red: archived change deltas never appear as in-flight; unreadable
      spec file contributes zero requirements; absent `openspec/` root yields
      an empty inventory and a missing evidence row
- [ ] 1.3 Green: implement `src/capabilities/inventory.rs` on the
      `src/readers/specs.rs` discipline (dependency-free, cheapest read)
- [ ] 1.4 Refactor: extract any duplicated directory-walk logic with
      `src/readers/specs.rs` only if it is a true duplicate

## 2. Curated state file

- [ ] 2.1 Red: `.podras/capabilities.toml` parse/round-trip — `last_reviewed`,
      `[[capabilities]]` with `id`/`status`/optional `owner`/`since`/
      `superseded_by`; mirror `src/roadmap/file.rs` error taxonomy
- [ ] 2.2 Red: closed-enum and semantic rejections — duplicate id, non-slug
      id → one aggregated `capabilities_invalid`; unknown key →
      `capabilities_parse_error`
- [ ] 2.3 Green: implement `src/capabilities/file.rs`; absent file is legal
      (`None`), distinct from empty

## 3. Join, activity, warnings

- [ ] 3.1 Red: activity derivation — `in-flight` iff in-flight list non-empty,
      else `quiescent`; `lifecycle_status` is curated value or null, never
      defaulted
- [ ] 3.2 Red: the four warnings — `deprecated_capability_touched`,
      `orphan_delta`, `unknown_curated_id`, `capabilities_review_overdue`
      (absent `last_reviewed` ⇒ unknown, passed ⇒ stale); sorted by code then
      subject; computed over retained entries only
- [ ] 3.3 Green: implement `src/capabilities/warnings.rs`
      (`CapabilitiesWarningKind`, serde `snake_case`)

## 4. Envelope, render, command surface

- [ ] 4.1 Red: `podras capabilities --json` — capabilities.v1 envelope,
      evidence row, bound 25 by id, per-entry `in_flight` bound 10 with
      declared omission, `truncation{applied, omitted_count}`,
      byte-identical apart from `generated_at` under `--as-of`
- [ ] 4.2 Red: narrative render — lens sections only, enums and constraints,
      no prose; empty inventory on openspec-less repos renders without error
- [ ] 4.3 Green: `src/capabilities/render.rs` + `src/commands.rs` wiring
      (`--json`, `--as-of`, `--write`, `--schema`)
- [ ] 4.4 Red: `podras capabilities --schema` emits a JSON Schema that a
      produced envelope validates against

## 5. Committed render, drift gate, init, docs

- [ ] 5.1 Red: `--write` emits `CAPABILITIES.md` + `CAPABILITIES.json`,
      generated-artifact semantics, second `--write` idempotent
- [ ] 5.2 Red: drift gate covers committed CAPABILITIES renders (hand edit →
      non-zero; regenerate → pass)
- [ ] 5.3 Green: `src/write.rs` + `scripts/guards/` coverage
- [ ] 5.4 Red: `podras init` adds the one capabilities AGENTS.md line;
      idempotent second init byte-identical
- [ ] 5.5 Docs: README command table row, `docs/src/cli.md` reference,
      `docs/design.md` already carries decisions 27–33 (no new prose beyond
      reference updates)
- [ ] 5.6 Refactor: share envelope scaffolding (`ok`, `envelope_version`,
      `as_of`, `generated_at`) with the brief writer if it is a true duplicate

## 6. Validation (gate for done)

Scope note: the post-ship *value* experiments (5 unfamiliar-dev pilot;
2-week dogfood with usage telemetry; control arm = `openspec list --specs`
+ git + ADR/docs, never bare grep) are dossier-owned
(pinky `project-orientation-questions`, open questions) — not implementation
tasks. Kill experiment 1 (public-repo lifecycle sweep) is already executed
and recorded in design.md; implementation claims only the join, never
enumeration.

- [ ] 6.1 Cold capability test — a stranger predicts which capabilities are
      in flight and which are deprecated from `CAPABILITIES.md` alone
- [ ] 6.2 Never-manufactured test — curated `deprecated` + in-flight delta ⇒
      exactly one `deprecated_capability_touched`, exit 0, nothing mutated;
      un-curated capability ⇒ `lifecycle_status = null`, never inferred
- [ ] 6.3 Determinism test — same tree + curated file + `--as-of`, twice ⇒
      byte-identical apart from `generated_at`, including which entries
      survived the bound
- [ ] 6.4 Fleet sweep: add the lens to `scripts/validation/fleet_sweep.py`
      checks; repos without openspec render empty inventories and pass;
      update the baseline note in `docs/design.md`
