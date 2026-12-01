# Tasks: add-invariants-lens

TDD per repo rules: each task maps to a red → green → refactor cycle;
refactors are separate commits from features.

## 1. Schema and validation

- [ ] 1.1 Failing test: a roadmap file with one `[[invariants]]` entry parses and
  round-trips `id`, `statement`, `enforced_by`, `enforcement_class`, `revoke_by`
  (`src/roadmap/file.rs`).
- [ ] 1.2 Failing tests: semantic validation — non-slug/duplicate `id` (reuse
  `^[a-z0-9][a-z0-9-]*$`), missing `enforced_by`, unknown `enforcement_class`,
  `revoke_by` present; each aggregates into one `roadmap_invalid` naming
  `invariants[i]`; unknown key fails as `roadmap_parse_error`.
- [ ] 1.3 Implement schema, closed `EnforcementClass` enum, and validation
  (green); write-back order puts `[[invariants]]` after `[[no_gos]]`.
- [ ] 1.4 Refactor: share slug/duplicate-id validation with bets and no-gos.

## 2. Lens and envelope

- [ ] 2.1 Failing test: `podras roadmap` renders an Invariants section
  (statement + `enforced_by` + class) and a file without invariants renders none.
- [ ] 2.2 Failing test: `brief --json` envelope gains additive
  `roadmap.invariants` bounded to 5, `truncation` counts omissions,
  `schema_version` stays `brief.v1`; absent table renders as omission.
- [ ] 2.3 Implement render + envelope (green); no verb writes `[[invariants]]`.

## 3. Harvest candidates

- [ ] 3.1 Failing test: an invariant whose `enforced_by` ref matches no open
  spec scenario emits one `invariant_enforcer_missing` candidate with the
  invariant id as evidence; a resolvable ref emits nothing.
- [ ] 3.2 Design decision (see design.md open question): whether the second
  mismatch kind (spec scenario enforcing no invariant) is worth corpus-wide
  scanning; implement or descope with a note.
- [ ] 3.3 Implement (green); candidates stay advisory and sort by existing
  stable order in `sort_and_dedupe`.

## 4. Docs and sync

- [ ] 4.1 Update README/lens help if the render path is documented there.
- [ ] 4.2 `openspec validate add-invariants-lens --strict` passes; hand the
  proposal for approval before any implementation commit.
