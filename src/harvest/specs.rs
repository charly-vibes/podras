//! Purpose: derive unlinked OpenSpec change candidates.
//!
//! Responsibilities:
//! - select active changes inside the candidate window;
//! - drop changes whose id, title, or change-directory commit body names a
//!   tracker id;
//! - attach the newest commit touching the change's directory as evidence.
//!
//! Rationale: a young spec change with no tracker link is work in flight that
//! nothing can report on. The id and title naming no tracker id is not proof
//! on its own: the newest commit touching the change directory may link it in
//! its body, and such a change is not a candidate. A change whose directory
//! has no commit is dropped rather than emitted without resolvable
//! provenance.

use std::path::Path;

use super::detectors::Vocabulary;
use super::git::{commit_body_touching, commit_touching};
use super::{Candidate, CandidateKind, Evidence, EvidenceKind};
use crate::brief::BriefInputs;
use crate::health::links::SIGNAL_HORIZON_DAYS;
use crate::model::WorkItem;

/// Repository-relative prefix for active spec changes.
const SPECS_CHANGES_DIR: &str = "openspec/changes";

/// Window spec changes whose id or title links no tracker id.
pub(super) fn unlinked_spec_candidates(
    repo: &Path,
    inputs: &BriefInputs,
    vocabulary: &Vocabulary,
) -> Vec<Candidate> {
    let Some(specs) = &inputs.specs else {
        return Vec::new();
    };
    specs
        .changes
        .iter()
        .filter(|item| is_active_change(item))
        .filter(|item| !links_tracker(item, vocabulary))
        .filter_map(|item| unlinked_candidate(repo, item, vocabulary))
        .collect()
}

/// A declared change whose newest edit is inside the candidate window.
fn is_active_change(item: &WorkItem) -> bool {
    item.status.as_deref() == Some("change")
        && item
            .age_days
            .is_some_and(|days| days <= SIGNAL_HORIZON_DAYS as u32)
}

/// True when the change id or title names a known tracker id.
fn links_tracker(item: &WorkItem, vocabulary: &Vocabulary) -> bool {
    vocabulary.names_tracker(&item.id)
        || item
            .title
            .as_deref()
            .is_some_and(|title| vocabulary.names_tracker(title))
}

/// One candidate proven by the newest commit touching the change directory.
fn unlinked_candidate(repo: &Path, item: &WorkItem, vocabulary: &Vocabulary) -> Option<Candidate> {
    let path = format!("{SPECS_CHANGES_DIR}/{}", item.id);
    let sha = commit_touching(repo, &path)?;
    // The newest commit touching the change directory may name a tracker in
    // its body even though the change id and title do not: that is a linked
    // change, not work in flight. A body fetch failure degrades to unlinked.
    if commit_body_touching(repo, &path).is_some_and(|body| vocabulary.names_tracker(&body)) {
        return None;
    }
    Some(Candidate {
        kind: CandidateKind::UnlinkedSpecChange,
        summary: format!("openspec change `{}` links no tracker id", item.id),
        evidence: vec![Evidence {
            kind: EvidenceKind::Git,
            reference: sha,
        }],
    })
}
