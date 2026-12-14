//! Purpose: the version-matched agent guide served by `podras agents-doc`.
//!
//! Responsibilities:
//! - hold the guide text: a leading `trigger:` line, the orientation body,
//!   and exactly one `<!-- always -->` section carrying podras's focus and
//!   roadmap rules;
//! - stay static: ddl captures the guide per podras version, so it must not
//!   depend on repository state.
//!
//! Rationale: contract from DDL-5e98.2.7 — print markdown to stdout and exit
//! 0; ddl uses the trigger line as the guide index entry and copies the
//! always section verbatim into the root agent block.

/// The full guide printed by `podras agents-doc`.
pub const GUIDE: &str = "\
trigger: when orienting in a podras-managed repository — run `podras brief --json` first

# podras guide

podras renders the per-repository project status brief for humans and AI
agents.

## Orientation

- Run `podras brief --json` first; it is the machine-readable status contract.
- `podras roadmap` renders the roadmap lens: identity, bets, and boundaries.
- `podras capabilities` joins the derived inventory with curated state.
- Check freshness before inference: stale or missing sources are warnings,
  not facts.
- Never hand-edit committed renders; regenerate them with `podras brief --write`.

## Curation

- `podras focus <id>` selects the focus item; `podras park <id>` parks it
  until a resurface trigger; `podras bet` curates the bet lifecycle.
- Beads owns issue lifecycle; focus is intent, not permission.

<!-- always -->
- Never silently change focus or unpark an item; ask the human and use the verbs.
- Roadmap `later`/`shaping`/`deferred` items are not requirements; no-gos are hard constraints.
- Never edit `.podras/roadmap.toml`; admission, deferral and kill are human decisions.
<!-- /always -->
";
