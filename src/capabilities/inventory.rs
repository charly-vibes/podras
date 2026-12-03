//! Purpose: derive the capability inventory from the openspec tree.
//!
//! Responsibilities:
//! - list `openspec/specs/<id>/` directory names as capability ids, sorted;
//! - count `### Requirement:` headers in each capability's `spec.md`;
//! - list in-flight change ids from active (non-archive)
//!   `changes/<change>/specs/<capability>/` directories, capped at
//!   [`IN_FLIGHT_BOUND`] with the full count kept alongside;
//! - report active deltas whose capability has no spec directory as orphans.
//!
//! Rationale: same discipline as `crate::readers::specs` — cheap,
//! dependency-free, best-effort. An absent or unlistable store yields an
//! empty inventory with `store_present == false`, never an error (decisions
//! 28 and 32); unreadable files contribute zero. Directory walking is shared
//! with the spec reader because the walk rules are identical, not similar.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::readers::specs::{child_directories, directory_name};

/// Active-delta names are in-flight work; archive is history.
///
/// Same value as the `readers::specs` archive sentinel, published here as
/// part of the inventory contract.
pub const ARCHIVE_DIR: &str = "archive";

/// Maximum in-flight change ids kept per capability entry.
pub const IN_FLIGHT_BOUND: usize = 10;

/// The markdown document counted for requirements.
const SPEC_FILE: &str = "spec.md";

/// Line-start marker whose occurrences size a capability.
const REQUIREMENT_MARKER: &str = "### Requirement:";

/// The openspec tree's derived capability view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityInventory {
    /// One entry per spec directory, sorted by id ascending.
    pub capabilities: Vec<CapabilityEntry>,
    /// Active deltas whose capability has no spec directory, sorted by
    /// (capability, change). Never bounded.
    pub orphan_deltas: Vec<OrphanDelta>,
    /// False only when `openspec/` is absent or unlistable.
    pub store_present: bool,
}

/// The inventory entry for one capability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityEntry {
    /// Directory name under `openspec/specs/`.
    pub id: String,
    /// `### Requirement:` occurrences in the capability's `spec.md`;
    /// zero when the file is unreadable.
    pub requirement_count: usize,
    /// In-flight change ids, sorted ascending, capped at [`IN_FLIGHT_BOUND`].
    pub in_flight: Vec<String>,
    /// Full in-flight count before the cap.
    pub in_flight_total: usize,
}

/// An active delta whose capability has no spec directory.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct OrphanDelta {
    /// Capability name the delta targets without a backing spec directory.
    pub capability: String,
    /// Change id carrying the delta.
    pub change: String,
}

/// Read the derived capability inventory for the repository.
///
/// Never fails and never panics: unreadable directories contribute nothing
/// and unreadable spec files contribute zero requirements.
pub fn read(repo: &Path) -> CapabilityInventory {
    let openspec = repo.join("openspec");
    if fs::read_dir(&openspec).is_err() {
        return CapabilityInventory {
            capabilities: Vec::new(),
            orphan_deltas: Vec::new(),
            store_present: false,
        };
    }

    let mut entries: BTreeMap<String, CapabilityEntry> = BTreeMap::new();
    if let Some(spec_directories) = child_directories(&openspec.join("specs"), false) {
        for directory in spec_directories {
            let id = directory_name(&directory);
            entries.insert(
                id.clone(),
                CapabilityEntry {
                    id,
                    requirement_count: count_requirements(&directory.join(SPEC_FILE)),
                    in_flight: Vec::new(),
                    in_flight_total: 0,
                },
            );
        }
    }

    let mut orphan_deltas: Vec<OrphanDelta> = Vec::new();
    if let Some(change_directories) = child_directories(&openspec.join("changes"), true) {
        for change_directory in change_directories {
            let change = directory_name(&change_directory);
            let deltas = child_directories(&change_directory.join("specs"), false);
            for delta in deltas.unwrap_or_default() {
                let capability = directory_name(&delta);
                match entries.get_mut(&capability) {
                    Some(entry) => entry.in_flight.push(change.clone()),
                    None => orphan_deltas.push(OrphanDelta {
                        capability,
                        change: change.clone(),
                    }),
                }
            }
        }
    }

    let mut capabilities: Vec<CapabilityEntry> = entries.into_values().collect();
    for entry in &mut capabilities {
        let (in_flight, in_flight_total) = bound_in_flight(std::mem::take(&mut entry.in_flight));
        entry.in_flight = in_flight;
        entry.in_flight_total = in_flight_total;
    }
    orphan_deltas.sort();

    CapabilityInventory {
        capabilities,
        orphan_deltas,
        store_present: true,
    }
}

/// Count `### Requirement:` line-start markers in a capability's spec file.
fn count_requirements(spec: &Path) -> usize {
    fs::read_to_string(spec)
        .map(|content| count_requirement_headers(&content))
        .unwrap_or(0)
}

/// Occurrences of [`REQUIREMENT_MARKER`] at line start.
fn count_requirement_headers(content: &str) -> usize {
    content
        .lines()
        .filter(|line| line.starts_with(REQUIREMENT_MARKER))
        .count()
}

/// Sort in-flight change ids ascending and cap them at [`IN_FLIGHT_BOUND`].
///
/// Returns the capped list plus the full count, so callers can declare the
/// truncation instead of hiding it.
fn bound_in_flight(mut ids: Vec<String>) -> (Vec<String>, usize) {
    ids.sort();
    let total = ids.len();
    ids.truncate(IN_FLIGHT_BOUND);
    (ids, total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_line_start_requirement_headers() {
        let content = "### Requirement: First\nbody\n### Requirement: Second\n\
                       text ### Requirement: inline\n#### Requirement: deeper\n\
                       \x20 ### Requirement: indented\n";
        assert_eq!(count_requirement_headers(content), 2);
        assert_eq!(count_requirement_headers("no headers at all\n"), 0);
    }

    #[test]
    fn in_flight_bound_keeps_smallest_ids_and_full_count() {
        let (kept, total) = bound_in_flight(vec![
            "mid".to_string(),
            "alpha".to_string(),
            "zeta".to_string(),
            "beta".to_string(),
        ]);
        assert_eq!(kept, ["alpha", "beta", "mid", "zeta"]);
        assert_eq!(total, 4);

        let ids: Vec<String> = (0..IN_FLIGHT_BOUND + 3)
            .map(|index| format!("change-{index:02}"))
            .collect();
        let (kept, total) = bound_in_flight(ids);
        assert_eq!(kept.len(), IN_FLIGHT_BOUND);
        assert_eq!(kept.first().map(String::as_str), Some("change-00"));
        assert_eq!(kept.last().map(String::as_str), Some("change-09"));
        assert_eq!(total, IN_FLIGHT_BOUND + 3);
    }
}
