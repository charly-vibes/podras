//! Purpose: prove the capability inventory reads the openspec tree best-effort.
//!
//! Responsibilities:
//! - assert spec-directory ids list sorted with `### Requirement:` counts;
//! - assert active deltas become in-flight change ids while archived deltas
//!   never do;
//! - assert the in-flight bound keeps the ten lexicographically smallest ids;
//! - assert unreadable spec files contribute zero requirements and an absent
//!   `openspec/` root yields an empty inventory with `store_present == false`.
//!
//! Rationale: the inventory is a best-effort derived view over a human-owned
//! tree, so its degradation paths — absent root, unreadable files, unbacked
//! deltas — must degrade to empties and orphans instead of errors, exactly
//! like the spec reader it mirrors.

mod common;

#[path = "fixtures/capabilities_many_deltas.rs"]
mod capabilities_many_deltas;

use std::fs;

use podras::capabilities::inventory::{
    CapabilityEntry, CapabilityInventory, IN_FLIGHT_BOUND, read,
};

use crate::capabilities_many_deltas::{
    MANY_DELTA_CAPABILITY, MANY_DELTA_COUNT, delta_change_id, many_deltas_repo,
};
use common::TempRepo;

/// Repository with two capabilities: three requirements, and one without any.
fn two_capability_repo() -> TempRepo {
    let repo = TempRepo::new();
    repo.write(
        "openspec/specs/alerts/spec.md",
        "## Purpose\n\nAlert routing.\n\n\
         ### Requirement: Route pages\nDeliver pages.\n\
         ### Requirement: Quiet hours\nSuppress at night.\n\
         ### Requirement: Escalate\nAfter two misses.\n",
    );
    repo.write(
        "openspec/specs/billing/spec.md",
        "## Purpose\n\nBilling ledger.\n\nNo requirement headers yet.\n",
    );
    repo
}

/// The inventory entry for one capability id, failing the test when absent.
fn entry<'a>(inventory: &'a CapabilityInventory, id: &str) -> &'a CapabilityEntry {
    inventory
        .capabilities
        .iter()
        .find(|capability| capability.id == id)
        .expect("capability entry present")
}

#[test]
fn lists_spec_ids_sorted_with_requirement_counts() {
    let repo = two_capability_repo();
    let inventory = read(&repo.root());

    assert!(inventory.store_present);
    let ids: Vec<&str> = inventory
        .capabilities
        .iter()
        .map(|capability| capability.id.as_str())
        .collect();
    assert_eq!(ids, ["alerts", "billing"]);
    let counts: Vec<usize> = inventory
        .capabilities
        .iter()
        .map(|capability| capability.requirement_count)
        .collect();
    assert_eq!(counts, [3, 0]);
    assert!(
        inventory
            .capabilities
            .iter()
            .all(|capability| capability.in_flight.is_empty() && capability.in_flight_total == 0)
    );
    assert!(inventory.orphan_deltas.is_empty());
}

#[test]
fn active_deltas_become_sorted_in_flight_ids() {
    let repo = two_capability_repo();
    repo.write(
        "openspec/changes/add-escalation/specs/alerts/spec.md",
        "## ADDED Requirements\n",
    );
    repo.write(
        "openspec/changes/quiet-hours/specs/alerts/spec.md",
        "## ADDED Requirements\n",
    );
    repo.write(
        "openspec/changes/add-escalation/specs/billing/spec.md",
        "## ADDED Requirements\n",
    );

    let inventory = read(&repo.root());

    // The in-flight list is the activity source: non-empty means in flight.
    let alerts = entry(&inventory, "alerts");
    assert_eq!(alerts.in_flight, ["add-escalation", "quiet-hours"]);
    assert_eq!(alerts.in_flight_total, 2);
    let billing = entry(&inventory, "billing");
    assert_eq!(billing.in_flight, ["add-escalation"]);
    assert_eq!(billing.in_flight_total, 1);
    assert!(inventory.orphan_deltas.is_empty());
}

#[test]
fn archived_deltas_never_count_as_in_flight() {
    let repo = two_capability_repo();
    repo.write(
        "openspec/changes/archive/retire-paging/specs/alerts/spec.md",
        "## REMOVED Requirements\n",
    );

    let inventory = read(&repo.root());

    let alerts = entry(&inventory, "alerts");
    assert_eq!(alerts.in_flight, Vec::<String>::new());
    assert_eq!(alerts.in_flight_total, 0);
    assert!(inventory.orphan_deltas.is_empty());
}

#[test]
fn in_flight_is_bounded_to_the_ten_smallest_ids() {
    assert_eq!(IN_FLIGHT_BOUND, 10);
    let repo = many_deltas_repo();
    let inventory = read(&repo.root());

    let telemetry = entry(&inventory, MANY_DELTA_CAPABILITY);
    assert_eq!(telemetry.in_flight_total, MANY_DELTA_COUNT);
    let expected: Vec<String> = (0..IN_FLIGHT_BOUND).map(delta_change_id).collect();
    assert_eq!(telemetry.in_flight, expected);
    assert!(inventory.orphan_deltas.is_empty());
}

#[test]
fn unreadable_spec_files_contribute_zero_requirements() {
    let repo = two_capability_repo();
    fs::write(
        repo.root().join("openspec/specs/alerts/spec.md"),
        [0xFF, 0xFE, 0x00],
    )
    .expect("write non-utf8 spec bytes");
    // A spec directory without a spec.md is equally unreadable.
    repo.write("openspec/specs/hollow/README.md", "no spec.md here");

    let inventory = read(&repo.root());

    assert!(inventory.store_present);
    assert_eq!(entry(&inventory, "alerts").requirement_count, 0);
    assert_eq!(entry(&inventory, "hollow").requirement_count, 0);
    assert_eq!(entry(&inventory, "billing").requirement_count, 0);
}

#[test]
fn absent_openspec_root_yields_empty_missing_inventory() {
    let repo = TempRepo::new();
    let inventory = read(&repo.root());

    assert!(inventory.capabilities.is_empty());
    assert!(inventory.orphan_deltas.is_empty());
    assert!(!inventory.store_present);
}

#[test]
fn unbacked_deltas_become_sorted_orphans() {
    let repo = TempRepo::new();
    repo.write(
        "openspec/changes/add-metrics/specs/telemetry/spec.md",
        "## ADDED Requirements\n",
    );
    repo.write(
        "openspec/changes/quiet-hours/specs/telemetry/spec.md",
        "## ADDED Requirements\n",
    );
    repo.write(
        "openspec/changes/quiet-hours/specs/billing/spec.md",
        "## ADDED Requirements\n",
    );
    repo.write(
        "openspec/changes/archive/old-drive/specs/ghost/spec.md",
        "## REMOVED Requirements\n",
    );

    let inventory = read(&repo.root());

    // A changes-only store still reads as present and contributes orphans.
    assert!(inventory.store_present);
    assert!(inventory.capabilities.is_empty());
    let orphans: Vec<(&str, &str)> = inventory
        .orphan_deltas
        .iter()
        .map(|orphan| (orphan.capability.as_str(), orphan.change.as_str()))
        .collect();
    assert_eq!(
        orphans,
        [
            ("billing", "quiet-hours"),
            ("telemetry", "add-metrics"),
            ("telemetry", "quiet-hours"),
        ]
    );
}
