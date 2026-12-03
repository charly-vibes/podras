//! Purpose: integration tests for the curated `.podras/capabilities.toml`
//! model in `crate::capabilities::file`.
//!
//! Responsibilities:
//! - cover parse and round-trip of `last_reviewed` plus two entries;
//! - pin the aggregated `capabilities_invalid` code for duplicate ids,
//!   non-slug ids, and off-enum statuses;
//! - pin `capabilities_parse_error` for unknown keys and absent-vs-empty
//!   file distinction.
//!
//! Rationale: the curated file is a human decision record, so the tests
//! assert one aggregated message per rule violation (never fail-on-first),
//! exactly as a human fixing the file in one pass needs.

mod common;

use podras::capabilities::file::{
    CapabilitiesFile, CapabilityStatus, CuratedCapability, load, validate, violations,
};

/// A file with `last_reviewed` and two entries parses and round-trips.
#[test]
fn parses_and_round_trips_two_entries() {
    let source = r#"
last_reviewed = "2026-11-30"

[[capabilities]]
id = "brief-cold-read"
status = "stable"
owner = "charly"
since = "2026-10-01"

[[capabilities]]
id = "harvest-auto-close"
status = "experimental"
"#;
    let repo = common::TempRepo::default();
    repo.write(".podras/capabilities.toml", source.trim_start());

    let file = load(repo.root()).expect("load").expect("present");
    assert_eq!(file.last_reviewed.as_deref(), Some("2026-11-30"));
    assert_eq!(
        file.capabilities,
        vec![
            CuratedCapability {
                id: "brief-cold-read".to_string(),
                status: "stable".to_string(),
                owner: Some("charly".to_string()),
                since: Some("2026-10-01".to_string()),
                superseded_by: None,
            },
            CuratedCapability {
                id: "harvest-auto-close".to_string(),
                status: "experimental".to_string(),
                owner: None,
                since: None,
                superseded_by: None,
            },
        ]
    );
    validate(&file).expect("valid");

    let round_tripped: CapabilitiesFile =
        toml::from_str(&toml::to_string_pretty(&file).expect("serialize")).expect("re-parse");
    assert_eq!(round_tripped, file);
}

/// A duplicate id yields one aggregated `capabilities_invalid` naming both
/// the entry and the rule.
#[test]
fn duplicate_id_is_one_aggregated_invalid() {
    let file = file_with_ids("dup-cap", "dup-cap");
    let messages = violations(&file);
    assert_eq!(messages.len(), 1, "one violation: {messages:?}");
    let message = &messages[0];
    assert!(message.contains("capabilities[1]"), "{message}");
    assert!(message.contains("`dup-cap`"), "{message}");
    assert!(message.contains("duplicate"), "{message}");
    assert_eq!(invalid_code(&file), "capabilities_invalid");
}

/// A non-slug id yields one aggregated `capabilities_invalid`.
#[test]
fn non_slug_id_is_one_aggregated_invalid() {
    let file = file_with_ids("Bad_Cap", "fine-cap");
    let messages = violations(&file);
    assert_eq!(messages.len(), 1, "one violation: {messages:?}");
    let message = &messages[0];
    assert!(message.contains("capabilities[0]"), "{message}");
    assert!(message.contains("`Bad_Cap`"), "{message}");
    assert_eq!(invalid_code(&file), "capabilities_invalid");
}

/// An off-enum status parses fine but is `capabilities_invalid`, naming the
/// entry, the offending value, and the closed enum.
#[test]
fn off_enum_status_is_invalid_naming_the_closed_enum() {
    let source = r#"
[[capabilities]]
id = "frozen-cap"
status = "frozen"
"#;
    let repo = common::TempRepo::default();
    repo.write(".podras/capabilities.toml", source.trim_start());

    // Task lifecycle_enum_closed: the entry parses first (the raw status is
    // a plain string, so this is not a serde parse error); `load` is the one
    // that rejects it with `capabilities_invalid`.
    let file: CapabilitiesFile =
        toml::from_str(&repo.read(".podras/capabilities.toml")).expect("entry parses");
    assert_eq!(file.capabilities[0].status, "frozen");

    let messages = violations(&file);
    assert_eq!(messages.len(), 1, "one violation: {messages:?}");
    let message = &messages[0];
    assert!(message.contains("capabilities[0]"), "{message}");
    assert!(message.contains("`frozen-cap`"), "{message}");
    assert!(message.contains("`frozen`"), "{message}");
    assert!(
        message.contains("experimental")
            && message.contains("stable")
            && message.contains("deprecated"),
        "closed enum named: {message}"
    );
    assert_eq!(invalid_code(&file), "capabilities_invalid");
}

/// An unknown key is a parse error naming the file.
#[test]
fn unknown_key_is_parse_error() {
    let source = r#"
[[capabilities]]
id = "ok-cap"
status = "stable"
wat = 1
"#;
    let repo = common::TempRepo::default();
    repo.write(".podras/capabilities.toml", source.trim_start());

    let error = load(repo.root()).expect_err("parse error");
    let (code, message) = domain(&error);
    assert_eq!(code, "capabilities_parse_error");
    assert!(message.contains("capabilities.toml"), "{message}");
}

/// A TOML syntax error is a parse error.
#[test]
fn toml_syntax_error_is_parse_error() {
    let repo = common::TempRepo::default();
    repo.write(".podras/capabilities.toml", "[[capabilities");

    let error = load(repo.root()).expect_err("parse error");
    assert_eq!(domain(&error).0, "capabilities_parse_error");
}

/// An absent file is `Ok(None)`.
#[test]
fn absent_file_is_none() {
    let repo = common::TempRepo::default();
    assert_eq!(load(repo.root()).expect("load"), None);
}

/// A present-but-empty file is `Some` with an empty list, distinct from
/// absence.
#[test]
fn present_empty_file_is_some_with_empty_list() {
    let repo = common::TempRepo::default();
    repo.write(".podras/capabilities.toml", "");

    let file = load(repo.root()).expect("load").expect("present");
    assert_eq!(file.capabilities, Vec::new());
    validate(&file).expect("valid");
}

/// The closed enum parses every member by its serde name.
#[test]
fn capability_status_parses_all_members() {
    assert_eq!(parse_status("experimental"), CapabilityStatus::Experimental);
    assert_eq!(parse_status("stable"), CapabilityStatus::Stable);
    assert_eq!(parse_status("deprecated"), CapabilityStatus::Deprecated);
    assert!(parse_status_result("frozen").is_err());
}

// --- helpers ---

fn file_with_ids(first: &str, second: &str) -> CapabilitiesFile {
    CapabilitiesFile {
        last_reviewed: None,
        capabilities: vec![
            CuratedCapability {
                id: first.to_string(),
                status: "stable".to_string(),
                owner: None,
                since: None,
                superseded_by: None,
            },
            CuratedCapability {
                id: second.to_string(),
                status: "experimental".to_string(),
                owner: None,
                since: None,
                superseded_by: None,
            },
        ],
    }
}

fn domain(error: &podras::error::Error) -> (String, String) {
    match error {
        podras::error::Error::Domain { code, message, .. } => (code.to_string(), message.clone()),
        other => panic!("expected domain error, got {other:?}"),
    }
}

fn invalid_code(file: &CapabilitiesFile) -> String {
    let repo = common::TempRepo::default();
    repo.write(
        ".podras/capabilities.toml",
        &toml::to_string_pretty(file).expect("serialize"),
    );
    let error = load(repo.root()).expect_err("invalid");
    domain(&error).0
}

fn parse_status(raw: &str) -> CapabilityStatus {
    parse_status_result(raw).expect("valid status")
}

fn parse_status_result(raw: &str) -> Result<CapabilityStatus, String> {
    raw.parse::<CapabilityStatus>()
}
