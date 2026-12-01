//! Purpose: derive orphan-commit candidates and run bounded git queries.
//!
//! Responsibilities:
//! - select window commits that name no tracker id and touch no open path;
//! - attach the full commit sha as evidence;
//! - wrap the read-only git calls (`log`, `rev-parse`) shared by detectors.
//!
//! Rationale: a commit nobody can link to work is a real mismatch, but only in
//! the same fourteen-day window the health signals use. Arguments are passed
//! directly, never through a shell, so subject and body text are inert.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use super::detectors::{Vocabulary, evaluation_date, within_window};
use super::{Candidate, CandidateKind, Evidence, EvidenceKind};
use crate::brief::BriefInputs;
use crate::model::RecentEvent;

/// Separator between a sha and its body inside one `%H%x1f%B` record.
const SHA_BODY_SEP: char = '\x1f';
/// Separator between commit records in one `log --format` output.
const RECORD_SEP: char = '\x1e';

/// Window commits that name no tracker id and touch no open work path.
///
/// The scan is symmetric over subject and commit body: either naming an open
/// tracker id or work path means the commit is linked, not orphaned.
pub(super) fn orphan_commit_candidates(
    repo: &Path,
    inputs: &BriefInputs,
    vocabulary: &Vocabulary,
) -> Vec<Candidate> {
    let Some(git) = &inputs.git else {
        return Vec::new();
    };
    let evaluation = evaluation_date(inputs);
    let window: Vec<&RecentEvent> = git
        .recent
        .iter()
        .filter(|event| within_window(event.committed_at.date_naive(), evaluation))
        .collect();
    let shas: Vec<&str> = window.iter().map(|event| event.sha.as_str()).collect();
    let bodies = window_bodies(repo, &shas);
    window
        .into_iter()
        .filter(|event| {
            let body = bodies
                .get(event.sha.as_str())
                .map(String::as_str)
                .unwrap_or_default();
            !vocabulary.names_tracker(&event.subject)
                && !vocabulary.names_tracker(body)
                && !vocabulary.touches_path(&event.subject)
                && !vocabulary.touches_path(body)
        })
        .map(orphan_candidate)
        .collect()
}

/// Bodies of `shas`, one bounded query, keyed by full sha.
///
/// Bodies are best-effort: any git failure yields an empty map, the same
/// degrade-quietly posture as the rest of the module. Records are split on
/// [`RECORD_SEP`], each carrying `sha` then the full body.
pub(super) fn window_bodies(repo: &Path, shas: &[&str]) -> BTreeMap<String, String> {
    if shas.is_empty() {
        return BTreeMap::new();
    }
    let format = format!("--format=%H{SHA_BODY_SEP}%B{RECORD_SEP}");
    let mut args: Vec<&str> = vec!["log", "--no-walk", &format];
    args.extend(shas.iter().copied());
    let Some(output) = run_git(repo, &args) else {
        return BTreeMap::new();
    };
    output
        .split(RECORD_SEP)
        .filter_map(|record| record.split_once(SHA_BODY_SEP))
        .map(|(sha, body)| (sha.trim().to_string(), body.trim().to_string()))
        .collect()
}

/// One orphan-commit candidate carrying the full sha.
fn orphan_candidate(event: &RecentEvent) -> Candidate {
    Candidate {
        kind: CandidateKind::OrphanCommit,
        summary: format!(
            "commit {} `{}` names no tracker id",
            short_sha(&event.sha),
            event.subject
        ),
        evidence: vec![Evidence {
            kind: EvidenceKind::Git,
            reference: event.sha.clone(),
        }],
    }
}

fn short_sha(sha: &str) -> &str {
    &sha[..sha.len().min(7)]
}

/// The newest commit touching `path`, read-only and bounded to one query.
pub(super) fn commit_touching(repo: &Path, path: &str) -> Option<String> {
    run_git(repo, &["log", "-1", "--format=%H", "--", path]).filter(|sha| !sha.is_empty())
}

/// Body of the newest commit touching `path`, read-only and bounded to one query.
///
/// A trimmed empty body or any git failure yields `None`, so callers degrade to
/// the no-link reading rather than inventing one.
pub(super) fn commit_body_touching(repo: &Path, path: &str) -> Option<String> {
    run_git(repo, &["log", "-1", "--format=%B", "--", path]).filter(|body| !body.is_empty())
}

/// Whether `token` resolves to a commit object.
pub(super) fn commit_exists(repo: &Path, token: &str) -> bool {
    Command::new("git")
        .args([
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{token}^{{commit}}"),
        ])
        .current_dir(repo)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// Run git in the repository without a shell, returning trimmed stdout.
pub(super) fn run_git(repo: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
