# Spec Delta: brief-v1 output-format contract

## MODIFIED Requirements

### Requirement: Typed agent envelope

The effective output format of every lens verb (`brief`, `roadmap`,
`capabilities`, `harvest`) SHALL be resolved as: an explicit subcommand
`--json` selects the envelope, else the global `--human` selects the
narrative, else the documented auto-detect applies — envelope when stdout is
not a TTY, narrative when it is. `podras brief --json` SHALL emit a typed
envelope carrying only typed fields and enumerations: `schema_version`,
`generated_at`, `sources[]`, `curation{updated_at, confirmed_at}`,
`health{status, basis, signals, owner, reason}`, `truncation{applied,
omitted_counts}`, `head_sha`, `source_hash`, `warnings[]`. Status values SHALL
be enum members, never prose. `podras schema` SHALL emit the envelope's JSON
Schema 2020-12, and every envelope SHALL validate against it. When `--write`
runs with an effective JSON format, the renders SHALL be written first and the
envelope SHALL be the only bytes on stdout; the written-artifacts report SHALL
go to stderr. In the effective Human format, behavior is unchanged: narrative
or written-artifacts report on stdout.

#### Scenario: envelope_schema_conform

- **WHEN** `podras brief --json` runs on a fixture repository and its output is validated against the schema emitted by `podras schema`
- **THEN** validation succeeds under JSON Schema 2020-12 and every status field is an enum member
- **VERIFIES** [[brief.v1.envelope_schema_conform]]

#### Scenario: schema_rejects_non_enum_status

- **WHEN** validation runs against an envelope whose `health.status` or another status field carries a value outside its declared enum
- **THEN** the JSON Schema rejects the document — prose statuses are a contract violation
- **VERIFIES** [[brief.v1.envelope_schema_conform]]

#### Scenario: piped_invocation_defaults_to_envelope

- **WHEN** `podras brief`, `podras brief --write`, or `podras harvest` runs with stdout piped (not a TTY) and no format flag
- **THEN** stdout is exactly one JSON envelope that validates against `podras schema`, and no human progress text appears on stdout

#### Scenario: write_envelope_splits_streams

- **WHEN** `podras brief --write` runs with stdout piped into a JSON parser
- **THEN** `BRIEF.md` and `BRIEF.json` are written, stdout parses as the envelope (`.ok` is `true`), and the `wrote <markdown>, <json>` report line appears on stderr, not stdout

#### Scenario: tty_human_unchanged

- **WHEN** `podras brief` runs on a TTY without format flags, and `podras brief --human` runs piped
- **THEN** the first prints the narrative to stdout and the second prints the narrative to stdout — the global `--human` overrides the non-TTY envelope default
