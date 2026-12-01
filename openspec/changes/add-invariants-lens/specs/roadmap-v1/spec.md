## MODIFIED Requirements

### Requirement: Roadmap state file shape and closed lifecycles

`podras roadmap` SHALL read `.podras/roadmap.toml` holding exactly `[identity]`,
`[[bets]]`, `[[no_gos]]`, and `[[invariants]]`. `horizon`, `status`,
`enforcement`, and `enforcement_class` SHALL be members of their closed enums;
`review_or_kill` SHALL be present exactly for `committed` and `building` bets
and `revive_when` exactly for `deferred` bets; every invariant SHALL carry
`enforced_by` and `revoke_by`. A TOML syntax error or unknown key or enum
member SHALL fail as `roadmap_parse_error`; every semantic violation SHALL
aggregate into one `roadmap_invalid` error.

#### Scenario: roadmap_file_shape

- **WHEN** a roadmap file at the default path with `[identity]`, `[[bets]]`, `[[no_gos]]`, and `[[invariants]]` entries is parsed and written back, and a second file has a duplicate bet id, a non-slug id, a 61-character title, and `appetite_weeks = 0`
- **THEN** the parsed identity, bets, no-gos, and invariants round-trip equal to the written entries; the invalid file is rejected as one `roadmap_invalid` error naming every violation; and a file with an unknown key is rejected as `roadmap_parse_error`
- **VERIFIES** [[roadmap.v1.roadmap_file_shape]]

#### Scenario: bet_lifecycle_enums

- **WHEN** roadmap files carry every declared `status` and `horizon` member, then one committed bet without `review_or_kill`, one deferred bet without `revive_when`, and one committed bet carrying `revive_when`
- **THEN** the valid file parses with the declared enum members intact, and each invalid file is rejected with `roadmap_invalid` naming the offending bet and rule
- **VERIFIES** [[roadmap.v1.bet_lifecycle_enums]]

### Requirement: Additive, bounded, deterministic envelope

The brief envelope SHALL gain an optional `roadmap{}` (`identity`, `bets`,
`no_gos`, `invariants`, `review_due`, `warnings`, `truncation`) while
`schema_version` stays `"brief.v1"`. An absent file omits it; zero bets render
a lens. Bets, no-gos, and invariants SHALL be bounded to 5 each; `truncation`
SHALL count only those, never the brief's parked omissions. `review_due` and
every warning SHALL be computed over the retained bets. `--write` SHALL emit a
lens-only `ROADMAP.md` and full-envelope `ROADMAP.json`.

#### Scenario: roadmap_envelope_additive_bounded

- **WHEN** `podras brief --json` runs on a repository with no roadmap file, on one with a roadmap file whose bets are empty, and on one with seven bets, seven no-gos, and seven invariants where the bound drops a `shipped` bet without an epic (which would otherwise fire `bet_epic_missing`) and a `killed` bet, twice each at the same `--as-of`
- **THEN** the first envelope carries no `roadmap` object, the second carries a present lens with `bets: []` and an identity row, the third keeps exactly five bets in the declared status-rank then `admitted_at` then `id` order and five no-gos and five invariants by `id` with `truncation.applied = true` and `omitted_counts` naming bets, no_gos, and invariants, no warning names a dropped bet, `review_due` reflects the retained bets only, every envelope reports `schema_version = "brief.v1"`, and the two runs of each case are identical apart from `generated_at`
- **VERIFIES** [[roadmap.v1.roadmap_envelope_additive_bounded]]

#### Scenario: rows_exceeding_the_bound_are_counted

- **WHEN** the roadmap file holds seven bets and seven no-gos
- **THEN** exactly five bets and five no-gos survive in the declared order and `truncation.omitted_counts` names bets and no_gos; dropping rows without accounting would violate the additive-bounded contract
- **VERIFIES** [[roadmap.v1.roadmap_envelope_additive_bounded]]

## ADDED Requirements

### Requirement: Invariants are always-true properties with named enforcers

`[[invariants]]` entries SHALL carry `id`, `statement`, `enforced_by` (a
scenario, spec, or test reference), `enforcement_class`
(`by_construction | by_policy | human_review`), and `revoke_by`. The lens SHALL
render, per invariant, the statement's id, its `enforced_by` reference, and its
`enforcement_class` — never rewritten prose. No verb SHALL create, edit, or
remove an invariant: admission and revocation are human edits of the file, and
`revoke_by` SHALL state the human bar for revocation.

#### Scenario: invariants_render_statement_and_enforcer

- **WHEN** `podras roadmap` runs on a repository whose roadmap file declares one `[[invariants]]` entry with `enforced_by = "claims-adjudication/adopt-applies"` and `enforcement_class = "by_construction"`
- **THEN** the Invariants section names the invariant id, the `enforced_by` reference, and the class, and a repository whose roadmap file declares no invariants renders no Invariants section
- **VERIFIES** [[roadmap.v1.invariants_render_statement_and_enforcer]]

#### Scenario: no_verb_writes_invariants

- **WHEN** any roadmap verb or brief run executes against a repository whose roadmap file declares `[[invariants]]`
- **THEN** no command exits nonzero, no repository or tracker byte changes, and no roadmap verb offers an invariant mutation — admission stays a human edit
- **VERIFIES** [[roadmap.v1.invariants_render_statement_and_enforcer]]

### Requirement: Harvest flags invariants whose enforcer is missing

An admitted invariant whose `enforced_by` reference resolves to no known
scenario, spec, or test id SHALL emit one `invariant_enforcer_missing` roadmap
warning naming the invariant id and the unresolved reference. The warning SHALL
be advisory: exit 0, no verdict change, no roadmap byte change. An invariant
whose reference resolves SHALL emit nothing.

#### Scenario: stale_enforced_by_ref_is_flagged

- **WHEN** `podras brief --json` runs on a fixture repository whose roadmap file declares an invariant with `enforced_by` naming no known scenario, spec, or test id, and a second fixture whose invariant references an existing scenario id
- **THEN** the first emits exactly one `invariant_enforcer_missing` warning naming the id and reference, the second emits none, both exits stay 0, `health.signals` carries no roadmap code, and no roadmap, curation, or tracker byte changes
- **VERIFIES** [[roadmap.v1.stale_enforced_by_ref_is_flagged]]
