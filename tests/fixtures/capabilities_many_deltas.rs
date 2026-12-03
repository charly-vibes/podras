//! Purpose: shared many-delta capability fixture for lens tests.
//!
//! Responsibilities:
//! - build a temporary repository holding one spec directory targeted by a
//!   large set of active change deltas (the serviceradar shape);
//! - keep the delta ids zero-padded and inserted in descending order so a
//!   missing sort or bound shows up as a wrong in-flight list.
//!
//! Rationale: the in-flight bound only becomes observable once one capability
//! is targeted by more active deltas than the bound, so the fixture is shared
//! and deterministic instead of rebuilt inline per test.

#![allow(dead_code)]

use crate::common::TempRepo;

/// The single capability every delta in this fixture targets.
pub(crate) const MANY_DELTA_CAPABILITY: &str = "telemetry";

/// Number of active change deltas targeting [`MANY_DELTA_CAPABILITY`].
pub(crate) const MANY_DELTA_COUNT: usize = 15;

/// The zero-padded change id of the `index`-th delta, ascending.
pub(crate) fn delta_change_id(index: usize) -> String {
    format!("add-delta-{index:02}")
}

/// A repository whose one capability is targeted by [`MANY_DELTA_COUNT`]
/// active deltas, inserted in descending id order with nothing archived.
pub(crate) fn many_deltas_repo() -> TempRepo {
    let repo = TempRepo::new();
    repo.write(
        &format!("openspec/specs/{MANY_DELTA_CAPABILITY}/spec.md"),
        "## Purpose\n\nTelemetry pipeline.\n\n\
         ### Requirement: Export counters\nShip counters hourly.\n\
         ### Requirement: Sample traces\nKeep one trace in a hundred.\n\
         ### Requirement: Bound memory\nDrop spans over budget.\n",
    );
    for index in (0..MANY_DELTA_COUNT).rev() {
        let change = delta_change_id(index);
        repo.write(
            &format!("openspec/changes/{change}/specs/{MANY_DELTA_CAPABILITY}/spec.md"),
            "## ADDED Requirements\n\n### Requirement: Covered\nAlready handled.\n",
        );
    }
    repo
}
