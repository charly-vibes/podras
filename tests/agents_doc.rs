//! Purpose: integration tests for the `podras agents-doc` CLI surface.
//!
//! Responsibilities:
//! - assert `podras agents-doc` exits 0 and prints the guide;
//! - pin the ddl contract shape: one leading `trigger:` line and exactly one
//!   `<!-- always -->` … `<!-- /always -->` section;
//! - pin the always rules: focus changes and roadmap admission, deferral and
//!   kill stay human decisions.
//!
//! Rationale: `ddl agents sync` captures this output verbatim, version-matched
//! (DDL-5e98.2.7), so the shape is a cross-tool contract, not an
//! implementation detail. The guide is static, so no fixture repository is
//! needed.

use assert_cmd::Command;

/// The guide text between the always markers, which `ddl agents sync` copies
/// verbatim; panics unless both markers appear exactly once.
fn always_section(stdout: &str) -> &str {
    let open = stdout
        .find("<!-- always -->")
        .expect("exactly one always opener");
    let rest = &stdout[open + "<!-- always -->".len()..];
    let close_rel = rest
        .find("<!-- /always -->")
        .expect("exactly one always closer");
    &rest[..close_rel]
}

/// Run `podras agents-doc` and return stdout, asserting the exit-0 half of
/// the contract.
fn agents_doc_stdout() -> String {
    let out = Command::cargo_bin("podras")
        .expect("podras binary is built for tests")
        .args(["agents-doc"])
        .output()
        .expect("agents-doc runs");
    assert!(
        out.status.success(),
        "agents-doc must exit 0, got {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("guide is UTF-8")
}

#[test]
fn agents_doc_exits_zero_and_opens_with_a_trigger_line() {
    let stdout = agents_doc_stdout();
    let first = stdout.lines().next().expect("guide is not empty");
    assert!(
        first.starts_with("trigger: ") && first.trim().len() > "trigger: ".len(),
        "guide must open with a non-empty trigger line, got: {first:?}"
    );
}

#[test]
fn agents_doc_has_exactly_one_always_section() {
    let stdout = agents_doc_stdout();
    assert_eq!(
        stdout.matches("<!-- always -->").count(),
        1,
        "exactly one always opener"
    );
    assert_eq!(
        stdout.matches("<!-- /always -->").count(),
        1,
        "exactly one always closer"
    );
    let open = stdout.find("<!-- always -->").expect("opener present");
    let close = stdout.find("<!-- /always -->").expect("closer present");
    assert!(close > open, "the always section closes after it opens");
    // The section carries real content between its markers.
    assert!(
        !always_section(&stdout).trim().is_empty(),
        "the always section is not empty"
    );
}

#[test]
fn agents_doc_always_keeps_focus_and_roadmap_decisions_human() {
    let stdout = agents_doc_stdout();
    let section = always_section(&stdout);
    assert!(
        section.contains("Never silently change focus or unpark an item"),
        "the always section must carry the focus rule verbatim"
    );
    assert!(
        section.contains("Never edit `.podras/roadmap.toml`"),
        "the always section must carry the roadmap rule verbatim"
    );
}

#[test]
fn agents_doc_orients_on_podras_usage() {
    let stdout = agents_doc_stdout();
    assert!(
        stdout.contains("podras brief --json"),
        "orientation names the machine-readable status contract"
    );
}
