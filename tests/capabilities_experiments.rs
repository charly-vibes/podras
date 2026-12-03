//! Purpose: run the capabilities-lens validation experiments that gate a
//! "done" claim for the add-capabilities-lens change (tasks 6.1–6.3).
//!
//! Responsibilities:
//! - cold capability (6.1): the committed `CAPABILITIES.md` text alone yields
//!   the in-flight and deprecated capability sets, and both equal what the
//!   envelope reports — the narrative carries the full cold-answer surface;
//! - never-manufactured (6.2): a curated `deprecated` capability touched by an
//!   in-flight delta warns exactly once at exit 0 and mutates nothing, while
//!   an un-curated capability keeps `lifecycle_status` null;
//! - determinism (6.3): identical inputs under `--as-of` are byte-identical
//!   apart from `generated_at`, on-demand and committed, including which
//!   entries survive the bound.
//!
//! Rationale: these are the acceptance gates for the capabilities lens in
//! `docs/design.md`, so they exercise the real binary over committed fixtures
//! rather than library internals. The human-pilot cold test stays
//! dossier-owned; this file claims only its automatable markdown-parse form.

#![allow(dead_code)]

mod common;

#[path = "experiments/fixtures.rs"]
mod fixtures;

use std::collections::BTreeSet;
use std::fs;

use serde_json::Value;

use fixtures::{TempRepo, podras_in, stdout};

/// Pinned evaluation date; every date-sensitive decision keys off it.
const AS_OF: &str = "2026-07-01";

/// Write one spec directory carrying `requirements` requirements.
fn spec(repo: &TempRepo, id: &str, requirements: usize) {
    let mut body = format!("## Purpose\n\nThe {id} capability.\n\n");
    for index in 0..requirements {
        body.push_str(&format!("### Requirement: R{index}\nDo {id} {index}.\n"));
    }
    repo.write(&format!("openspec/specs/{id}/spec.md"), &body);
}

/// Write one active change delta targeting the capability `id`.
fn delta(repo: &TempRepo, change: &str, id: &str) {
    repo.write(
        &format!("openspec/changes/{change}/specs/{id}/spec.md"),
        "## ADDED Requirements\n",
    );
}

/// A four-capability repo whose axes cross: `billing` is curated `deprecated`
/// and still carries an active delta, `telemetry` carries more active deltas
/// than the in-flight bound shows, `auth` is curated `experimental` and
/// quiescent, and `alerts` is quiescent and uncurated. The review date keeps
/// the review warning silent so the axes are the only signal.
fn cold_capability_repo() -> TempRepo {
    let repo = TempRepo::new();
    spec(&repo, "billing", 2);
    delta(&repo, "add-invoice", "billing");
    spec(&repo, "telemetry", 3);
    for index in (0..15).rev() {
        delta(&repo, &format!("add-delta-{index:02}"), "telemetry");
    }
    spec(&repo, "auth", 2);
    spec(&repo, "alerts", 1);
    repo.write(
        ".podras/capabilities.toml",
        "last_reviewed = \"2026-07-01\"\n\n\
         [[capabilities]]\nid = \"billing\"\nstatus = \"deprecated\"\n\n\
         [[capabilities]]\nid = \"telemetry\"\nstatus = \"stable\"\n\n\
         [[capabilities]]\nid = \"auth\"\nstatus = \"experimental\"\n",
    );
    repo
}

/// One capability row parsed from the committed narrative alone.
struct ColdRow {
    id: String,
    activity: String,
    lifecycle: String,
}

/// Parse the `## Capabilities` rows out of `CAPABILITIES.md` text.
///
/// The stranger's only input is this text: no JSON, no library, no repository.
fn cold_rows(markdown: &str) -> Vec<ColdRow> {
    let marker = "## Capabilities\n";
    let start = markdown
        .find(marker)
        .expect("committed render has a Capabilities section")
        + marker.len();
    let section = markdown[start..]
        .split("\n## ")
        .next()
        .expect("section body");
    section
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .map(|line| {
            let (id, fields) = line
                .split_once(" (requirements: ")
                .expect("each row states requirements, activity, and lifecycle");
            let fields = fields
                .strip_suffix(')')
                .expect("row closes its field list")
                .split("; ")
                .skip(1);
            let mut parts = fields;
            let activity = parts
                .next()
                .expect("activity field")
                .strip_prefix("activity: ")
                .expect("activity field label");
            let lifecycle = parts
                .next()
                .expect("lifecycle field")
                .strip_prefix("lifecycle: ")
                .expect("lifecycle field label");
            ColdRow {
                id: id.to_string(),
                activity: activity.to_string(),
                lifecycle: lifecycle.to_string(),
            }
        })
        .collect()
}

/// The cold capability test, automatable form (task 6.1): the committed
/// markdown alone predicts which capabilities are in flight and which are
/// deprecated, and the envelope confirms both predictions exactly.
#[test]
fn cold_capability() {
    let repo = cold_capability_repo();
    stdout(&repo, &["capabilities", "--write", "--as-of", AS_OF]);
    let committed = repo.read("CAPABILITIES.md");

    // The stranger holds only this text; parse it and nothing else.
    let rows = cold_rows(&committed);
    let in_flight: BTreeSet<&str> = rows
        .iter()
        .filter(|row| row.activity == "in-flight")
        .map(|row| row.id.as_str())
        .collect();
    let deprecated: BTreeSet<&str> = rows
        .iter()
        .filter(|row| row.lifecycle == "deprecated")
        .map(|row| row.id.as_str())
        .collect();

    // The envelope is the answer key the predictions are checked against.
    let envelope: Value = serde_json::from_str(&stdout(
        &repo,
        &["capabilities", "--json", "--as-of", AS_OF],
    ))
    .expect("capabilities --json emits an envelope");
    let entries = envelope["data"]["capabilities"]
        .as_array()
        .expect("the envelope carries capability entries");
    let envelope_in_flight: BTreeSet<&str> = entries
        .iter()
        .filter(|entry| entry["activity"] == "in-flight")
        .filter_map(|entry| entry["id"].as_str())
        .collect();
    let envelope_deprecated: BTreeSet<&str> = entries
        .iter()
        .filter(|entry| entry["lifecycle_status"] == "deprecated")
        .filter_map(|entry| entry["id"].as_str())
        .collect();

    assert_eq!(
        entries.len(),
        rows.len(),
        "the narrative carries every envelope entry"
    );
    assert_eq!(
        in_flight, envelope_in_flight,
        "the in-flight set survives the narrative round-trip"
    );
    assert_eq!(
        deprecated, envelope_deprecated,
        "the deprecated set survives the narrative round-trip"
    );

    // The fixture makes both predictions non-trivial and keeps the axes apart.
    assert_eq!(
        in_flight,
        BTreeSet::from(["billing", "telemetry"]),
        "an active delta makes a capability in flight, past the shown bound"
    );
    assert_eq!(
        deprecated,
        BTreeSet::from(["billing"]),
        "only the curated record makes a capability deprecated"
    );
    assert!(
        !in_flight.contains("alerts"),
        "a quiescent capability is not in flight"
    );
    let alerts = entries
        .iter()
        .find(|entry| entry["id"] == "alerts")
        .expect("alerts entry");
    assert!(
        alerts["lifecycle_status"].is_null(),
        "the uncurated capability stays null in the envelope: {alerts}"
    );
    let alerts_row = rows
        .iter()
        .find(|row| row.id == "alerts")
        .expect("alerts row in the narrative");
    assert_eq!(
        alerts_row.lifecycle, "null",
        "the narrative renders the absent lifecycle as null, never a guess"
    );
}

/// Write the deprecated-touched core: one spec directory plus one active delta.
fn deprecated_delta_core(repo: &TempRepo) {
    spec(repo, "billing", 2);
    delta(repo, "add-invoice", "billing");
}

/// The never-manufactured test (task 6.2): a curated `deprecated` capability
/// still under active work warns exactly once, exits 0, and mutates nothing;
/// without the curated record the lifecycle stays null and nothing is
/// inferred from the delta, the spec, or the derived activity axis.
#[test]
fn never_manufactured_lifecycle() {
    let curated = TempRepo::new();
    deprecated_delta_core(&curated);
    curated.write(
        ".podras/capabilities.toml",
        "last_reviewed = \"2026-07-01\"\n\n\
         [[capabilities]]\nid = \"billing\"\nstatus = \"deprecated\"\n",
    );

    // A recursive byte walk of every non-git file, before and after.
    let before = curated.tree_snapshot();
    let run = podras_in(&curated, &["capabilities", "--json", "--as-of", AS_OF]).success();
    assert_eq!(
        run.get_output().status.code(),
        Some(0),
        "an advisory never fails the verb"
    );
    let after = curated.tree_snapshot();
    assert_eq!(
        before, after,
        "a read-only verb mutates no byte, curated file included"
    );

    let envelope: Value =
        serde_json::from_slice(&run.get_output().stdout).expect("capabilities --json emits JSON");
    let warnings = envelope["data"]["warnings"]
        .as_array()
        .expect("the envelope carries warnings");
    let touched: Vec<&Value> = warnings
        .iter()
        .filter(|warning| warning["code"] == "deprecated_capability_touched")
        .collect();
    assert_eq!(
        touched.len(),
        1,
        "exactly one deprecated_capability_touched fires: {warnings:?}"
    );
    assert_eq!(
        touched[0]["subject"], "billing",
        "the warning names the curated capability"
    );
    assert_eq!(
        envelope["data"]["capabilities"][0]["activity"], "in-flight",
        "the derived axis still reports the delta"
    );

    // The same tree without the curated record: nothing may be inferred.
    let uncurated = TempRepo::new();
    deprecated_delta_core(&uncurated);
    let plain: Value = serde_json::from_str(&stdout(
        &uncurated,
        &["capabilities", "--json", "--as-of", AS_OF],
    ))
    .expect("capabilities --json emits JSON");
    let entries = plain["data"]["capabilities"]
        .as_array()
        .expect("the envelope carries capability entries");
    assert_eq!(entries.len(), 1, "one capability entry");
    assert!(
        entries[0]["lifecycle_status"].is_null(),
        "no lifecycle is manufactured: {}",
        entries[0]
    );
    assert_eq!(
        entries[0]["activity"], "in-flight",
        "activity stays derived, never promoted into lifecycle"
    );
    assert!(
        plain["data"]["warnings"]
            .as_array()
            .expect("the envelope carries warnings")
            .is_empty(),
        "no lifecycle or curation warning fires without a curated file"
    );
}

/// A 27-capability repo whose bound must drop two entries; the retained
/// `cap-03` is curated `deprecated` under an active delta (its warning
/// survives the bound) and the dropped `cap-26` is curated `deprecated` under
/// an active delta (its warning must not name a dropped id).
fn determinism_repo() -> TempRepo {
    let repo = TempRepo::new();
    for index in 0..27 {
        spec(&repo, &format!("cap-{index:02}"), 1);
    }
    delta(&repo, "add-cap-03", "cap-03");
    delta(&repo, "add-cap-26", "cap-26");
    repo.write(
        ".podras/capabilities.toml",
        "last_reviewed = \"2026-07-01\"\n\n\
         [[capabilities]]\nid = \"cap-03\"\nstatus = \"deprecated\"\n\n\
         [[capabilities]]\nid = \"cap-26\"\nstatus = \"deprecated\"\n",
    );
    repo
}

/// Drop the one volatile field so two runs are byte-comparable.
fn strip_generated_at(text: &str) -> String {
    text.lines()
        .filter(|line| !line.contains("\"generated_at\""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The determinism test (task 6.3): two pinned runs are byte-identical apart
/// from `generated_at`, including which entries survived the bound, and the
/// committed pair is reproducible the same way.
#[test]
fn capabilities_determinism() {
    let repo = determinism_repo();

    let first = stdout(&repo, &["capabilities", "--json", "--as-of", AS_OF]);
    let second = stdout(&repo, &["capabilities", "--json", "--as-of", AS_OF]);
    assert_eq!(
        strip_generated_at(&first),
        strip_generated_at(&second),
        "two pinned runs are byte-identical apart from generated_at"
    );

    // Which entries survive the bound is part of the identical output.
    let envelope: Value = serde_json::from_str(&first).expect("capabilities --json emits JSON");
    let data = &envelope["data"];
    let ids: Vec<&str> = data["capabilities"]
        .as_array()
        .expect("the envelope carries capability entries")
        .iter()
        .filter_map(|entry| entry["id"].as_str())
        .collect();
    assert_eq!(ids.len(), 25, "the bound actually drops entries");
    assert_eq!(
        ids.first().copied(),
        Some("cap-00"),
        "sorting picks the survivors"
    );
    assert_eq!(ids.last().copied(), Some("cap-24"), "the bound cuts at 25");
    assert_eq!(
        data["truncation"]["applied"], true,
        "truncation is declared"
    );
    assert_eq!(
        data["truncation"]["omitted_counts"]["capabilities"], 2,
        "exactly the two dropped entries are declared"
    );
    assert!(
        data["warnings"]
            .as_array()
            .expect("the envelope carries warnings")
            .iter()
            .all(|warning| warning["subject"] != "cap-26"),
        "no warning names a dropped id: {}",
        data["warnings"]
    );
    assert!(
        data["warnings"]
            .as_array()
            .expect("the envelope carries warnings")
            .iter()
            .any(|warning| warning["code"] == "deprecated_capability_touched"
                && warning["subject"] == "cap-03"),
        "the retained entry's warning survives the bound: {}",
        data["warnings"]
    );

    // The committed pair: two writes produce a byte-identical markdown (it
    // carries no volatile stamp) and an envelope differing only in
    // generated_at.
    let first_dir = tempfile::tempdir().expect("first render directory");
    let second_dir = tempfile::tempdir().expect("second render directory");
    for dir in [&first_dir, &second_dir] {
        stdout(
            &repo,
            &[
                "capabilities",
                "--write",
                "--out-dir",
                dir.path().to_str().expect("UTF-8 render path"),
                "--as-of",
                AS_OF,
            ],
        );
    }
    let markdown_first =
        fs::read(first_dir.path().join("CAPABILITIES.md")).expect("read first committed markdown");
    let markdown_second = fs::read(second_dir.path().join("CAPABILITIES.md"))
        .expect("read second committed markdown");
    assert_eq!(
        markdown_first, markdown_second,
        "CAPABILITIES.md carries no volatile stamp and must be byte-identical"
    );
    let json_first = fs::read_to_string(first_dir.path().join("CAPABILITIES.json"))
        .expect("read first committed envelope");
    let json_second = fs::read_to_string(second_dir.path().join("CAPABILITIES.json"))
        .expect("read second committed envelope");
    assert_eq!(
        strip_generated_at(&json_first),
        strip_generated_at(&json_second),
        "the committed envelope is reproducible under the pinned date"
    );
}
