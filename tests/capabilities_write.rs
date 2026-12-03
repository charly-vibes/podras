//! Purpose: integration tests for `podras capabilities --write`.
//!
//! Responsibilities:
//! - pin the committed pair: `--write` twice at the same `--as-of` produces
//!   `CAPABILITIES.md` (narrative lens sections only) and `CAPABILITIES.json`
//!   (the capabilities envelope), differing only in `generated_at`;
//! - pin full regeneration: a hand edit to `CAPABILITIES.md` is overwritten,
//!   never merged, by the next `--write`;
//! - pin the write boundary: nothing outside the two targets changes;
//! - pin the hard-error boundary: a corrupted curated file fails with
//!   `capabilities_parse_error` / `capabilities_invalid` and writes nothing.
//!
//! Rationale: committed renders are generated, never authored, so the write
//! path must be a pure regeneration through the shared pair writer, and a
//! human-owned decision record that fails to load must fail the command
//! before any artifact is touched.

mod common;

use common::TempRepo;

/// The evaluation date every write in this file uses.
fn as_of() -> &'static str {
    "2026-07-01"
}

/// Run the binary with `capabilities --write` in the fixture repository.
fn write_caps(repo: &TempRepo, extra: &[&str]) -> assert_cmd::assert::Assert {
    let mut args = vec!["capabilities", "--write", "--as-of", as_of()];
    args.extend_from_slice(extra);
    assert_cmd::Command::cargo_bin("podras")
        .expect("podras binary is built for tests")
        .args(args)
        .current_dir(repo.root())
        .env("HOME", repo.root())
        .assert()
}

/// Strip the volatile genesis `generated_at` stamp from an envelope.
fn strip_generated_at(json: &str) -> serde_json::Value {
    let mut value: serde_json::Value =
        serde_json::from_str(json).expect("artifact is a JSON envelope");
    value["data"]["generated_at"] = serde_json::Value::Null;
    value
}

/// A fixture with one spec, one in-flight change, and a curated deprecated row.
fn fixture() -> TempRepo {
    let repo = TempRepo::new();
    repo.write(
        "openspec/specs/billing/spec.md",
        "## Purpose\n\nBilling ledger.\n\n\
         ### Requirement: Invoice\nSend invoices.\n",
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
fn write_twice_yields_stable_pair_differing_only_in_generated_at() {
    let repo = fixture();

    write_caps(&repo, &[]).success();
    let first_md = repo.read("CAPABILITIES.md");
    let first_json = repo.read("CAPABILITIES.json");
    assert!(!first_md.is_empty(), "CAPABILITIES.md is written");
    assert!(!first_json.is_empty(), "CAPABILITIES.json is written");

    write_caps(&repo, &[]).success();
    let second_md = repo.read("CAPABILITIES.md");
    let second_json = repo.read("CAPABILITIES.json");
    assert_eq!(
        first_md, second_md,
        "the markdown narrative is deterministic at a fixed as-of"
    );
    assert_eq!(
        strip_generated_at(&first_json),
        strip_generated_at(&second_json),
        "the envelopes differ only in generated_at"
    );

    let envelope: serde_json::Value =
        serde_json::from_str(first_json.trim()).expect("CAPABILITIES.json parses");
    assert!(
        envelope["data"]["capabilities"].is_array(),
        "the payload carries the capabilities lens: {envelope}"
    );
    assert!(
        envelope["data"]["capabilities"]
            .as_array()
            .expect("capabilities list")
            .iter()
            .any(|entry| entry["id"] == "billing"),
        "the curated deprecated row appears in the envelope"
    );
    assert!(
        first_md.contains("billing"),
        "the narrative carries lens sections, not prose: {first_md}"
    );
}

#[test]
fn hand_edit_is_overwritten_not_merged() {
    let repo = fixture();
    write_caps(&repo, &[]).success();

    let edited = format!(
        "{}\n- hand-added capability: rogue\n",
        repo.read("CAPABILITIES.md")
    );
    repo.write("CAPABILITIES.md", &edited);

    write_caps(&repo, &[]).success();
    let regenerated = repo.read("CAPABILITIES.md");
    assert!(
        !regenerated.contains("rogue"),
        "the hand edit is overwritten, never merged: {regenerated}"
    );
    assert!(
        regenerated.contains("billing"),
        "the regenerated narrative is intact"
    );
}

#[test]
fn write_changes_nothing_outside_the_pair() {
    let repo = fixture();
    let before = repo.tree_snapshot();
    repo.write("committed/.keep", "");

    write_caps(&repo, &["--out-dir", "committed"]).success();
    let after = repo.tree_snapshot();

    let mut changed: Vec<&String> = after
        .iter()
        .filter(|(path, bytes)| *path != "committed/.keep" && before.get(*path) != Some(*bytes))
        .map(|(path, _)| path)
        .collect();
    changed.sort();
    assert_eq!(
        changed.iter().map(|path| path.as_str()).collect::<Vec<_>>(),
        vec!["committed/CAPABILITIES.json", "committed/CAPABILITIES.md"],
        "only the two targets change: {changed:?}"
    );
}

#[test]
fn missing_out_dir_is_a_hard_error_writing_nothing() {
    let repo = fixture();

    write_caps(&repo, &["--out-dir", "absent"])
        .failure()
        .stderr(predicates::str::contains("not an existing directory"));
    assert!(
        !repo.root().join("absent").exists(),
        "the directory is never created"
    );
}

#[test]
fn corrupted_curated_file_is_a_hard_domain_error_writing_nothing() {
    let repo = fixture();
    repo.write(".podras/capabilities.toml", "last_reviewed = 2026-06-01\n");
    let before = repo.tree_snapshot();

    let output = write_caps(&repo, &[]);
    output
        .failure()
        .stderr(predicates::str::contains("capabilities_"));

    let after = repo.tree_snapshot();
    assert_eq!(
        before, after,
        "a failed curated load writes nothing, not even temp files"
    );
}
