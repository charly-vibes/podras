//! Purpose: prove `podras harvest` proposes candidates without deciding anything.
//!
//! Responsibilities:
//! - `harvest_candidates_never_decisions`: typed candidates with evidence, but
//!   curation, tracker, focus, and parked state are byte-identical afterwards;
//! - `harvest_idempotent_provenance`: two runs at one `--as-of` emit the same
//!   candidates in the same order, every evidence ref resolves, and no
//!   repository file changes.
//!
//! Rationale: discovery is not commitment. Harvest is the one verb whose entire
//! value depends on being read-only, so these properties are exercised through
//! the binary rather than inferred from the assembler.

mod common;

use common::TempRepo;

#[path = "harvest/fixtures.rs"]
mod fixtures;

use std::fs;
use std::path::Path;

use podras::readers::{ReadContext, collect_with_home};

use fixtures::{
    assert_candidate_shape, assert_evidence_resolves, assert_human_render, assert_no_decisions,
    candidates, fixture, harvest_json, podras_in, snapshot,
};

#[test]
fn harvest_candidates_never_decisions() {
    let (repo, curation_before, beads_before) = fixture_with_snapshots();
    let envelope = harvest_json(&repo);
    let candidates = envelope["data"]["candidates"]
        .as_array()
        .expect("harvest envelope carries a candidates array");
    assert!(!candidates.is_empty(), "the fixture yields candidates");
    assert_candidate_shape(&envelope);
    assert_no_decisions(&repo, &curation_before, &beads_before);
    assert_human_render(&repo);
}

fn fixture_with_snapshots() -> (TempRepo, String, String) {
    let repo = fixture();
    let curation = repo.read(".podras/curation.toml");
    let beads = repo.read(".beads/issues.jsonl");
    (repo, curation, beads)
}

#[test]
fn brief_out_dir_targets_a_directory() {
    let repo = fixture();

    // `--out-dir` targets an existing directory: a missing target is a hard
    // error that writes nothing, here or anywhere else.
    let missing = repo.root().join("renders/nested");
    podras_in(
        &repo,
        &["brief", "--write", "--out-dir", missing.to_str().unwrap()],
    )
    .code(1);
    assert!(
        !missing.exists(),
        "a missing target directory is never created"
    );
    assert!(
        !repo.root().join("BRIEF.md").exists() && !repo.root().join("BRIEF.json").exists(),
        "a rejected target writes nothing at all"
    );

    let target = repo.root().join("renders");
    std::fs::create_dir(&target).expect("create the render target directory");

    podras_in(
        &repo,
        &["brief", "--write", "--out-dir", target.to_str().unwrap()],
    )
    .success();

    assert!(target.join("BRIEF.md").is_file(), "markdown pair member");
    assert!(target.join("BRIEF.json").is_file(), "json pair member");
    assert!(
        !repo.root().join("BRIEF.md").exists() && !repo.root().join("BRIEF.json").exists(),
        "an explicit target leaves the repository root untouched"
    );

    // The default remains the repository root.
    podras_in(&repo, &["brief", "--write"]).success();
    assert!(repo.root().join("BRIEF.md").is_file());
    assert!(repo.root().join("BRIEF.json").is_file());

    // `--out-dir` is meaningless without `--write`: a usage error, no write.
    let unwritten = repo.root().join("unwritten");
    podras_in(&repo, &["brief", "--out-dir", unwritten.to_str().unwrap()]).code(2);
    assert!(!unwritten.exists(), "a usage error writes nothing");
}

/// Notes that live only in the global whisper store must still become
/// candidates: harvest consumes the reader's latest entry instead of
/// re-deriving a repository-local note.
#[test]
fn global_note_store_supplies_note_candidates() {
    let (repo, home, context) = repo_with_global_note_only();
    let inputs = collect_with_home(&context, Some(home.path())).expect("collect fixture inputs");
    assert!(
        inputs
            .whisper
            .as_ref()
            .and_then(|whisper| whisper.latest_entry.as_ref())
            .is_some(),
        "the reader resolved the global note store"
    );

    let harvest = podras::harvest::assemble(repo.root(), &inputs);
    let notes_candidates: Vec<_> = harvest
        .candidates
        .iter()
        .filter(|candidate| candidate.kind.as_str() == "note_reference_unresolved")
        .collect();

    assert_eq!(
        notes_candidates.len(),
        1,
        "the global note reference yields one candidate: {:?}",
        harvest.candidates
    );
    let candidate = notes_candidates[0];
    assert!(
        candidate.summary.contains("podras-zzz"),
        "summary names the unresolved id: {}",
        candidate.summary
    );
    assert_eq!(candidate.evidence.len(), 1);
    assert_eq!(candidate.evidence[0].kind.as_str(), "notes");
    assert!(
        candidate.evidence[0]
            .reference
            .ends_with("notes.md#2026-11-18T09:00:00Z"),
        "notes evidence names the entry: {}",
        candidate.evidence[0].reference
    );
    let (path, _) = candidate.evidence[0]
        .reference
        .rsplit_once('#')
        .expect("notes evidence is `<path>#<entry timestamp>`");
    assert!(
        Path::new(path).is_file(),
        "notes evidence resolves to the global note file: {path}"
    );
}

#[test]
fn harvest_idempotent_provenance() {
    let repo = fixture();
    let before = snapshot(&repo);

    let first = harvest_json(&repo);
    let second = harvest_json(&repo);

    let mut first_data = first["data"].clone();
    let mut second_data = second["data"].clone();
    for payload in [&mut first_data, &mut second_data] {
        payload
            .as_object_mut()
            .expect("harvest payload is an object")
            .remove("generated_at");
    }
    assert_eq!(
        first_data, second_data,
        "identical inputs at one --as-of produce the same candidates"
    );

    let candidates = candidates(&second);
    assert_eq!(candidates.len(), 3, "{second}");
    assert_eq!(
        snapshot(&repo),
        before,
        "harvest changes no repository file between runs"
    );

    for candidate in candidates {
        assert_evidence_resolves(&repo, candidate);
    }
}

/// Fixture with one known `foo-` export id and a note body under test.
fn note_fixture(body: &str) -> TempRepo {
    let repo = TempRepo::new();
    repo.beads_jsonl(&[("foo-aaa", "Known prefix work", "open")]);
    repo.whisper_branch("main", body);
    repo
}

fn note_reference_candidates(repo: &TempRepo) -> Vec<String> {
    let context = ReadContext {
        repo_root: repo.root().to_path_buf(),
        as_of: Some(
            chrono::NaiveDate::from_ymd_opt(2026, 11, 18).expect("valid fixture evaluation date"),
        ),
        branch: Some("main".to_string()),
    };
    let inputs = collect_with_home(&context, None).expect("collect fixture inputs");
    let harvest = podras::harvest::assemble(repo.root(), &inputs);
    harvest
        .candidates
        .iter()
        .filter(|candidate| candidate.kind.as_str() == "note_reference_unresolved")
        .map(|candidate| candidate.summary.clone())
        .collect()
}

/// A filesystem path whose middle component looks like a tracker id is prose,
/// not a reference: no candidate may fire for either the path or its trailing
/// commit-shaped component.
#[test]
fn path_like_note_reference_yields_no_candidates() {
    let repo = note_fixture("Synced from /opt/foo-bar/abc1234 today.");
    assert_eq!(
        note_reference_candidates(&repo),
        Vec::<String>::new(),
        "a filesystem path must not become a tracker or commit candidate"
    );
}

/// Over-suppression guard: a genuinely absent id with a known prefix still
/// yields exactly one tracker candidate.
#[test]
fn unresolved_tracker_id_still_flagged() {
    let repo = note_fixture("See foo-bar-xyz1 for background.");
    assert_eq!(note_reference_candidates(&repo).len(), 1);
}

/// A trailing sentence period does not hide an unresolved id.
#[test]
fn unresolved_tracker_id_with_trailing_period_still_flagged() {
    let repo = note_fixture("See foo-bar-xyz1.");
    let summaries = note_reference_candidates(&repo);
    assert_eq!(summaries.len(), 1, "{summaries:?}");
    assert!(summaries[0].contains("foo-bar-xyz1"), "{}", summaries[0]);
}

/// A real commit named with a trailing period resolves: no candidate.
#[test]
fn real_commit_with_trailing_period_resolves() {
    let repo = TempRepo::new();
    repo.beads_jsonl(&[("foo-aaa", "Known prefix work", "open")]);
    repo.write("src/landed.rs", "// landed\n");
    repo.commit_at("2026-11-15T00:00:00Z", "landed work");
    let sha = repo.git(&["rev-parse", "--short=7", "HEAD"]);
    repo.whisper_branch("main", &format!("Landed in {sha}."));
    assert_eq!(
        note_reference_candidates(&repo),
        Vec::<String>::new(),
        "a real commit named with a trailing period must resolve"
    );
}

/// A dot-suffixed note reference to a RESOLVED id yields no candidate: the
/// joined token (`foo-bar-abc1.md`) must not hide that the id resolves.
#[test]
fn dot_suffixed_resolved_id_not_flagged() {
    let repo = TempRepo::new();
    repo.beads_jsonl(&[
        ("foo-aaa", "Known prefix work", "open"),
        ("foo-bar-abc1", "Known export id", "open"),
    ]);
    repo.whisper_branch("main", "see foo-bar-abc1.md for details");
    assert_eq!(
        note_reference_candidates(&repo),
        Vec::<String>::new(),
        "a resolved id with a dot suffix must not become an unresolved candidate"
    );
}

/// Over-suppression guard: a dot-suffixed reference to an ABSENT id with a
/// known prefix still yields exactly one candidate naming the whole token.
#[test]
fn dot_suffixed_unresolved_id_still_flagged() {
    let repo = note_fixture("see foo-bar-xyz1.md for background");
    let summaries = note_reference_candidates(&repo);
    assert_eq!(summaries.len(), 1, "{summaries:?}");
    assert!(summaries[0].contains("foo-bar-xyz1.md"), "{}", summaries[0]);
}

/// A real commit named as `<sha7>.json` resolves: no candidate. The joined
/// token must not fail the hex-shape probe for its commit part.
#[test]
fn dot_suffixed_real_commit_resolves() {
    let repo = TempRepo::new();
    repo.beads_jsonl(&[("foo-aaa", "Known prefix work", "open")]);
    repo.write("src/landed.rs", "// landed\n");
    repo.commit_at("2026-11-15T00:00:00Z", "landed work");
    let sha = repo.git(&["rev-parse", "--short=7", "HEAD"]);
    repo.whisper_branch("main", &format!("Landed as {sha}.json."));
    assert_eq!(
        note_reference_candidates(&repo),
        Vec::<String>::new(),
        "a real commit named with a .json suffix must resolve"
    );
}

/// A `.json`-suffixed commit-shaped token whose commit head does not exist is
/// still probed and yields exactly one candidate naming the whole token.
#[test]
fn dot_suffixed_unresolved_commit_still_flagged() {
    let repo = note_fixture("see abc1234.json for the export");
    let summaries = note_reference_candidates(&repo);
    assert_eq!(summaries.len(), 1, "{summaries:?}");
    assert!(summaries[0].contains("abc1234.json"), "{}", summaries[0]);
}

/// A glued config path token matches nothing: no candidate.
#[test]
fn config_path_note_reference_yields_no_candidates() {
    let repo = note_fixture("Check .beads/issues.jsonl for the export.");
    assert_eq!(
        note_reference_candidates(&repo),
        Vec::<String>::new(),
        "a config path must not become a candidate"
    );
}

/// Harvest's orphan-commit view of one fixture: summaries of candidates whose
/// kind is `orphan_commit`.
fn orphan_candidate_summaries(repo: &TempRepo) -> Vec<String> {
    let context = ReadContext {
        repo_root: repo.root().to_path_buf(),
        as_of: Some(
            chrono::NaiveDate::from_ymd_opt(2026, 11, 18).expect("valid fixture evaluation date"),
        ),
        branch: Some("main".to_string()),
    };
    let inputs = collect_with_home(&context, None).expect("collect fixture inputs");
    let harvest = podras::harvest::assemble(repo.root(), &inputs);
    harvest
        .candidates
        .iter()
        .filter(|candidate| candidate.kind.as_str() == "orphan_commit")
        .map(|candidate| candidate.summary.clone())
        .collect()
}

/// Fixture with one open bead and one in-window commit: `subject`, optionally
/// carrying a commit body. The seed commit sits outside the harvest window.
fn orphan_fixture(subject: &str, body: Option<&str>) -> TempRepo {
    let repo = TempRepo::new();
    repo.beads_jsonl(&[("podras-abc", "Harvest visibility", "open")]);
    repo.commit_at("2026-11-01T00:00:00Z", "podras-abc seed tracker");
    repo.write("src/orphan.rs", "// no tracker id names this file\n");
    repo.git_at("2026-11-15T00:00:00Z", &["add", "-A"]);
    match body {
        Some(body) => repo.git_at(
            "2026-11-15T00:00:00Z",
            &["commit", "-m", subject, "-m", body],
        ),
        None => repo.git_at("2026-11-15T00:00:00Z", &["commit", "-m", subject]),
    };
    repo
}

/// A commit whose subject is inert but whose BODY names an open bead id is
/// linked work, not an orphan: the body scan is part of the filter.
#[test]
fn body_naming_tracker_not_orphan() {
    let repo = orphan_fixture("add orphan module", Some("Tracked as podras-abc."));
    assert!(
        orphan_candidate_summaries(&repo).is_empty(),
        "a body naming an open bead id suppresses the orphan candidate"
    );
}

/// A commit whose subject and body name no tracker id and touch no open path
/// is still exactly one orphan candidate.
#[test]
fn inert_commit_still_flagged() {
    let repo = orphan_fixture("add orphan module", Some("Purely mechanical."));
    let summaries = orphan_candidate_summaries(&repo);
    assert_eq!(summaries.len(), 1, "{summaries:?}");
    assert!(
        summaries[0].contains("add orphan module"),
        "{}",
        summaries[0]
    );
}

/// A commit whose body names an open work-item path token is linked work: the
/// path scan is symmetric over subject and body.
#[test]
fn body_naming_open_path_not_orphan() {
    let repo = TempRepo::new();
    repo.beads_jsonl(&[("podras-abc", "src/body_link.rs follow-up", "open")]);
    repo.commit_at("2026-11-01T00:00:00Z", "podras-abc seed tracker");
    repo.write("src/body_link.rs", "// linked work\n");
    repo.git_at("2026-11-15T00:00:00Z", &["add", "-A"]);
    repo.git_at(
        "2026-11-15T00:00:00Z",
        &[
            "commit",
            "-m",
            "add helper",
            "-m",
            "Implements src/body_link.rs.",
        ],
    );
    assert!(
        orphan_candidate_summaries(&repo).is_empty(),
        "a body naming an open work path suppresses the orphan candidate"
    );
}

/// Summaries of the `unlinked_spec_change` candidates of an assembler run.
fn spec_candidate_summaries(repo: &TempRepo) -> Vec<String> {
    let context = ReadContext {
        repo_root: repo.root().to_path_buf(),
        as_of: Some(
            chrono::NaiveDate::from_ymd_opt(2026, 11, 18).expect("valid fixture evaluation date"),
        ),
        branch: Some("main".to_string()),
    };
    let inputs = collect_with_home(&context, None).expect("collect fixture inputs");
    podras::harvest::assemble(repo.root(), &inputs)
        .candidates
        .iter()
        .filter(|candidate| candidate.kind.as_str() == "unlinked_spec_change")
        .map(|candidate| candidate.summary.clone())
        .collect()
}

/// Fixture with one open bead and one in-window commit touching the change
/// directory, `body` optionally appended to the subject as a commit body.
fn spec_fixture(change: &str, body: Option<&str>) -> TempRepo {
    let repo = TempRepo::new();
    repo.beads_jsonl(&[("podras-abc", "Harvest visibility", "open")]);
    repo.commit_at("2026-11-01T00:00:00Z", "podras-abc seed tracker");
    repo.spec_change(change, "# Unlinked change\n");
    repo.set_mtime(
        &format!("openspec/changes/{change}/proposal.md"),
        "2026-11-15T00:00:00Z",
    );
    repo.git_at("2026-11-15T00:00:00Z", &["add", "-A"]);
    match body {
        Some(body) => repo.git_at(
            "2026-11-15T00:00:00Z",
            &["commit", "-m", "draft spec change", "-m", body],
        ),
        None => repo.git_at(
            "2026-11-15T00:00:00Z",
            &["commit", "-m", "draft spec change"],
        ),
    };
    repo
}

/// A change whose id and title name no tracker id but whose newest
/// change-directory commit names one in its BODY is linked, not unlinked.
#[test]
fn body_naming_tracker_not_unlinked_spec() {
    let repo = spec_fixture("no-bead-change", Some("Tracked as podras-abc."));
    assert!(
        spec_candidate_summaries(&repo).is_empty(),
        "a change-dir commit body naming an open bead id suppresses the unlinked spec candidate"
    );
}

/// A change whose id, title, and change-dir commit body name no tracker id is
/// still exactly one unlinked_spec_change candidate naming the change id.
#[test]
fn inert_spec_change_still_flagged() {
    let repo = spec_fixture("no-bead-change", Some("Purely mechanical."));
    let summaries = spec_candidate_summaries(&repo);
    assert_eq!(summaries.len(), 1, "{summaries:?}");
    assert!(summaries[0].contains("no-bead-change"), "{}", summaries[0]);
}

/// A change whose id itself names a tracker id is never flagged, body aside.
#[test]
fn spec_change_with_tracker_id_not_flagged() {
    let repo = spec_fixture("podras-xyz", None);
    assert!(
        spec_candidate_summaries(&repo).is_empty(),
        "a change id naming a tracker id suppresses the unlinked spec candidate"
    );
}

/// Fixture whose notes exist only under a temporary global whisper store.
fn repo_with_global_note_only() -> (TempRepo, tempfile::TempDir, ReadContext) {
    let repo = fixture();
    repo.git(&[
        "remote",
        "add",
        "origin",
        "git@example.invalid:org/repo.git",
    ]);
    fs::remove_file(repo.root().join(".whisper/branches/main/notes.md"))
        .expect("the fixture note is removed so only the global store remains");
    let home = tempfile::tempdir().expect("create temporary home");
    let notes = home
        .path()
        .join(".whisper/repos/example.invalid/org/repo/branches/main/notes.md");
    fs::create_dir_all(notes.parent().expect("note parent")).expect("create global note dir");
    fs::write(
        &notes,
        "- 2026-11-18T09:00:00Z [id:global] (#main) Format: 1\n  See podras-zzz for background.\n",
    )
    .expect("write global note");
    let context = ReadContext {
        repo_root: repo.root().to_path_buf(),
        as_of: Some(
            chrono::NaiveDate::from_ymd_opt(2026, 11, 18).expect("valid fixture evaluation date"),
        ),
        branch: Some("main".to_string()),
    };
    (repo, home, context)
}
