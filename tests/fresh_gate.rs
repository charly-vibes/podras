//! Purpose: prove `podras brief --fresh` gates source currency without
//! touching `podras brief`'s fault-resistance contract.
//!
//! Responsibilities:
//! - `fresh_gate_rejects_conflicting_flags`: `--fresh` and `--write` are a
//!   usage error (exit 2) that writes nothing;
//! - `fresh_gate_passes`: an all-fresh fixture exits 0 with empty stdout;
//! - `fresh_gate_fails_with_hint`: a stale beads export exits 1 with the
//!   source name, the observed date, and the refresh hint on stderr, while
//!   the same fixture's plain `podras brief` still exits 0;
//! - `fresh_gate_unknown_exits_2`: a selected source with no readable data
//!   is `unknown`, not stale — exit 2;
//! - `fresh_gate_narrows_set`: an unselected stale source never fails the
//!   gate;
//! - the hint table covers every declared source;
//! - the invariant: `podras brief` on a two-stale fixture exits 0 — the
//!   gate alone enforces.
//!
//! Rationale: the gate's exit-code contract (0 fresh, 1 stale, 2 usage or
//! unevaluable) is the hook interface; the brief itself must never exit
//! non-zero on degraded sources, so the two contracts are pinned side by
//! side here.

mod common;

use std::process::Output;

use assert_cmd::Command;
use serde_json::Value;

use podras::freshness;
use podras::model::SourceName;

/// Fixed evaluation instant the fixtures commit their sources at.
const SOURCE_DATE: &str = "2026-11-01T00:00:00Z";
const SOURCE_DAY: &str = "2026-11-01";

/// Run the built binary inside the fixture repository.
fn podras(repo: &common::TempRepo, args: &[&str]) -> Output {
    Command::cargo_bin("podras")
        .expect("podras binary is built for tests")
        .args(args)
        .current_dir(repo.root())
        .env("HOME", repo.root())
        .output()
        .expect("run podras in fixture repository")
}

/// The fixture's stdout as UTF-8, for emptiness and content assertions.
fn stdout_of(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("podras stdout is UTF-8")
}

/// The fixture's stderr as UTF-8, for gate diagnostics.
fn stderr_of(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("podras stderr is UTF-8")
}

/// A fixture with every declared source present and readable, all observed
/// at the fixture's fixed instant.
fn populated() -> common::TempRepo {
    let repo = common::TempRepo::new();
    repo.beads_jsonl(&[("podras-a", "Read path", "open")]);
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

/// A fixture whose git history stays fresh at every evaluation date used
/// here (committed 2026-11-11) while beads and whisper carry chosen, older
/// observation instants.
fn stale_fixture(beads_at: &str, whisper_at: &str) -> common::TempRepo {
    let repo = common::TempRepo::new();
    repo.beads_jsonl_at(&[("podras-a", "Read path", "open")], &[], beads_at);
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
    repo.write("openspec/specs/brief-v1/spec.md", "# Brief v1\n");
    repo.write(
        ".whisper/branches/main/notes.md",
        &format!("- {whisper_at} [id:fixture] (#main) Format: 1\n  An observation.\n"),
    );
    // Committing at a later date keeps git fresh even when beads and whisper
    // are judged stale, so the fixture isolates exactly two stale sources.
    repo.commit_at("2026-11-11T00:00:00Z", "fixture sources");
    repo
}

#[test]
fn fresh_gate_rejects_conflicting_flags() {
    let repo = populated();
    let before = repo.tree_snapshot();

    let output = podras(&repo, &["brief", "--fresh", "--write"]);
    assert_eq!(
        output.status.code(),
        Some(2),
        "--fresh --write is a usage error: {}",
        stderr_of(&output)
    );
    assert_eq!(
        repo.tree_snapshot(),
        before,
        "a rejected gate invocation writes nothing"
    );
}

#[test]
fn fresh_gate_passes() {
    let repo = populated();
    let before = repo.tree_snapshot();

    let output = podras(&repo, &["brief", "--fresh", "--as-of", "2026-11-05"]);
    assert!(
        output.status.success(),
        "all-fresh fixture passes: {}",
        stderr_of(&output)
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "a pass is exit 0, not generic success"
    );
    assert_eq!(stdout_of(&output), "", "gate stdout stays empty");
    assert_eq!(repo.tree_snapshot(), before, "the gate is read-only");
}

#[test]
fn fresh_gate_fails_with_hint() {
    // The gate: beads observed 10 days before the evaluation date is stale;
    // git (2026-11-11) and whisper (10 days) are still fresh there.
    let repo = stale_fixture(SOURCE_DATE, SOURCE_DATE);
    let output = podras(&repo, &["brief", "--fresh", "--as-of", "2026-11-11"]);
    assert_eq!(output.status.code(), Some(1), "stale beads exit 1");
    let stderr = stderr_of(&output);
    assert!(
        stderr.contains("beads"),
        "stderr names the source: {stderr}"
    );
    assert!(stderr.contains("stale"), "stderr says stale: {stderr}");
    assert!(
        stderr.contains(SOURCE_DAY),
        "stderr carries the observed date: {stderr}"
    );
    assert!(
        stderr.contains("bd export"),
        "stderr carries the refresh hint: {stderr}"
    );
    assert_eq!(stdout_of(&output), "", "gate stdout stays empty");

    // The same fixture's plain brief stays fault-resistant.
    let brief = podras(&repo, &["brief", "--as-of", "2026-11-11"]);
    assert!(
        brief.status.success(),
        "podras brief never fails on stale sources"
    );
}

#[test]
fn fresh_gate_unknown_exits_2() {
    let repo = populated();
    std::fs::remove_file(repo.root().join(".beads/issues.jsonl"))
        .expect("remove the beads export fixture");

    let output = podras(
        &repo,
        &["brief", "--fresh", "beads", "--as-of", "2026-11-05"],
    );
    assert_eq!(
        output.status.code(),
        Some(2),
        "no data present is unknown, exit 2: {}",
        stderr_of(&output)
    );
    let stderr = stderr_of(&output);
    assert!(
        stderr.contains("beads"),
        "stderr names the source: {stderr}"
    );
    assert!(stderr.contains("unknown"), "stderr says unknown: {stderr}");
}

#[test]
fn fresh_gate_unknown_name_exits_2() {
    let repo = populated();

    let output = podras(
        &repo,
        &["brief", "--fresh", "nosuch", "--as-of", "2026-11-05"],
    );
    assert_eq!(
        output.status.code(),
        Some(2),
        "an undeclared source name is a usage error"
    );
    let stderr = stderr_of(&output);
    assert!(
        stderr.contains("nosuch"),
        "stderr echoes the bad name: {stderr}"
    );
}

#[test]
fn fresh_gate_narrows_set() {
    // Whisper is 35 days stale at 2026-11-05, beads and git are fresh:
    // selecting only beads must pass even though the default set would
    // fail on whisper.
    let repo = stale_fixture(SOURCE_DATE, "2026-10-01T00:00:00Z");
    let output = podras(
        &repo,
        &["brief", "--fresh", "beads", "--as-of", "2026-11-05"],
    );
    assert!(
        output.status.success(),
        "unselected stale whisper must not fail the gate: {}",
        stderr_of(&output)
    );
    assert_eq!(stdout_of(&output), "", "gate stdout stays empty");

    // And the un-narrowed gate does fail on whisper (35 > 14), naming it.
    let all = podras(&repo, &["brief", "--fresh", "--as-of", "2026-11-05"]);
    assert_eq!(
        all.status.code(),
        Some(1),
        "default set judges every source"
    );
    let stderr = stderr_of(&all);
    assert!(
        stderr.contains("whisper") && stderr.contains("stale"),
        "default-set gate names the stale source: {stderr}"
    );
}

#[test]
fn refresh_hint_table_covers_every_declared_source() {
    for source in SourceName::ALL {
        let hint = freshness::refresh_hint(source);
        assert!(!hint.trim().is_empty(), "{source:?} must declare a hint");
    }
    assert_eq!(
        freshness::refresh_hint(SourceName::Beads),
        "bd export -o .ddl/beads/issues.jsonl"
    );
    assert_eq!(
        freshness::refresh_hint(SourceName::Curation),
        "podras focus <id>"
    );
}

#[test]
fn brief_stays_fault_resistant_on_two_stale_sources() {
    let repo = stale_fixture("2026-10-01T00:00:00Z", "2026-10-01T00:00:00Z");

    let output = podras(&repo, &["brief", "--json", "--as-of", "2026-11-05"]);
    assert!(
        output.status.success(),
        "podras brief exits 0 even with two stale sources"
    );
    let envelope: Value = serde_json::from_str(stdout_of(&output).trim())
        .expect("brief --json emits a JSON envelope");
    assert_eq!(envelope["ok"].as_bool(), Some(true));

    let sources = envelope["data"]["sources"]
        .as_array()
        .expect("the envelope carries per-source rows");
    let stale_of = |name: &str| -> Option<&str> {
        sources
            .iter()
            .find(|row| row["name"].as_str() == Some(name))
            .map(|row| row["staleness"].as_str().expect("staleness is a string"))
    };
    assert_eq!(
        stale_of("beads"),
        Some("stale"),
        "beads is stale in the rows"
    );
    assert_eq!(
        stale_of("whisper"),
        Some("stale"),
        "whisper is stale in the rows"
    );
    assert_eq!(stale_of("git"), Some("fresh"), "fresh git stays fresh");
}
