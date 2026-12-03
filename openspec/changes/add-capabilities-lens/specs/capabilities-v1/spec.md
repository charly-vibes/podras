# capabilities-v1 delta — add the capabilities lens

## ADDED Requirements

### Requirement: Capability lens is a separate render path

`podras capabilities` SHALL render capability inventory, activity, curated
lifecycle, and warnings as its own lens with its own envelope
(`schema_version = "capabilities.v1"`) and SHALL NOT add a capabilities object
to the brief envelope or a capability section to `BRIEF.md` or `ROADMAP.md`.
Activity and lifecycle SHALL never be inferred from focus, bets, or parked
entries; focus, bets, and parked entries SHALL never be inferred from
capability status.

#### Scenario: lens_separate_from_now_and_why_lenses

- **WHEN** `podras capabilities --json`, `podras brief --json`, and `podras roadmap --json` run on a fixture repository that has an in-flight capability, a curation focus, and a bet
- **THEN** the capabilities envelope carries the inventory and its warnings, the brief envelope carries no capabilities object, the roadmap envelope carries no capabilities object, no capability id appears as focus or as a bet, no bet or focus entry appears as a capability status input, and all three commands exit 0
- **VERIFIES** [[capabilities.v1.lens_separate_from_now_and_why_lenses]]

#### Scenario: capability_content_in_brief_sections_is_a_violation

- **WHEN** `podras brief --json` runs on a repository whose curated file marks a capability `deprecated`
- **THEN** the brief's computed sections contain no capability id and no lifecycle member — rendering capability status inside the now-lens is a lens-separation violation
- **VERIFIES** [[capabilities.v1.lens_separate_from_now_and_why_lenses]]

### Requirement: Capability definitions are linked, never duplicated

`podras capabilities` SHALL derive capability ids from the directory names
under `openspec/specs/`, `requirement_count` from `### Requirement:` headers
in each capability's `spec.md`, and in-flight change ids from directory names
under active (non-`archive/`) change deltas. The lens SHALL NOT store or
restate requirement text. An absent, unlistable, or unreadable openspec store
SHALL degrade to an empty inventory with a missing evidence row, exit 0.

#### Scenario: capability_inventory_derived_from_openspec_tree

- **WHEN** `podras capabilities --json` runs on a fixture repository holding two spec directories (one with three `### Requirement:` headers, one with none), one active change carrying a delta for the first capability, and one archived change carrying a delta for the second
- **THEN** the envelope lists both ids sorted ascending with requirement counts 3 and 0, the first carries the active change id as in-flight and activity `in-flight`, the second carries an empty in-flight list and activity `quiescent`, the archived change appears in no in-flight list, and the command exits 0
- **VERIFIES** [[capabilities.v1.capability_inventory_derived_from_openspec_tree]]

#### Scenario: absent_openspec_store_renders_empty_inventory

- **WHEN** `podras capabilities --json` runs on a fixture repository with no `openspec/` root, and twice more at the same `--as-of`
- **THEN** the envelope carries `capabilities: []`, the evidence row reports the openspec source missing, no warning names a capability, the command exits 0, and the two runs are identical apart from `generated_at`
- **VERIFIES** [[capabilities.v1.capability_inventory_derived_from_openspec_tree]]

### Requirement: Curated capability state file shape and closed lifecycles

`.podras/capabilities.toml` SHALL be optional and SHALL hold only an optional
top-level `last_reviewed` and `[[capabilities]]` entries with a unique slug
`id` and a `status` from the closed enum `experimental|stable|deprecated`,
plus optional `owner`, `since`, `superseded_by`. Humans SHALL be the only
writers. A TOML syntax error or unknown key SHALL fail as
`capabilities_parse_error`; semantic violations SHALL aggregate into one
`capabilities_invalid`; no other command SHALL read the file.

#### Scenario: capabilities_file_shape

- **WHEN** a capabilities file with `last_reviewed` and two entries parses, and second and third files carry a duplicate id, a non-slug id, and an unknown key respectively
- **THEN** the parsed entries round-trip equal to the written entries, the duplicate id and the non-slug id each aggregate into one `capabilities_invalid` naming the entry and rule, and the unknown key is rejected as `capabilities_parse_error`
- **VERIFIES** [[capabilities.v1.capabilities_file_shape]]

#### Scenario: lifecycle_enum_closed

- **WHEN** capability files carry every declared `status` member, then one entry with `status = "frozen"`
- **THEN** the valid file parses with its enum members intact and the `frozen` entry is rejected with `capabilities_invalid` naming the entry, the offending value, and the closed enum — no lifecycle meaning may enter except by extending the enum
- **VERIFIES** [[capabilities.v1.capabilities_file_shape]]

### Requirement: Activity is derived; lifecycle is curated; neither is inferred

`activity` SHALL be `in-flight` exactly when the in-flight change list is
non-empty and `quiescent` otherwise, and SHALL use only that vocabulary.
`lifecycle_status` SHALL be the curated `status` when an entry with a matching
id exists and `null` otherwise; the lens SHALL NOT default, derive, or
normalize it. Rendering a derived value as lifecycle, or a curated value as
activity, SHALL be a violation.

#### Scenario: activity_never_labeled_lifecycle

- **WHEN** `podras capabilities --json` runs on a fixture repository with one quiescent capability that has no curated entry and one in-flight capability curated `stable`
- **THEN** the first reports `activity = "quiescent"` and `lifecycle_status = null`, the second reports `activity = "in-flight"` and `lifecycle_status = "stable"`, no record reports a derived lifecycle member, and no record reports curated activity — activity values are only `in-flight` and `quiescent`, lifecycle values only the enum members or null
- **VERIFIES** [[capabilities.v1.activity_never_labeled_lifecycle]]

### Requirement: Curated annotations are linked, flagged, and never enforced by mutation

Every curated entry SHALL resolve to an `openspec/specs/<id>/` directory; an
unresolvable id SHALL emit one `unknown_curated_id` warning and SHALL never
be silently dropped. An active delta targeting an id with no spec directory
SHALL emit one `orphan_delta` warning naming the change and the target. A
curated `deprecated` capability with a non-empty in-flight list SHALL emit
one `deprecated_capability_touched` warning. Nothing SHALL be mutated.

#### Scenario: orphan_delta_and_unknown_curated_id_flagged_only

- **WHEN** `podras capabilities --json` runs on a fixture repository holding an active change delta for `draft-cap` with no `openspec/specs/draft-cap/` directory, a curated entry whose id is `brief-v1` spelled `bref-v1`, and a curated `deprecated` capability with one in-flight delta, then the repository tree and the curated file are compared before and after
- **THEN** the envelope carries one `orphan_delta` naming `draft-cap` and its change, one `unknown_curated_id` naming `bref-v1`, one `deprecated_capability_touched` naming the deprecated id, the `bref-v1` entry is present as the warning and absent from the inventory, and no repository or curated byte changed
- **VERIFIES** [[capabilities.v1.orphan_delta_and_unknown_curated_id_flagged_only]]

### Requirement: Capability warnings are named advisories, never a verdict

Warnings SHALL be `CapabilitiesWarningKind` values carried in the envelope's
`warnings[]` as `{code, subject, detail}`, sorted by code then subject, and
SHALL never name a capability dropped by the bound. The capabilities envelope
SHALL have no verdict field; the exit code SHALL stay 0 whenever warnings
fire, and no repository, curated, tracker, or openspec byte SHALL change
because a warning fired.

#### Scenario: capability_warnings_advisory_exit_zero

- **WHEN** `podras capabilities --json` runs on small fixture repositories, each with at most three capabilities so none is truncated, respectively holding the four warning conditions of this capability
- **THEN** each envelope's `warnings[]` carries exactly its expected codes in code-then-subject order, every envelope has no verdict member, every command exits 0, and no repository or curated byte changed
- **VERIFIES** [[capabilities.v1.capability_warnings_advisory_exit_zero]]

#### Scenario: promoting_a_warning_to_a_verdict_is_a_violation

- **WHEN** any capability warning fires
- **THEN** the envelope gains no verdict or health member and the exit stays 0 — promoting a capability warning into a verdict is a layering violation
- **VERIFIES** [[capabilities.v1.capability_warnings_advisory_exit_zero]]

### Requirement: Bounded, deterministic capabilities envelope

The envelope SHALL carry `schema_version = "capabilities.v1"`, an evidence row
for the openspec source, `capabilities[]` entries sorted by `id` and bounded
to 25 with declared `truncation`, and warnings computed over retained entries.
An absent curated file SHALL be a present lens with null lifecycle on every
entry; absent and empty SHALL NOT collapse into distinct outputs beyond that.
Identical inputs at the same `--as-of` SHALL produce identical output apart
from `generated_at`.

#### Scenario: capabilities_envelope_deterministic_bounded

- **WHEN** `podras capabilities --json` runs on a fixture repository with 27 spec directories where the alphabetically last two would fire `orphan_delta` if retained, twice at the same `--as-of`
- **THEN** exactly 25 entries survive sorted by id, `truncation.applied` is true with `truncation.omitted_counts.capabilities = 2`, no warning names a dropped id, the evidence row reflects the openspec source, the envelope reports `schema_version = "capabilities.v1"`, and the two runs are identical apart from `generated_at`
- **VERIFIES** [[capabilities.v1.capabilities_envelope_deterministic_bounded]]

#### Scenario: absent_curated_file_is_a_present_lens

- **WHEN** `podras capabilities --json` runs on a fixture repository with spec directories and no `.podras/capabilities.toml`
- **THEN** the envelope is a present lens listing every spec directory with `lifecycle_status = null`, carries no `unknown_curated_id` and no `capabilities_review_overdue` warning, exits 0, and differs from an empty-but-present curated file only in that nothing is curated
- **VERIFIES** [[capabilities.v1.capabilities_envelope_deterministic_bounded]]

### Requirement: In-flight lists are bounded and deterministic

Each capability entry's `in_flight` list SHALL be sorted by change id and
bounded to 10, with `in_flight_total` declaring the full pre-bound count.
Warnings SHALL be computed over the full
in-flight set before the bound —
`deprecated_capability_touched` SHALL fire when any in-flight delta exists,
whether or not that delta's id survives the bound — and no warning SHALL
name a dropped id. Identical inputs at the same `--as-of` SHALL produce
identical output apart from `generated_at`.

#### Scenario: in_flight_list_bounded

- **WHEN** `podras capabilities --json --as-of <date>` runs twice on a fixture repository holding one curated `deprecated` capability with 15 active deltas targeting it, then the two runs are compared and the envelope entry examined
- **THEN** the entry's `in_flight` list carries exactly 10 change ids in ascending id order with the omission declared, `deprecated_capability_touched` fires exactly once, no warning names one of the 5 dropped ids, the entry count stays within the declared bound, every command exits 0, and the two runs are identical apart from `generated_at`
- **VERIFIES** [[capabilities.v1.in_flight_list_bounded]]

### Requirement: Read-only lens with an agent-facing surface

`podras capabilities [--json] [--as-of <date>] [--write] [--schema]` SHALL be
the lens surface. `--write` SHALL emit committed `CAPABILITIES.md` (lens only)
and `CAPABILITIES.json` (the capabilities envelope) with generated-artifact
semantics. A malformed or unreadable curated file SHALL be a hard domain error
from this command only. No podras command SHALL write the curated file or any
byte of the openspec tree. `podras init` SHALL add the capabilities AGENTS.md
line idempotently.

#### Scenario: capabilities_read_only_surface

- **WHEN** `podras capabilities --json --as-of <date>` and `podras capabilities --write --as-of <date>` each run twice on an unchanged fixture repository, then the curated file is corrupted and the command runs, then `podras init` runs twice
- **THEN** the two JSON payloads are equal after removing `generated_at`, the two renders differ only in `generated_at`, `CAPABILITIES.md` carries lens sections only, `CAPABILITIES.json` carries the capabilities envelope, no byte outside the `--write` targets changed, the corrupted file is a `capabilities_parse_error` or `capabilities_invalid` domain error from `podras capabilities` with a non-zero exit and no render written, the AGENTS.md block contains the capabilities line with the second init byte-identical, and `podras capabilities --schema` emits a schema whose instance validates the envelope
- **VERIFIES** [[capabilities.v1.capabilities_read_only_surface]]

### Requirement: Committed capability render is generated, never authored

`CAPABILITIES.md` and `CAPABILITIES.json` SHALL be regenerated only by
`podras capabilities --write`; hand edits SHALL be overwritten by the next
run. The committed-render drift gate SHALL cover both files when they are
committed: regenerating and diffing SHALL exit non-zero when a committed
render no longer matches live evidence.

#### Scenario: capability_render_drift_detected

- **WHEN** the drift gate runs on a fixture repository whose committed `CAPABILITIES.md` was hand-edited to add a capability row, and again after `podras capabilities --write` regenerates it
- **THEN** the first run exits non-zero naming the drifted file and the second passes, and the regenerated file no longer contains the hand-added row
- **VERIFIES** [[capabilities.v1.capability_render_drift_detected]]
