# Design: add-invariants-lens

## Context

Filed as charly-vibes/podras#3. The roadmap file (`src/roadmap/file.rs`) owns
three tables (`[identity]`, `[[bets]]`, `[[no_gos]]`) with closed enums and
aggregated semantic validation. The lens renders enums and constraints, never
prose. Harvest candidates are proposals, never decisions. This repo's own
`.podras/roadmap.toml` is human-admitted; agents never edit it.

## Goals / Non-Goals

- Goals: index always-true properties with traceability to their enforcer;
  honest taxonomy of guarantee strength; bounded deterministic render.
- Non-Goals: enforcing invariants by mutation (podras never mutates on
  no-go/invariant match); moving enforcement of external tools into podras;
  editing this repo's roadmap file as part of the change.

## Decisions

- Decision: `enforcement_class` is a NEW closed enum, separate from the
  no-go `Enforcement` enum. The axes differ (guarantee strength vs curation
  policing); sharing a type would couple their futures.
  Alternatives considered: reuse `Enforcement` — rejected, models the wrong
  axis (per issue #3, axis 3).
- Decision: `enforced_by` is a single non-empty string ref (scenario/spec/test
  id), not a list. One canonical enforcer keeps the index honest; multiple
  enforcers get multiple rows.
  Alternatives considered: `enforced_by = []` list — rejected for now; add
  later if a real invariant needs it.
- Decision: harvest validates only `invariant_enforcer_missing` (ref
  resolution). The "scenario enforcing no invariant" direction requires
  corpus-wide spec scanning and an assumption that every scenario needs an
  invariant — likely noise. Descope unless a real store shows the need.

## Risks / Trade-offs

- Risk: fourth table grows parse/write-back/validate surface → mitigated by
  sharing the slug/duplicate validation helpers (task 1.4 refactor).
- Risk: `enforced_by` refs go stale as external specs evolve → the harvest
  candidate is exactly the detector; renders stay advisory.

## Migration Plan

Additive table; no migration. A file without `[[invariants]]` parses and
renders as today. Rollback: drop the table; old parsers ignore unknown
`[[invariants]]`? — no: current `podras` rejects unknown keys with
`roadmap_parse_error`, so old binaries reading a new file fail loudly; ship
the tool upgrade together with the first admitted rows.

## Open Questions

- Does the reverse harvest direction (spec scenario enforcing no invariant)
  earn its scan cost? Default: descope (tasks 3.2).
