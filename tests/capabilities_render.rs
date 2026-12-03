//! Purpose: integration tests for the capabilities lens render and command.
//!
//! Responsibilities:
//! - pin the bounded envelope: exactly [`CAPABILITIES_BOUND`] entries sorted
//!   by id, truncation declared, warnings never naming a dropped id;
//! - pin the lens separation: the capabilities payload carries inventory and
//!   warnings while the brief and roadmap payloads never carry a
//!   capabilities object;
//! - pin determinism: two runs at the same `--as-of` are byte-identical
//!   once the genesis wrapper's `generated_at` is stripped;
//! - pin the narrative markdown: enums and constraints only, no prose, no
//!   verdicts, headers present even for an empty inventory;
//! - pin `--schema` output as a 2020-12 JSON Schema validating an envelope;
//! - pin the hard-error boundary: a corrupted curated file fails with
//!   `capabilities_parse_error` or `capabilities_invalid`.
//!
//! Rationale: the render is the contract surface of the third lens, so every
//! scenario names one contract line and its near-miss.

mod common;

#[path = "fixtures/capabilities_many_deltas.rs"]
mod capabilities_many_deltas;

use common::TempRepo;
use podras::capabilities::render::{
    CAPABILITIES_BOUND, JSON_FILE, MARKDOWN_FILE, SCHEMA_VERSION, assemble, markdown, schema,
    to_json,
};

/// The evaluation date every assembly in this file uses.
fn as_of() -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(2026, 7, 1).expect("valid as-of date")
}

/// The now-lens payload (`with_lens` attaches the roadmap lens) as JSON,
/// assembled through the library exactly the way the commands assemble it.
fn now_lens_payload(repo: &common::TempRepo, with_lens: bool) -> serde_json::Value {
    let context = podras::readers::ReadContext {
        repo_root: repo.root().to_path_buf(),
        as_of: Some(as_of()),
        branch: None,
    };
    let inputs = podras::readers::collect(&context).expect("sources collect");
    let mut brief = podras::brief::assemble(&inputs);
    if with_lens {
        let records = podras::readers::beads::read_records(repo.root());
        let file = podras::roadmap::file::load(repo.root())
            .expect("roadmap loads")
            .expect("roadmap present");
        let spec_ids: Vec<String> = inputs
            .specs
            .iter()
            .flat_map(|specs| specs.changes.iter().map(|item| item.id.clone()))
            .collect();
        let view = podras::roadmap::assemble(&file, &records, &spec_ids, as_of());
        brief = podras::roadmap::attach(brief, Some(view));
    }
    serde_json::to_value(&brief).expect("brief serializes")
}

/// One in-flight capability plus the curated file marking it deprecated.
fn deprecated_in_flight_repo() -> TempRepo {
    let repo = TempRepo::new();
    repo.write(
        "openspec/specs/billing/spec.md",
        "## Purpose\n\nBilling ledger.\n\n\
         ### Requirement: Invoice\nSend invoices.\n\
         ### Requirement: Prorate\nCharge by the day.\n",
    );
    repo.write(
        "openspec/changes/add-invoice/specs/billing/spec.md",
        "## ADDED Requirements\n",
    );
    repo.write(
        ".podras/capabilities.toml",
        "last_reviewed = \"2026-06-01\"\n\n\
         [[capabilities]]\nid = \"billing\"\nstatus = \"deprecated\"\n",
    );
    repo
}

#[test]
fn lens_separate_from_now_and_why_lenses() {
    let repo = deprecated_in_flight_repo();
    repo.write(
        ".podras/roadmap.toml",
        "[identity]\npath = \"README.md#why\"\nlast_reviewed = \"2026-06-01\"\n\n\
         [[bets]]\nid = \"bet-cap\"\ntitle = \"Capabilities lens\"\n\
         outcome = \"Cold readers see capability state\"\nhorizon = \"now\"\n\
         appetite_weeks = 2\nowner = \"charly\"\nstatus = \"building\"\n\
         admitted_at = \"2026-06-10\"\nlast_reviewed = \"2026-06-10\"\nreview_or_kill = \"2026-12-30\"\n",
    );
    repo.curation(
        "purpose_lite = \"podras\"\nmax_focus = 1\npublish_whisper = false\n\n\
         [health]\nstatus = \"unknown\"\nowner = \"@sasha\"\n\n\
         [[focus]]\nid = \"podras-a\"\nreason = \"work\"\nfocused_since = \"2026-06-10\"\n",
    );

    let root = repo.root();
    podras::commands::brief(root, true, false, Some(as_of()), None).expect("brief exits Ok");
    podras::commands::roadmap(root, true, false, Some(as_of()), None).expect("roadmap exits Ok");
    podras::commands::capabilities(root, true, false, Some(as_of()), false, None)
        .expect("capabilities exits Ok");

    // The capabilities payload carries the inventory and its warnings.
    let lens = assemble(root, as_of()).expect("lens assembles");
    assert_eq!(lens.capabilities.len(), 1, "one capability entry");
    assert!(
        lens.capabilities[0]
            .in_flight
            .contains(&"add-invoice".to_string())
    );
    assert!(
        lens.warnings
            .iter()
            .any(|warning| warning.subject == "billing"),
        "the deprecated-touched warning is present"
    );

    // Neither other lens carries a capabilities object, and no capability id
    // appears as focus or bet.
    let brief_json = now_lens_payload(&repo, false);
    assert!(
        brief_json.get("capabilities").is_none(),
        "the brief payload has no capabilities object: {brief_json}"
    );
    let focus_ids: Vec<&str> = brief_json["focus"]
        .as_array()
        .expect("brief focus is a list")
        .iter()
        .filter_map(|item| item["id"].as_str())
        .collect();
    assert!(
        !focus_ids.contains(&"billing"),
        "no capability id is a focus item: {focus_ids:?}"
    );

    let roadmap_json = now_lens_payload(&repo, true);
    assert!(
        roadmap_json.get("capabilities").is_none(),
        "the roadmap payload has no capabilities object: {roadmap_json}"
    );
    let bet_ids: Vec<&str> = roadmap_json["roadmap"]["bets"]
        .as_array()
        .expect("roadmap bets is a list")
        .iter()
        .filter_map(|bet| bet["id"].as_str())
        .collect();
    assert!(
        !bet_ids.contains(&"billing"),
        "no capability id is a bet: {bet_ids:?}"
    );
}

#[test]
fn capabilities_envelope_deterministic_bounded() {
    let repo = TempRepo::new();
    // 27 spec directories; the alphabetically last two are deprecated and
    // each touched by an in-flight change, so a naive render would carry
    // warnings naming the two dropped ids.
    for index in 0..27 {
        repo.write(
            &format!("openspec/specs/cap-{index:02}/spec.md"),
            "## Purpose\n\nA capability.\n\n### Requirement: One\nDo one thing.\n",
        );
    }
    for id in ["cap-25", "cap-26"] {
        repo.write(
            &format!("openspec/changes/add-{id}/specs/{id}/spec.md"),
            "## ADDED Requirements\n",
        );
    }
    repo.write(
        ".podras/capabilities.toml",
        "last_reviewed = \"2026-06-01\"\n\n\
         [[capabilities]]\nid = \"cap-25\"\nstatus = \"deprecated\"\n\n\
         [[capabilities]]\nid = \"cap-26\"\nstatus = \"deprecated\"\n",
    );

    let lens = assemble(repo.root(), as_of()).expect("lens assembles");
    assert_eq!(
        lens.capabilities.len(),
        CAPABILITIES_BOUND,
        "the bound caps the entry list"
    );
    let ids: Vec<&str> = lens
        .capabilities
        .iter()
        .map(|entry| entry.id.as_str())
        .collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted, "entries stay sorted by id");
    assert_eq!(ids.first().copied(), Some("cap-00"), "first id survives");
    assert_eq!(ids.last().copied(), Some("cap-24"), "bound cuts at 25");
    assert!(lens.truncation.applied, "truncation is declared");
    assert_eq!(
        lens.truncation.omitted_counts.get("capabilities").copied(),
        Some(2),
        "exactly the two dropped entries are declared"
    );
    assert_eq!(lens.schema_version, SCHEMA_VERSION);
    for dropped in ["cap-25", "cap-26"] {
        assert!(
            !lens
                .warnings
                .iter()
                .any(|warning| warning.subject == dropped),
            "no warning names the dropped id {dropped}"
        );
    }

    // Two runs at the same --as-of are byte-identical after stripping the
    // genesis wrapper's generated_at.
    let first = to_json(&assemble(repo.root(), as_of()).expect("first assemble")).expect("json");
    let second = to_json(&assemble(repo.root(), as_of()).expect("second assemble")).expect("json");
    let strip = |text: &str| {
        text.lines()
            .filter(|line| !line.contains("\"generated_at\""))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(strip(&first), strip(&second), "envelope is deterministic");
}

#[test]
fn in_flight_list_bounded() {
    use capabilities_many_deltas::{MANY_DELTA_CAPABILITY, MANY_DELTA_COUNT, delta_change_id};

    let repo = capabilities_many_deltas::many_deltas_repo();
    repo.write(
        ".podras/capabilities.toml",
        &format!(
            "last_reviewed = \"2026-06-01\"\n\n\
             [[capabilities]]\nid = \"{MANY_DELTA_CAPABILITY}\"\nstatus = \"deprecated\"\n"
        ),
    );

    let lens = assemble(repo.root(), as_of()).expect("lens assembles");
    assert_eq!(lens.capabilities.len(), 1, "one entry");
    let entry = &lens.capabilities[0];
    assert_eq!(entry.in_flight.len(), 10, "in-flight list is capped at 10");
    let expected: Vec<String> = (0..10).map(delta_change_id).collect();
    assert_eq!(entry.in_flight, expected, "in-flight ids are ascending");
    assert_eq!(
        entry.in_flight_total, MANY_DELTA_COUNT,
        "the full count is carried alongside the cap"
    );
    let touched: Vec<_> = lens
        .warnings
        .iter()
        .filter(|warning| warning.code == podras::capabilities::warnings::CapabilitiesWarningKind::DeprecatedCapabilityTouched)
        .collect();
    assert_eq!(
        touched.len(),
        1,
        "deprecated_capability_touched fires exactly once"
    );

    let envelope = to_json(&lens).expect("envelope renders");
    assert!(
        envelope.contains("\"in_flight_total\""),
        "envelope renders: {envelope}"
    );
}

#[test]
fn absent_curated_file_is_a_present_lens() {
    let repo = TempRepo::new();
    repo.write(
        "openspec/specs/alerts/spec.md",
        "## Purpose\n\nAlerting.\n\n### Requirement: Route\nRoute pages.\n",
    );
    let lens = assemble(repo.root(), as_of()).expect("lens assembles");
    assert_eq!(lens.capabilities.len(), 1);
    assert!(
        lens.capabilities[0].lifecycle_status.is_none(),
        "absent curation leaves lifecycle null"
    );
    assert!(
        !lens
            .warnings
            .iter()
            .any(|warning| warning.subject == "alerts"
                || warning.code
                    == podras::capabilities::warnings::CapabilitiesWarningKind::UnknownCuratedId),
        "no unknown-curated warning fires"
    );
    assert!(
        !lens.warnings.iter().any(|warning| warning.code
            == podras::capabilities::warnings::CapabilitiesWarningKind::CapabilitiesReviewOverdue),
        "no review warning without a curated file"
    );
}

#[test]
fn absent_openspec_root_is_a_missing_row_with_empty_lens() {
    let repo = TempRepo::new();
    let lens = assemble(repo.root(), as_of()).expect("lens assembles");
    assert!(lens.capabilities.is_empty(), "no capability entries");
    assert!(!lens.truncation.applied, "nothing truncated");
    assert_eq!(lens.warnings, Vec::new(), "no capability-naming warning");
    let openspec = lens
        .sources
        .iter()
        .find(|row| row.name == podras::model::SourceName::Openspec)
        .expect("the evidence row is present");
    assert_eq!(
        openspec.status,
        podras::model::SourceState::Missing,
        "the evidence row reports the absent store"
    );
}

#[test]
fn schema_validates_a_produced_envelope() {
    let repo = deprecated_in_flight_repo();
    let envelope: serde_json::Value = serde_json::from_str(
        &to_json(&assemble(repo.root(), as_of()).expect("assembles")).expect("json"),
    )
    .expect("envelope is JSON");
    let validator = jsonschema::validator_for(
        &serde_json::from_str(&schema().expect("schema renders")).expect("schema is JSON"),
    )
    .expect("schema compiles");
    let errors: Vec<String> = match validator.validate(&envelope["data"]) {
        Ok(()) => Vec::new(),
        Err(error) => vec![error.to_string()],
    };
    assert!(errors.is_empty(), "payload fails its schema: {errors:?}");
}

#[test]
fn corrupted_curated_file_is_a_hard_error_and_writes_nothing() {
    let repo = TempRepo::new();
    repo.write(
        "openspec/specs/alerts/spec.md",
        "## Purpose\n\nAlerting.\n\n### Requirement: Route\nRoute pages.\n",
    );
    repo.write(".podras/capabilities.toml", "not toml at all [[[");

    let before = repo.tree_snapshot();
    let error =
        podras::commands::capabilities(repo.root(), false, true, Some(as_of()), false, None)
            .expect_err("a corrupted curated file is a hard error");
    let code = match &error {
        podras::error::Error::Domain { code, .. } => code.to_string(),
        other => panic!("expected a domain error, got {other:?}"),
    };
    assert!(
        code == "capabilities_parse_error" || code == "capabilities_invalid",
        "the error names the curated file problem: {code}"
    );
    assert_eq!(before, repo.tree_snapshot(), "a failed run writes nothing");
}

#[test]
fn corrupted_curated_file_fails_schema_mode_too() {
    let repo = TempRepo::new();
    repo.write("openspec/specs/alerts/spec.md", "### Requirement: Route\n");
    repo.write(".podras/capabilities.toml", "not toml at all [[");

    let error =
        podras::commands::capabilities(repo.root(), false, false, Some(as_of()), true, None)
            .expect_err("--schema validates the curated decision record first");
    match &error {
        podras::error::Error::Domain { code, .. } => assert!(
            *code == "capabilities_parse_error" || *code == "capabilities_invalid",
            "the error names the curated file problem: {code}"
        ),
        other => panic!("expected a domain error, got {other:?}"),
    }
}

#[test]
fn narrative_renders_enums_and_constraints_only() {
    use capabilities_many_deltas::MANY_DELTA_CAPABILITY;

    let repo = capabilities_many_deltas::many_deltas_repo();
    repo.write(
        ".podras/capabilities.toml",
        &format!(
            "last_reviewed = \"2026-06-01\"\n\n\
             [[capabilities]]\nid = \"{MANY_DELTA_CAPABILITY}\"\nstatus = \"deprecated\"\n"
        ),
    );
    let lens = assemble(repo.root(), as_of()).expect("lens assembles");
    let text = markdown(&lens);

    assert!(
        text.starts_with("# Capabilities lens\n"),
        "title first: {text}"
    );
    assert!(text.contains("openspec"), "evidence line names the source");
    assert!(text.contains("2026-07-01"), "as_of is rendered");
    assert!(
        text.contains(MANY_DELTA_CAPABILITY),
        "the capability id is rendered: {text}"
    );
    assert!(
        text.contains("deprecated") && text.contains("in-flight"),
        "the enum vocabularies are rendered: {text}"
    );
    assert!(
        text.contains("10 of 15") || text.contains("(15 total)"),
        "an in-flight omission is declared in the narrative: {text}"
    );
    assert!(
        text.contains("deprecated_capability_touched"),
        "warnings render code, subject, and detail: {text}"
    );
    for banned in ["You should", "Consider", "health", "verdict", "recommend"] {
        assert!(
            !text.contains(banned),
            "the narrative carries no prose or advice ({banned}): {text}"
        );
    }
}

#[test]
fn narrative_empty_inventory_renders_headers_with_zero_rows() {
    let repo = TempRepo::new();
    let lens = assemble(repo.root(), as_of()).expect("lens assembles");
    let text = markdown(&lens);
    assert!(text.contains("# Capabilities lens"), "title: {text}");
    assert!(
        text.contains("## Capabilities"),
        "capabilities header: {text}"
    );
    assert!(text.contains("## Warnings"), "warnings header: {text}");
}

#[test]
fn artifact_file_names_are_declared() {
    assert_eq!(MARKDOWN_FILE, "CAPABILITIES.md");
    assert_eq!(JSON_FILE, "CAPABILITIES.json");
}
