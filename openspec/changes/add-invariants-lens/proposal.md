# Change: Add an invariants lens — first-class hard invariants with `enforced_by` traceability

## Why

Podras has no surface for hard system invariants — always-true properties such
as "every claim carries provenance". They live implicitly in external specs and
design docs; the roadmap lens cannot surface them. `[[no_gos]]` is a poor fit:
no-gos are negated behavior boundaries scoped to what agents must never do,
carry no traceability to what enforces them, and their `enforcement` enum
(`automated`/`human_review`) models curation policing, not by-construction
guarantees. Filed as
[charly-vibes/podras#3](https://github.com/charly-vibes/podras/issues/3).

## What Changes

- Add a fourth decision table `[[invariants]]` to `.podras/roadmap.toml`
  (sibling of `[[no_gos]]`): `id`, `statement`, `enforced_by` (scenario/spec/
  test ref), `enforcement_class` (`by_construction | by_policy | human_review`),
  `revoke_by`. Admission is a human edit of the file — no verb writes it.
- `roadmap` lens renders an Invariants section (statement + `enforced_by` +
  class), bounded and deterministic like bets and no-gos; brief envelope's
  `roadmap{}` gains an additive, bounded `invariants` list.
- Harvest gains mismatch candidates: an invariant whose `enforced_by` ref does
  not resolve; (design-open) a spec scenario enforcing no invariant.
- No-go semantics, health verdict layering, and read-only lens rules are
  unchanged.

**BREAKING: none** — additive optional table; a roadmap file without
`[[invariants]]` parses exactly as before and renders no section.

## Impact

- Affected specs: `roadmap-v1` (file shape, additive envelope, lens, harvest)
- Affected code: `src/roadmap/file.rs` (schema, validation, write-back order),
  roadmap lens render path, `src/harvest/` (new candidate kind), brief JSON
  schema (additive `roadmap.invariants`)
- Repo rule honored: this repository's own `.podras/roadmap.toml` is never
  edited by this change; admission of real invariant rows stays a human
  decision after the tool support lands.
