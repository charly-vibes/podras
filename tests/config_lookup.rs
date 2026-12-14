//! Purpose: integration tests for the podras state-directory lookup.
//!
//! Responsibilities:
//! - assert the lookup precedence `PODRAS_DIR` → `.ddl/podras` → `.podras`;
//! - assert the legacy-location warning goes to stderr and never to stdout;
//! - assert an empty `PODRAS_DIR` behaves as unset;
//! - assert relative and absolute `PODRAS_DIR` values both resolve.
//!
//! Rationale: the fleet relocation moves podras state from `.podras/` into
//! `.ddl/podras/` as tracked files, so podras must find its state natively at
//! the new path while still honouring legacy checkouts; the warning stays on
//! stderr so JSON output remains pure.

mod common;

use assert_cmd::Command;
use predicates::prelude::*;

const VALID_CURATION: &str = "purpose_lite = \"test project\"\n";
const BROKEN_CURATION: &str = "max_focus = [";

/// Run `podras config --json` in the fixture repository with explicit
/// `PODRAS_DIR` control; `None` removes the variable entirely.
fn config(repo: &common::TempRepo, podras_dir: Option<&str>) -> assert_cmd::assert::Assert {
    let mut cmd = Command::cargo_bin("podras").expect("podras binary is built for tests");
    cmd.args(["config", "--json"])
        .current_dir(repo.root())
        .env("HOME", repo.root());
    match podras_dir {
        Some(value) => {
            cmd.env("PODRAS_DIR", value);
        }
        None => {
            cmd.env_remove("PODRAS_DIR");
        }
    }
    cmd.assert()
}

#[test]
fn legacy_state_is_found_with_a_stderr_warning() {
    let repo = common::TempRepo::new();
    repo.write(".podras/curation.toml", VALID_CURATION);

    config(&repo, None)
        .success()
        .stdout(predicates::str::contains("\"found\": true"))
        .stderr(predicates::str::contains("warning"))
        .stderr(predicates::str::contains(".podras"))
        .stderr(predicates::str::contains(".ddl/podras"));
}

#[test]
fn legacy_warning_never_touches_stdout() {
    let repo = common::TempRepo::new();
    repo.write(".podras/curation.toml", VALID_CURATION);

    config(&repo, None)
        .success()
        .stdout(
            predicates::str::contains("\"found\": true")
                .and(predicates::str::contains("relocated location").not()),
        )
        .stderr(predicates::str::contains("warning"));
}

#[test]
fn relocated_state_wins_when_both_locations_exist() {
    let repo = common::TempRepo::new();
    // The relocated copy is valid, the legacy copy is broken: reading the
    // legacy file would surface a validation error, reading `.ddl` must not.
    repo.write(".ddl/podras/curation.toml", VALID_CURATION);
    repo.write(".podras/curation.toml", BROKEN_CURATION);

    config(&repo, None)
        .success()
        .stdout(
            predicates::str::contains("\"found\": true")
                .and(predicates::str::contains("\"severity\": \"error\"").not()),
        )
        .stderr(predicates::str::contains("warning").not());
}

#[test]
fn relocated_state_is_found_without_a_warning() {
    let repo = common::TempRepo::new();
    repo.write(".ddl/podras/curation.toml", VALID_CURATION);

    config(&repo, None)
        .success()
        .stdout(predicates::str::contains("\"found\": true"))
        .stderr(predicates::str::contains("warning").not());
}

#[test]
fn env_override_absolute_path_is_honoured() {
    let repo = common::TempRepo::new();
    let external = tempfile::tempdir().expect("create external state directory");
    std::fs::write(external.path().join("curation.toml"), VALID_CURATION)
        .expect("write override state file");

    config(
        &repo,
        Some(external.path().to_str().expect("utf-8 tempdir")),
    )
    .success()
    .stdout(predicates::str::contains("\"found\": true"))
    .stderr(predicates::str::contains("warning").not());
}

#[test]
fn env_override_relative_path_resolves_inside_the_repository() {
    let repo = common::TempRepo::new();
    repo.write("relocated/curation.toml", VALID_CURATION);

    config(&repo, Some("relocated"))
        .success()
        .stdout(predicates::str::contains("\"found\": true"))
        .stderr(predicates::str::contains("warning").not());
}

#[test]
fn empty_podras_dir_is_treated_as_unset() {
    let repo = common::TempRepo::new();
    repo.write(".podras/curation.toml", VALID_CURATION);

    // The warning proves legacy was selected: a hijacking empty override
    // would point at the repository root and find nothing.
    config(&repo, Some(""))
        .success()
        .stdout(predicates::str::contains("\"found\": true"))
        .stderr(predicates::str::contains("warning"));
}

#[test]
fn fresh_repository_emits_no_warning() {
    let repo = common::TempRepo::new();

    config(&repo, None)
        .success()
        .stdout(predicates::str::contains("\"found\": false"))
        .stderr(predicates::str::contains("warning").not());
}
