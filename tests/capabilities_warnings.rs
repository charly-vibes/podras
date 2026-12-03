//! Purpose: integration tests for the capability lens join in
//! `crate::capabilities::warnings`.
//!
//! Responsibilities:
//! - pin activity derivation (`in-flight` iff the in-flight count is
//!   non-empty, `quiescent` otherwise) and the serde vocabulary of both axes;
//! - pin `lifecycle_status` as the curated value or null, never defaulted,
//!   and an absent curated file as null everywhere with no review warning;
//! - pin each of the four advisory warnings — firing exactly once per
//!   trigger, over the full in-flight set, never dropping an unknown curated
//!   id — sorted by code then subject;
//! - prove the join mutates no repository or curated byte.
//!
//! Rationale: the join is where derived activity and curated lifecycle meet,
//! so the tests hold the two vocabularies apart byte for byte and treat
//! every warning as an advisory that leaves the repository untouched.

mod common;

#[path = "fixtures/capabilities_many_deltas.rs"]
mod capabilities_many_deltas;

use chrono::NaiveDate;
use common::TempRepo;
use podras::capabilities::file::{CAPABILITIES_REL_PATH, CapabilityStatus, load};
use podras::capabilities::inventory;
use podras::capabilities::warnings::{
    Activity, CapabilitiesWarningKind, CapabilityLens, CapabilityView, join,
};

/// The evaluation date every join in this file uses: after every fixture
/// review date that is meant to be stale.
fn as_of() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 7, 1).expect("valid as-of date")
}

/// One spec per shape: quiescent `alerts`, in-flight `billing`, quiescent
/// uncurated `collector`, plus the one active delta driving `billing`.
fn simple_repo() -> TempRepo {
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
        "## Purpose\n\nBilling ledger.\n\n\
         ### Requirement: Invoice\nSend invoices.\n",
    );
    repo.write(
        "openspec/specs/collector/spec.md",
        "## Purpose\n\nMetrics collector.\n",
    );
    repo.write(
        "openspec/changes/add-invoice/specs/billing/spec.md",
        "## ADDED Requirements\n",
    );
    repo
}

/// [`simple_repo`] plus the active delta driving the deprecated `collector`,
/// and two orphan deltas: active changes targeting capabilities with no spec
/// directory, inserted out of subject order.
fn warnings_repo() -> TempRepo {
    let repo = simple_repo();
    repo.write(
        "openspec/changes/retire-collector/specs/collector/spec.md",
        "## ADDED Requirements\n",
    );
    repo.write(
        "openspec/changes/zebra-sketch/specs/zebra-cap/spec.md",
        "## ADDED Requirements\n",
    );
    repo.write(
        "openspec/changes/sketch-draft/specs/draft-cap/spec.md",
        "## ADDED Requirements\n",
    );
    repo
}

/// One spec directory and nothing else: review-date cases need no tree.
fn review_repo() -> TempRepo {
    let repo = TempRepo::new();
    repo.write(
        "openspec/specs/alerts/spec.md",
        "## Purpose\n\nAlert routing.\n",
    );
    repo
}

/// The curated file for [`warnings_repo`]: every warning trigger at once,
/// including `bref-v1` as the misspelling of a real `brief-v1` id.
const WARNINGS_CURATED: &str = r#"
last_reviewed = "2026-01-15"

[[capabilities]]
id = "billing"
status = "stable"

[[capabilities]]
id = "collector"
status = "deprecated"
superseded_by = "telemetry"

[[capabilities]]
id = "bref-v1"
status = "stable"
"#;

/// Write an optional curated file and run the full read-join pipeline.
fn lens_for(repo: &TempRepo, curated_toml: Option<&str>) -> CapabilityLens {
    if let Some(toml) = curated_toml {
        repo.write(CAPABILITIES_REL_PATH, toml);
    }
    let curated = load(repo.root()).expect("curated file loads");
    join(&inventory::read(&repo.root()), curated.as_ref(), as_of())
}

/// The lens entry for one capability id, failing the test when absent.
fn view<'a>(lens: &'a CapabilityLens, id: &str) -> &'a CapabilityView {
    lens.entries
        .iter()
        .find(|entry| entry.id == id)
        .expect("capability view present")
}

/// Every warning as its `(code, subject, detail)` row.
fn rows(lens: &CapabilityLens) -> Vec<(CapabilitiesWarningKind, &str, &str)> {
    lens.warnings
        .iter()
        .map(|warning| {
            (
                warning.code,
                warning.subject.as_str(),
                warning.detail.as_str(),
            )
        })
        .collect()
}

/// A quiescent uncurated capability and an in-flight curated one carry the
/// two disjoint vocabularies, in values and in their serde form.
#[test]
fn activity_never_labeled_lifecycle() {
    let repo = simple_repo();
    let curated_toml = r#"
last_reviewed = "2026-07-01"

[[capabilities]]
id = "billing"
status = "stable"
"#;
    let lens = lens_for(&repo, Some(curated_toml));

    let alerts = view(&lens, "alerts");
    assert_eq!(alerts.activity, Activity::Quiescent);
    assert_eq!(alerts.lifecycle_status, None);
    let billing = view(&lens, "billing");
    assert_eq!(billing.activity, Activity::InFlight);
    assert_eq!(billing.lifecycle_status, Some(CapabilityStatus::Stable));

    // The vocabulary is pinned in the serde representation: activity words
    // are only `in-flight`/`quiescent`, lifecycle only enum members or null.
    let alerts_json = serde_json::to_value(alerts).expect("serialize view");
    assert_eq!(alerts_json["activity"], "quiescent");
    assert!(alerts_json["lifecycle_status"].is_null());
    let billing_json = serde_json::to_value(billing).expect("serialize view");
    assert_eq!(billing_json["activity"], "in-flight");
    assert_eq!(billing_json["lifecycle_status"], "stable");

    assert!(
        lens.entries
            .iter()
            .all(|entry| matches!(entry.activity, Activity::InFlight | Activity::Quiescent))
    );
    assert!(lens.entries.iter().all(|entry| matches!(
        entry.lifecycle_status,
        None | Some(
            CapabilityStatus::Experimental
                | CapabilityStatus::Stable
                | CapabilityStatus::Deprecated
        )
    )));
}

/// An uncurated capability is null, a curated one carries its exact status,
/// and nothing is defaulted or derived.
#[test]
fn lifecycle_status_is_curated_value_or_null() {
    let repo = simple_repo();
    let curated_toml = r#"
last_reviewed = "2026-07-01"

[[capabilities]]
id = "alerts"
status = "experimental"

[[capabilities]]
id = "billing"
status = "stable"
"#;
    let lens = lens_for(&repo, Some(curated_toml));

    assert_eq!(
        view(&lens, "alerts").lifecycle_status,
        Some(CapabilityStatus::Experimental)
    );
    assert_eq!(
        view(&lens, "billing").lifecycle_status,
        Some(CapabilityStatus::Stable)
    );
    assert_eq!(view(&lens, "collector").lifecycle_status, None);
    // The file reviews as of the evaluation date and nothing else is wrong.
    assert!(lens.warnings.is_empty());
}

/// No curated file at all: every lifecycle is null, no review warning, and
/// no unknown-curated-id noise.
#[test]
fn absent_curated_file_yields_null_lifecycle_and_no_review_warning() {
    let repo = simple_repo();
    let lens = lens_for(&repo, None);

    assert!(
        lens.entries
            .iter()
            .all(|entry| entry.lifecycle_status.is_none())
    );
    assert!(lens.warnings.is_empty());
}

/// The warning codes serialize as their decision-31 snake_case names.
#[test]
fn warning_codes_serialize_snake_case() {
    let names = [
        (
            CapabilitiesWarningKind::DeprecatedCapabilityTouched,
            "deprecated_capability_touched",
        ),
        (CapabilitiesWarningKind::OrphanDelta, "orphan_delta"),
        (
            CapabilitiesWarningKind::UnknownCuratedId,
            "unknown_curated_id",
        ),
        (
            CapabilitiesWarningKind::CapabilitiesReviewOverdue,
            "capabilities_review_overdue",
        ),
    ];
    for (code, name) in names {
        let json = serde_json::to_value(code).expect("serialize warning kind");
        assert_eq!(json, name);
    }
}

/// One deprecated capability touched by one delta fires exactly one
/// deprecated warning.
#[test]
fn deprecated_touched_fires_exactly_once() {
    let repo = simple_repo();
    let curated_toml = r#"
last_reviewed = "2026-07-01"

[[capabilities]]
id = "billing"
status = "deprecated"
"#;
    let lens = lens_for(&repo, Some(curated_toml));

    assert_eq!(
        rows(&lens),
        [(
            CapabilitiesWarningKind::DeprecatedCapabilityTouched,
            "billing",
            "deprecated capability has 1 in-flight change(s)"
        )]
    );
}

/// The deprecated warning looks at the full in-flight count, not the bounded
/// list: 15 deltas with only 10 retained still fire exactly once.
#[test]
fn deprecated_touched_fires_over_the_full_in_flight_set() {
    let repo = capabilities_many_deltas::many_deltas_repo();
    let curated_toml = r#"
last_reviewed = "2026-07-01"

[[capabilities]]
id = "telemetry"
status = "deprecated"
"#;
    let lens = lens_for(&repo, Some(curated_toml));

    assert_eq!(lens.warnings.len(), 1);
    let warning = &lens.warnings[0];
    assert_eq!(
        warning.code,
        CapabilitiesWarningKind::DeprecatedCapabilityTouched
    );
    assert_eq!(warning.subject, "telemetry");
    assert_eq!(
        warning.detail,
        "deprecated capability has 15 in-flight change(s)"
    );
    // The entry still carries the bounded list next to the full count.
    let telemetry = view(&lens, capabilities_many_deltas::MANY_DELTA_CAPABILITY);
    assert_eq!(telemetry.in_flight.len(), 10);
    assert_eq!(telemetry.in_flight_total, 15);
    assert_eq!(telemetry.activity, Activity::InFlight);
}

/// Orphan deltas and the misspelled curated id are flagged, and the unknown
/// id surfaces only as its warning — never as an inventory entry.
#[test]
fn orphan_delta_and_unknown_curated_id_flagged_only() {
    let repo = warnings_repo();
    let lens = lens_for(&repo, Some(WARNINGS_CURATED));

    let orphan = |subject: &str| {
        lens.warnings
            .iter()
            .filter(|warning| {
                warning.code == CapabilitiesWarningKind::OrphanDelta && warning.subject == subject
            })
            .count()
    };
    assert_eq!(orphan("draft-cap"), 1);
    assert_eq!(orphan("zebra-cap"), 1);
    let draft = lens
        .warnings
        .iter()
        .find(|warning| warning.subject == "draft-cap")
        .expect("draft-cap orphan warning");
    assert_eq!(
        draft.detail,
        "change sketch-draft targets a capability with no spec directory"
    );

    let unknown: Vec<&str> = lens
        .warnings
        .iter()
        .filter(|warning| warning.code == CapabilitiesWarningKind::UnknownCuratedId)
        .map(|warning| warning.subject.as_str())
        .collect();
    assert_eq!(unknown, ["bref-v1"]);
    assert!(lens.entries.iter().all(|entry| entry.id != "bref-v1"));
    assert!(lens.entries.iter().all(|entry| entry.id != "draft-cap"));
    assert!(lens.entries.iter().all(|entry| entry.id != "zebra-cap"));

    let deprecated = lens
        .warnings
        .iter()
        .filter(|warning| warning.code == CapabilitiesWarningKind::DeprecatedCapabilityTouched)
        .count();
    assert_eq!(deprecated, 1);
}

/// Every warning condition at once leaves the repository and the curated
/// file byte-identical: warnings are advisory, never a mutation.
#[test]
fn capability_warnings_advisory_no_mutation() {
    let repo = warnings_repo();
    repo.write(CAPABILITIES_REL_PATH, WARNINGS_CURATED);
    let curated_before = repo.read(CAPABILITIES_REL_PATH);
    let tree_before = repo.tree_snapshot();

    let curated = load(&repo.root())
        .expect("curated file loads")
        .expect("curated file present");
    let lens = join(&inventory::read(&repo.root()), Some(&curated), as_of());

    assert_eq!(repo.tree_snapshot(), tree_before);
    assert_eq!(repo.read(CAPABILITIES_REL_PATH), curated_before);
    assert_eq!(lens.warnings.len(), 5);
}

/// All four warning kinds fire together, sorted by code then subject, over
/// entries sorted by id.
#[test]
fn four_warnings_fire_sorted_by_code_then_subject() {
    let repo = warnings_repo();
    let lens = lens_for(&repo, Some(WARNINGS_CURATED));

    assert_eq!(
        rows(&lens),
        [
            (
                CapabilitiesWarningKind::DeprecatedCapabilityTouched,
                "collector",
                "deprecated capability has 1 in-flight change(s)"
            ),
            (
                CapabilitiesWarningKind::OrphanDelta,
                "draft-cap",
                "change sketch-draft targets a capability with no spec directory"
            ),
            (
                CapabilitiesWarningKind::OrphanDelta,
                "zebra-cap",
                "change zebra-sketch targets a capability with no spec directory"
            ),
            (
                CapabilitiesWarningKind::UnknownCuratedId,
                "bref-v1",
                "no openspec/specs/bref-v1/ directory"
            ),
            (
                CapabilitiesWarningKind::CapabilitiesReviewOverdue,
                CAPABILITIES_REL_PATH,
                "review stale: last reviewed 2026-01-15 is before 2026-07-01"
            ),
        ]
    );

    let ids: Vec<&str> = lens.entries.iter().map(|entry| entry.id.as_str()).collect();
    assert_eq!(ids, ["alerts", "billing", "collector"]);
}

/// The review warning names which: absent or unparseable is unknown, a date
/// before `as_of` is stale, a current or future date is silent, and no
/// curated file never fires.
#[test]
fn capabilities_review_overdue_knows_unknown_and_stale() {
    let subject = CAPABILITIES_REL_PATH;
    let unknown_detail = "review date unknown: last_reviewed is absent or not a parseable date";

    let stale = lens_for(&review_repo(), Some("last_reviewed = \"2026-01-15\"\n"));
    assert_eq!(
        rows(&stale),
        [(
            CapabilitiesWarningKind::CapabilitiesReviewOverdue,
            subject,
            "review stale: last reviewed 2026-01-15 is before 2026-07-01"
        )]
    );

    // An RFC 3339 timestamp parses to its date and goes stale the same way.
    let rfc3339 = lens_for(
        &review_repo(),
        Some("last_reviewed = \"2026-02-01T09:30:00Z\"\n"),
    );
    assert_eq!(
        rows(&rfc3339),
        [(
            CapabilitiesWarningKind::CapabilitiesReviewOverdue,
            subject,
            "review stale: last reviewed 2026-02-01 is before 2026-07-01"
        )]
    );

    let current = lens_for(&review_repo(), Some("last_reviewed = \"2026-07-01\"\n"));
    assert!(current.warnings.is_empty());
    let future = lens_for(&review_repo(), Some("last_reviewed = \"2027-03-01\"\n"));
    assert!(future.warnings.is_empty());

    let absent = lens_for(&review_repo(), Some("\n"));
    assert_eq!(
        rows(&absent),
        [(
            CapabilitiesWarningKind::CapabilitiesReviewOverdue,
            subject,
            unknown_detail
        )]
    );
    let unparseable = lens_for(&review_repo(), Some("last_reviewed = \"recently\"\n"));
    assert_eq!(
        rows(&unparseable),
        [(
            CapabilitiesWarningKind::CapabilitiesReviewOverdue,
            subject,
            unknown_detail
        )]
    );

    let no_file = lens_for(&review_repo(), None);
    assert!(no_file.warnings.is_empty());
}
