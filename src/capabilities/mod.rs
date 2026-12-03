//! Purpose: model the capabilities lens — the third, envelope-independent lens.
//!
//! Responsibilities:
//! - [`inventory`] derives capability ids, requirement counts, and in-flight
//!   change ids from the openspec tree (decision 28);
//! - [`file`] models the optional human-curated `.podras/capabilities.toml`
//!   decision record (decision 30).
//!
//! Rationale: definitions are linked, never duplicated, and lifecycle is
//! curated while activity is derived — the two axes are never conflated
//! (decision 29). Later slices add the join/warnings layer and the render.
//!
pub mod file;
pub mod inventory;
pub mod render;
pub mod warnings;
