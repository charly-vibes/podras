//! Purpose: integration tests for the `podras brief` CLI surface.
//!
//! Responsibilities:
//! - assert `brief --json` emits a genesis success envelope with the typed data;
//! - assert two runs differ only in `generated_at`;
//! - assert a missing mandatory source still exits 0 with a warning.
//!
//! Rationale: the CLI is the only public entry point for the read path, so its
//! envelope wrapper, determinism, and degradation guarantees are tested there
//! rather than inferred from library functions.

mod common;

use assert_cmd::Command;
use serde_json::Value;

fn podras_in(repo: &common::TempRepo, args: &[&str]) -> assert_cmd::assert::Assert {
    Command::cargo_bin("podras")
        .expect("podras binary is built for tests")
        .args(args)
        .current_dir(repo.root())
        .env("HOME", repo.root())
        .assert()
}

/// Run `brief --json` and return the parsed envelope.
fn brief_json(repo: &common::TempRepo) -> Value {
    let output = podras_in(repo, &["brief", "--json"])
        .success()
        .get_output()
        .stdout
        .clone();
    let stdout = String::from_utf8(output).expect("brief envelope is UTF-8");
    serde_json::from_str(stdout.trim()).expect("brief --json emits a JSON envelope")
}

/// A fixture with every declared source present and readable.
fn populated() -> common::TempRepo {
    let repo = common::TempRepo::new();
    repo.beads_jsonl(&[
        ("podras-a", "Read path", "open"),
        ("podras-b", "Envelope", "open"),
    ]);
    repo.curation(
        r#"purpose_lite = "podras: fixture repository"
max_focus = 1
publish_whisper = false

[health]
status = "unknown"

[[focus]]
id = "podras-a"
reason = "fixture focus"
focused_since = "2026-11-01"
confirmed_at = "2026-11-01"
"#,
    );
    repo.spec_change("fixture-change", "# Fixture change\n");
    repo.write("openspec/specs/brief-v1/spec.md", "# Brief v1\n");
    repo.whisper_branch("main", "Ship the brief read path.");
    repo.commit("fixture sources");
    repo
}

#[test]
fn brief_json_emits_genesis_envelope() {
    let repo = populated();

    let envelope = brief_json(&repo);
    assert_eq!(
        envelope["ok"].as_bool(),
        Some(true),
        "success envelope: {envelope}"
    );
    assert_eq!(
        envelope["envelope_kind"], "ok",
        "brief is a success envelope: {envelope}"
    );
    let data = envelope["data"]
        .as_object()
        .expect("data carries the typed brief payload");
    assert_eq!(
        data.get("schema_version").and_then(Value::as_str),
        Some("brief.v1"),
        "the payload declares the brief schema version: {envelope}"
    );
}

#[test]
fn brief_json_is_deterministic_except_generated_at() {
    let repo = populated();

    let first = brief_json(&repo);
    let second = brief_json(&repo);

    let mut first_data = first["data"].clone();
    let mut second_data = second["data"].clone();
    assert!(
        first_data.get("generated_at").is_some(),
        "the data carries a generation stamp: {first}"
    );
    first_data
        .as_object_mut()
        .expect("brief payload is an object")
        .remove("generated_at");
    second_data
        .as_object_mut()
        .expect("brief payload is an object")
        .remove("generated_at");

    assert_eq!(
        first_data, second_data,
        "two runs over identical inputs differ only in generated_at"
    );
}

#[test]
fn missing_beads_still_exits_zero_with_warning() {
    let repo = common::TempRepo::new();

    let envelope = brief_json(&repo);

    let data = &envelope["data"];
    let beads = data["sources"]
        .as_array()
        .expect("data.sources is an array")
        .iter()
        .find(|source| source["name"] == "beads")
        .expect("beads source row is declared");
    assert_eq!(
        beads["status"], "missing",
        "a fixture without .beads/ reports beads missing: {beads}"
    );
    let warnings = data["warnings"]
        .as_array()
        .expect("data.warnings is an array");
    assert!(
        warnings.iter().any(|warning| warning["source"] == "beads"),
        "missing beads must emit a warning: {warnings:?}"
    );
}

/// Run a verb with piped stdout (no explicit format flag) and return stdout.
fn piped(repo: &common::TempRepo, args: &[&str]) -> String {
    let output = podras_in(repo, args).success().get_output().stdout.clone();
    String::from_utf8(output).expect("stdout is UTF-8")
}

/// A minimal valid roadmap file so `podras roadmap` renders at all.
const ROADMAP_TOML: &str = "[identity]\npath = \"README.md#why\"\nlast_reviewed = \"2026-11-01\"\n\n[[bets]]\nid = \"read-path\"\ntitle = \"Read path\"\noutcome = \"The bet lands\"\nhorizon = \"now\"\nappetite_weeks = 6\nowner = \"charly\"\nstatus = \"shaping\"\nadmitted_at = \"2026-11-01\"\nlast_reviewed = \"2026-11-01\"\n";

#[test]
fn piped_brief_defaults_to_envelope() {
    let repo = populated();

    let stdout = piped(&repo, &["brief"]);

    let envelope: Value = serde_json::from_str(stdout.trim())
        .expect("piped brief defaults to a JSON envelope, not narrative");
    assert_eq!(envelope["ok"], true, "success envelope: {envelope}");
    assert_eq!(
        envelope["envelope_version"], "0.1",
        "the envelope carries the contract version, not the CLI version: {envelope}"
    );
}

#[test]
fn piped_lens_verbs_default_to_envelope() {
    let roadmap = common::TempRepo::new();
    roadmap.roadmap(ROADMAP_TOML);
    let capabilities = populated();
    let harvest = populated();

    for (verb, repo) in [
        ("roadmap", &roadmap),
        ("capabilities", &capabilities),
        ("harvest", &harvest),
    ] {
        let stdout = piped(repo, &[verb]);
        let envelope: Value = serde_json::from_str(stdout.trim())
            .unwrap_or_else(|error| panic!("{verb} piped defaults to an envelope: {error}"));
        assert_eq!(envelope["ok"], true, "{verb} success envelope: {envelope}");
    }
}

#[test]
fn write_envelope_splits_streams() {
    let repo = populated();

    let asserted = podras_in(&repo, &["brief", "--write"]).success();
    let output = asserted.get_output();
    let stdout = String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8");
    let stderr = String::from_utf8(output.stderr.clone()).expect("stderr is UTF-8");

    let envelope: Value = serde_json::from_str(stdout.trim())
        .expect("piped brief --write keeps the JSON envelope on stdout");
    assert_eq!(envelope["ok"], true, "success envelope: {envelope}");
    assert!(
        stderr.contains("wrote BRIEF.md, BRIEF.json"),
        "the write report moves to stderr: {stderr}"
    );

    // The committed renders match a fresh render of the same inputs; the
    // output directory must already exist. The narrative carries a
    // wall-clock `generated_at` stamp, so compare with that line dropped:
    // two writes a second apart are otherwise equal, and the raw comparison
    // flakes whenever the writes straddle a second boundary. The drift gate
    // normalizes the same stamp (`strip_brief_volatile_markdown`).
    std::fs::create_dir(repo.root().join("fresh")).expect("create fresh output directory");
    piped(&repo, &["brief", "--write", "--out-dir", "fresh"]);
    assert_eq!(
        without_generated_at(&repo.read("BRIEF.md")),
        without_generated_at(&repo.read("fresh/BRIEF.md")),
        "committed render matches a fresh render"
    );
    let written: Value =
        serde_json::from_str(&repo.read("BRIEF.json")).expect("BRIEF.json is valid JSON");
    let fresh: Value = serde_json::from_str(&repo.read("fresh/BRIEF.json"))
        .expect("fresh BRIEF.json is valid JSON");
    assert_eq!(
        written["envelope_version"], fresh["envelope_version"],
        "committed and fresh envelopes agree on the contract version"
    );
    assert_eq!(
        written["data"]["schema_version"], fresh["data"]["schema_version"],
        "committed payload matches a fresh render"
    );
    assert!(
        written["data"]["schema_version"].is_string(),
        "the payload schema_version is a real field, not a shared absence: {written}"
    );
}

/// Drop the `Freshness: generated_at <wall clock>` line the write stamps in.
fn without_generated_at(markdown: &str) -> String {
    markdown
        .lines()
        .filter(|line| !line.starts_with("Freshness: generated_at "))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn human_overrides_auto_detect() {
    let repo = populated();

    let stdout = piped(&repo, &["brief", "--human"]);

    assert!(
        stdout.starts_with("# Project status brief"),
        "piped --human prints the narrative, not an envelope: {stdout}"
    );
    assert!(
        serde_json::from_str::<Value>(stdout.trim()).is_err(),
        "narrative output is never a JSON envelope"
    );
}
