//! Purpose: join the derived capability inventory with the curated state
//! into one lens, deriving activity and the advisory warnings.
//!
//! Responsibilities:
//! - [`join`] pairs every inventory entry with its curated record, deriving
//!   [`Activity`] from the in-flight count and passing curated lifecycle
//!   through untouched — activity is derived, lifecycle is curated, and
//!   neither is ever inferred from the other (decision 29);
//! - flag the four advisory conditions of decision 31: a curated `deprecated`
//!   capability still touched by in-flight work, orphan deltas, curated ids
//!   with no spec directory, and an overdue capabilities review — each firing
//!   exactly once per trigger, sorted by code then subject;
//! - never mutate anything and never touch health signals.
//!
//! Rationale: the join is the only place the derived and curated axes meet,
//! so it must stay a pure read: warnings name a condition for a human to
//! judge and never grade the repository (decision 31). Unknown curated ids
//! surface only as warnings here; the envelope bound is a later layer's
//! concern, computed after this join over its retained entries.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::capabilities::file::{CAPABILITIES_REL_PATH, CapabilitiesFile, CapabilityStatus};
use crate::capabilities::inventory::CapabilityInventory;
use crate::curation::parse_human_date;

/// Derived activity axis — vocabulary is activity, never lifecycle
/// (decision 29).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Activity {
    /// At least one active change delta targets the capability.
    #[serde(rename = "in-flight")]
    InFlight,
    /// No active change delta targets the capability.
    #[serde(rename = "quiescent")]
    Quiescent,
}

/// One capability entry after the join of derived inventory and curated
/// state, before any envelope bound.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CapabilityView {
    /// Directory name under `openspec/specs/`.
    pub id: String,
    /// `### Requirement:` occurrences, carried from the inventory entry.
    pub requirement_count: usize,
    /// In-flight change ids, carried from the inventory entry's bound-10 list.
    pub in_flight: Vec<String>,
    /// Full in-flight count before that bound.
    pub in_flight_total: usize,
    /// Derived from `in_flight_total` alone.
    pub activity: Activity,
    /// The curated value, or `None` when nothing is curated — never
    /// defaulted or derived.
    pub lifecycle_status: Option<CapabilityStatus>,
}

/// Advisory warning kinds (decision 31) — serde `snake_case` codes.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum CapabilitiesWarningKind {
    /// A curated `deprecated` capability still has in-flight work.
    DeprecatedCapabilityTouched,
    /// An active delta targets a capability with no spec directory.
    OrphanDelta,
    /// A curated id has no `openspec/specs/<id>/` directory.
    UnknownCuratedId,
    /// The curated file's review date is unknown or has passed.
    CapabilitiesReviewOverdue,
}

/// One named advisory: what kind of condition, on what subject, and a
/// deterministic human-readable detail. Never a verdict.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
pub struct CapabilitiesWarning {
    /// Which advisory condition fired.
    pub code: CapabilitiesWarningKind,
    /// The capability id the condition is about (the curated file path for
    /// the review warning).
    pub subject: String,
    /// Deterministic human-readable detail naming the trigger.
    pub detail: String,
}

/// The full capability lens: every inventory entry joined with the curated
/// state, plus the advisory warnings — before any envelope bound.
pub struct CapabilityLens {
    /// Every inventory entry joined, sorted by id.
    pub entries: Vec<CapabilityView>,
    /// Warnings sorted by `(code, subject, detail)`, so ties are
    /// deterministic.
    pub warnings: Vec<CapabilitiesWarning>,
}

/// Join the derived inventory with the optional curated state at `as_of`.
///
/// Pure read: nothing is mutated and no health signal is touched. An absent
/// curated file is a present lens with null lifecycle everywhere and no
/// review warning.
pub fn join(
    inventory: &CapabilityInventory,
    curated: Option<&CapabilitiesFile>,
    as_of: NaiveDate,
) -> CapabilityLens {
    let lifecycle = curated.map(curated_lifecycle).unwrap_or_default();

    let mut warnings: Vec<CapabilitiesWarning> = Vec::new();
    if let Some(curated) = curated {
        for entry in &curated.capabilities {
            match inventory
                .capabilities
                .iter()
                .find(|capability| capability.id == entry.id)
            {
                Some(directory) => {
                    if lifecycle[entry.id.as_str()] == Some(CapabilityStatus::Deprecated)
                        && directory.in_flight_total >= 1
                    {
                        warnings.push(CapabilitiesWarning {
                            code: CapabilitiesWarningKind::DeprecatedCapabilityTouched,
                            subject: entry.id.clone(),
                            detail: format!(
                                "deprecated capability has {} in-flight change(s)",
                                directory.in_flight_total
                            ),
                        });
                    }
                }
                // An unresolvable curated id is never silently dropped: it
                // surfaces as this warning and is absent from the entries.
                None => warnings.push(CapabilitiesWarning {
                    code: CapabilitiesWarningKind::UnknownCuratedId,
                    subject: entry.id.clone(),
                    detail: format!("no openspec/specs/{}/ directory", entry.id),
                }),
            }
        }
        if let Some(warning) = review_warning(curated, as_of) {
            warnings.push(warning);
        }
    }
    for delta in &inventory.orphan_deltas {
        warnings.push(CapabilitiesWarning {
            code: CapabilitiesWarningKind::OrphanDelta,
            subject: delta.capability.clone(),
            detail: format!(
                "change {} targets a capability with no spec directory",
                delta.change
            ),
        });
    }
    warnings.sort();

    let mut entries: Vec<CapabilityView> = inventory
        .capabilities
        .iter()
        .map(|entry| CapabilityView {
            id: entry.id.clone(),
            requirement_count: entry.requirement_count,
            in_flight: entry.in_flight.clone(),
            in_flight_total: entry.in_flight_total,
            activity: activity(entry.in_flight_total),
            lifecycle_status: lifecycle.get(entry.id.as_str()).copied().flatten(),
        })
        .collect();
    entries.sort_by(|left, right| left.id.cmp(&right.id));

    CapabilityLens { entries, warnings }
}

/// Activity implied by an in-flight count: any in-flight work means
/// [`Activity::InFlight`], regardless of the bound-10 list.
fn activity(in_flight_total: usize) -> Activity {
    if in_flight_total >= 1 {
        Activity::InFlight
    } else {
        Activity::Quiescent
    }
}

/// Map curated ids to their parsed lifecycle status.
///
/// Status strings parse through the closed enum; a value outside the enum
/// cannot be represented, and validated files cannot carry one, so it
/// degrades to uncurated rather than inventing a default.
fn curated_lifecycle(curated: &CapabilitiesFile) -> BTreeMap<&str, Option<CapabilityStatus>> {
    curated
        .capabilities
        .iter()
        .map(|entry| {
            (
                entry.id.as_str(),
                entry.status.parse::<CapabilityStatus>().ok(),
            )
        })
        .collect()
}

/// The review-overdue warning, when the curated review date is absent,
/// unparseable, or before `as_of`.
///
/// The detail names which case fired, per decision 31; a reviewable date at
/// or after `as_of` is silent.
fn review_warning(curated: &CapabilitiesFile, as_of: NaiveDate) -> Option<CapabilitiesWarning> {
    let last_reviewed = curated.last_reviewed.as_deref().and_then(parse_human_date);
    let warning = match last_reviewed {
        Some(reviewed) if reviewed >= as_of => return None,
        Some(reviewed) => CapabilitiesWarning {
            code: CapabilitiesWarningKind::CapabilitiesReviewOverdue,
            subject: CAPABILITIES_REL_PATH.to_string(),
            detail: format!("review stale: last reviewed {reviewed} is before {as_of}"),
        },
        None => CapabilitiesWarning {
            code: CapabilitiesWarningKind::CapabilitiesReviewOverdue,
            subject: CAPABILITIES_REL_PATH.to_string(),
            detail: "review date unknown: last_reviewed is absent or not a parseable date"
                .to_string(),
        },
    };
    Some(warning)
}
