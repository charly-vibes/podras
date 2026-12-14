# Spec Delta: brief-v1 drift check verb

## ADDED Requirements

### Requirement: Brief drift check verdict

`podras brief --check [YYYY-MM-DD]` SHALL verify committed renders by regenerating the
pair into a temporary directory and diffing normalized content. The evaluation date
SHALL resolve in order: the explicit argument, `PODRAS_DRIFT_AS_OF`, the render's
recorded `as_of`, its `generated_at` date prefix. It SHALL exit `0` on a match, `1` on
drift naming the divergent artifact on stderr, and `2` on usage or dependency errors.

#### Scenario: check_detects_stale_render

- **WHEN** `podras brief --check` runs in a fixture repository with a committed render pair, and again after the fixture gains a commit without re-rendering
- **THEN** the first run exits `0` with empty stdout, the second exits `1` naming the divergent render on stderr, and `BRIEF.md` and `BRIEF.json` are byte-identical before and after both runs

#### Scenario: check_explicit_date_wins

- **WHEN** `podras brief --check 2026-01-15` runs in a repository whose committed render records `as_of = 2026-02-01`
- **THEN** the check evaluates at `2026-01-15` and reports drift because the committed render was built for a different date

### Requirement: Brief drift check safety and scope

`podras brief --check` SHALL never write the working tree and SHALL emit nothing on
stdout in the matching case. It SHALL be a no-op exiting `0` when the repository has no
committed renders, SHALL refuse a half-present render pair with exit `2`, and SHALL
conflict with `--write`, `--json`, and `--out-dir`. The repository guard script
(`scripts/guards/brief-drift.sh`) SHALL delegate to the verb so exactly one
implementation exists. Gate wiring in lefthook/CI remains opt-in.

#### Scenario: check_noop_without_renders

- **WHEN** `podras brief --check` runs in a repository with no committed renders
- **THEN** it exits `0` without writing any file; a repository with only `BRIEF.md` present exits `2`

#### Scenario: check_rejects_conflicting_flags

- **WHEN** `podras brief --check --write` or `podras brief --check --json` runs
- **THEN** the invocation is rejected as a usage error with exit `2` and neither render files nor stdout output are produced
