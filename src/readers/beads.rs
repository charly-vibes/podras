//! Purpose: read the beads issue tracker export.
//!
//! Responsibilities:
//! - parse `.beads/issues.jsonl` into open, blocked, and ready work items;
//! - count malformed lines into one warning while keeping the source present;
//! - report the observation time of the export.
//!
//! Rationale: beads owns issue lifecycle. The brief consumes it read-only and
//! never writes tracker state, keeping lifecycle authority in one tool. Partial
//! or corrupt exports degrade to warnings, never to an aborted brief.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;

use crate::brief::BeadsSummary;
use crate::model::{SourceName, SourceState, SourceStatus, Staleness, Warning, WorkItem};
use crate::readers::{ReadContext, SourceRead};

/// Repository-relative path of the beads export.
///
/// The store relocated to `.ddl/beads/` (fleet standard rollout, DDL-3jm9);
/// the relocated export is tracked, so it is authoritative when present.
/// The legacy `.beads/issues.jsonl` stays a fallback for unrelocated repos.
const RELOCATED_ISSUES_PATH: &str = ".ddl/beads/issues.jsonl";
const ISSUES_PATH: &str = ".beads/issues.jsonl";

/// Resolve the export path for a repository: the relocated, tracked export
/// wins when it exists; otherwise the legacy path (existing or not). Every
/// beads consumer resolves through this so a relocated repo and a fresh
/// checkout observe the same source.
pub fn resolve_issues_path(repo: &Path) -> PathBuf {
    let relocated = repo.join(RELOCATED_ISSUES_PATH);
    if relocated.exists() {
        relocated
    } else {
        repo.join(ISSUES_PATH)
    }
}

/// Display name of the export path a repository actually resolves to.
fn issues_path_label(repo: &Path) -> &'static str {
    if repo.join(RELOCATED_ISSUES_PATH).exists() {
        RELOCATED_ISSUES_PATH
    } else {
        ISSUES_PATH
    }
}

/// One JSONL row; only fields the brief consumes are decoded.
#[derive(Debug, Deserialize)]
struct RawIssue {
    #[serde(rename = "_type", default)]
    kind: Option<String>,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    priority: Option<u8>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
    #[serde(default)]
    dependencies: Vec<RawDependency>,
    /// Labels attached to the issue; matched as whole tokens by no-gos.
    #[serde(default)]
    labels: Vec<String>,
    /// Recorded for the brief contract; `WorkItem` exposes no file list yet.
    #[serde(rename = "metadata", default)]
    _metadata: Option<RawMetadata>,
}

/// One dependency edge as exported by beads.
#[derive(Debug, Deserialize)]
struct RawDependency {
    #[serde(default)]
    depends_on_id: Option<String>,
    #[serde(rename = "type", default)]
    kind: Option<String>,
}

/// Optional issue metadata.
#[derive(Debug, Deserialize)]
struct RawMetadata {
    /// File list; `bd export` sometimes stringifies the array into a JSON
    /// string, so both shapes decode to the same list of strings.
    #[serde(rename = "files", default, deserialize_with = "decode_files")]
    _files: Option<Vec<String>>,
}

/// Decode `metadata.files`, accepting a real array or a stringified one.
///
/// `bd export` can write the file list as a JSON-encoded string such as
/// `"[\"docs/\",\".kaya/\"]"`. Any shape that does not yield an array of
/// strings degrades to `None`: the brief never reads the file list, so a
/// malformed value must not drop the whole row.
fn decode_files<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    let value = match value {
        serde_json::Value::String(inner) => {
            serde_json::from_str::<serde_json::Value>(&inner).unwrap_or(serde_json::Value::Null)
        }
        other => other,
    };
    let files = value.as_array().map(|items| {
        items
            .iter()
            .filter_map(serde_json::Value::as_str)
            .map(str::to_string)
            .collect()
    });
    Ok(files)
}

/// One tracker record as the roadmap lens consumes it.
///
/// The brief's `WorkItem` views are shaped for queues; the roadmap asks a
/// different question of the same export — is this bet's epic still open and
/// moving — so the record keeps status, labels, and update time verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueRecord {
    /// Issue identifier.
    pub id: String,
    /// Issue title, empty when the row omitted it.
    pub title: String,
    /// Tracker status as reported, empty when the row omitted it.
    pub status: String,
    /// Labels attached to the issue.
    pub labels: Vec<String>,
    /// Last update timestamp, when the row reported a parseable one.
    pub updated_at: Option<DateTime<Utc>>,
    /// True unless the status is `closed` or `done`.
    pub open: bool,
}

/// Read every decodable issue row as a lifecycle record, best effort.
///
/// Absence and unreadability both yield an empty list: the roadmap lens treats
/// "no tracker evidence" as "cannot judge the epic" and stays silent instead of
/// degrading the whole lens to an error. Malformed rows are skipped exactly as
/// [`read`] skips them.
pub fn read_records(repo: &Path) -> Vec<IssueRecord> {
    let Ok(text) = fs::read_to_string(resolve_issues_path(repo)) else {
        return Vec::new();
    };
    parse_issues(&text)
        .0
        .into_iter()
        .map(|issue| {
            let open = is_open(issue.status.as_deref());
            IssueRecord {
                id: issue.id.unwrap_or_default(),
                title: issue.title.unwrap_or_default(),
                status: issue.status.unwrap_or_default(),
                labels: issue.labels,
                updated_at: parse_instant(issue.updated_at.as_deref()),
                open,
            }
        })
        .collect()
}

/// Read the beads export for the repository.
///
/// `evaluation_date` is the run's single evaluation date, used for item ages.
/// A missing export is reported as `missing` with a `beads_missing` warning;
/// unparseable rows are skipped and counted into one `beads_parse_error`
/// warning while the source stays `present`.
pub fn read(context: &ReadContext, evaluation_date: NaiveDate) -> SourceRead<BeadsSummary> {
    let path = resolve_issues_path(&context.repo_root);
    let text = match load_export(&path, &context.repo_root) {
        Ok(text) => text,
        Err(reading) => return *reading,
    };

    let (issues, skipped) = parse_issues(&text);
    let classified = classify(&issues, evaluation_date);
    // An empty or timestamp-free export still has an observation instant: the
    // export file's own mtime is the evidence of when beads last wrote it.
    let observed_at = classified.observed_at.or_else(|| modified_at(&path));
    let (detail, warnings) = parse_warnings(skipped);

    SourceRead {
        data: Some(BeadsSummary {
            open: classified.open,
            blocked: classified.blocked,
            ready: classified.ready,
            observed_at,
        }),
        status: SourceStatus {
            name: SourceName::Beads,
            status: SourceState::Present,
            observed_at,
            staleness: Staleness::Unknown,
            detail,
        },
        warnings,
    }
}

/// Open issues after one classification pass, plus the newest update seen.
struct Classified {
    open: Vec<WorkItem>,
    ready: Vec<WorkItem>,
    blocked: Vec<WorkItem>,
    observed_at: Option<DateTime<Utc>>,
}

/// Load the export, mapping absence to `missing` and other IO errors to `unreadable`.
fn load_export(
    path: &Path,
    repo_root: &Path,
) -> std::result::Result<String, Box<SourceRead<BeadsSummary>>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Err(Box::new(missing(issues_path_label(repo_root))))
        }
        Err(error) => Err(Box::new(unreadable(&error))),
    }
}

/// Export file mtime, used when no row carries a parseable update time.
fn modified_at(path: &Path) -> Option<DateTime<Utc>> {
    fs::metadata(path)
        .ok()?
        .modified()
        .ok()
        .map(DateTime::<Utc>::from)
}

/// Report an export that exists but could not be read.
fn unreadable(error: &std::io::Error) -> SourceRead<BeadsSummary> {
    SourceRead {
        data: None,
        status: SourceStatus {
            name: SourceName::Beads,
            status: SourceState::Unreadable,
            observed_at: None,
            staleness: Staleness::Unknown,
            detail: Some(format!("{ISSUES_PATH}: {error}")),
        },
        warnings: vec![Warning {
            source: SourceName::Beads,
            code: "beads_unreadable".to_string(),
            detail: format!("could not read {ISSUES_PATH}: {error}"),
        }],
    }
}

/// Split open issues into open/ready/blocked views, tracking the newest update.
fn classify(issues: &[RawIssue], evaluation_date: NaiveDate) -> Classified {
    let statuses = statuses(issues);
    let mut classified = Classified {
        open: Vec::new(),
        ready: Vec::new(),
        blocked: Vec::new(),
        observed_at: None,
    };

    for issue in issues {
        let Some(id) = issue.id.as_deref() else {
            continue;
        };
        if let Some(updated_at) = parse_instant(issue.updated_at.as_deref()) {
            classified.observed_at = Some(
                classified
                    .observed_at
                    .map_or(updated_at, |newest| newest.max(updated_at)),
            );
        }
        if !is_open(issue.status.as_deref()) {
            continue;
        }

        let item = work_item(issue, id, evaluation_date, blocked_by(issue, &statuses));
        if !item.blocked_by.is_empty() {
            classified.blocked.push(item.clone());
        } else if is_claimable(issue.status.as_deref()) {
            classified.ready.push(item.clone());
        }
        classified.open.push(item);
    }

    classified
}

/// Open/closed state per issue id, used to decide which blockers count.
fn statuses(issues: &[RawIssue]) -> BTreeMap<&str, bool> {
    issues
        .iter()
        .filter_map(|issue| {
            let id = issue.id.as_deref()?;
            Some((id, is_open(issue.status.as_deref())))
        })
        .collect()
}

/// Blocking dependency ids that still refer to open issues.
fn blocked_by(issue: &RawIssue, statuses: &BTreeMap<&str, bool>) -> Vec<String> {
    issue
        .dependencies
        .iter()
        .filter(|dependency| dependency.kind.as_deref() == Some("blocks"))
        .filter_map(|dependency| dependency.depends_on_id.as_deref())
        .filter(|blocker| statuses.get(blocker).copied().unwrap_or(false))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(str::to_string)
        .collect()
}

/// The parse warning and its status detail for malformed lines.
fn parse_warnings(skipped: usize) -> (Option<String>, Vec<Warning>) {
    if skipped == 0 {
        return (None, Vec::new());
    }
    let detail = format!("{skipped} malformed line(s) skipped in {ISSUES_PATH}");
    let warnings = vec![Warning {
        source: SourceName::Beads,
        code: "beads_parse_error".to_string(),
        detail: detail.clone(),
    }];
    (Some(detail), warnings)
}

/// Read every decodable issue row, counting rows that cannot be decoded.
fn parse_issues(text: &str) -> (Vec<RawIssue>, usize) {
    let mut issues = Vec::new();
    let mut skipped = 0;

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(raw) = serde_json::from_str::<RawIssue>(line) else {
            skipped += 1;
            continue;
        };
        if raw.kind.as_deref() != Some("issue") {
            continue;
        }
        match raw.id.as_deref() {
            Some(id) if !id.trim().is_empty() => issues.push(raw),
            _ => skipped += 1,
        }
    }

    (issues, skipped)
}

/// Build the brief's view of one open issue.
fn work_item(
    issue: &RawIssue,
    id: &str,
    evaluation_date: NaiveDate,
    blocked_by: Vec<String>,
) -> WorkItem {
    WorkItem {
        id: id.to_string(),
        title: issue.title.clone(),
        status: issue.status.clone(),
        priority: issue.priority,
        blocked_by,
        age_days: age_days(issue.created_at.as_deref(), evaluation_date),
        reason: None,
        confirmed_at: None,
    }
}

/// Closed statuses remove an issue from open/ready/blocked.
fn is_open(status: Option<&str>) -> bool {
    !matches!(status, Some("closed" | "done"))
}

/// Only an issue whose status is exactly `open` is claimable work.
///
/// `bd ready` excludes in-progress, blocked, deferred, hooked, and status-less
/// rows even though they remain open issues for the tracker views.
fn is_claimable(status: Option<&str>) -> bool {
    status == Some("open")
}

/// Whole days between creation and the evaluation date, never negative.
fn age_days(created_at: Option<&str>, evaluation_date: NaiveDate) -> Option<u32> {
    let created_at = parse_instant(created_at)?;
    let days = (evaluation_date - created_at.date_naive()).num_days();
    Some(days.max(0) as u32)
}

/// Parse an RFC 3339 timestamp into UTC.
fn parse_instant(raw: Option<&str>) -> Option<DateTime<Utc>> {
    raw.and_then(|raw| DateTime::parse_from_rfc3339(raw.trim()).ok())
        .map(|instant| instant.with_timezone(&Utc))
}

/// Report an absent export: no data, missing status, one stable warning.
fn missing(path_label: &str) -> SourceRead<BeadsSummary> {
    SourceRead {
        data: None,
        status: SourceStatus {
            name: SourceName::Beads,
            status: SourceState::Missing,
            observed_at: None,
            staleness: Staleness::Unknown,
            detail: Some(format!("{path_label} does not exist")),
        },
        warnings: vec![Warning {
            source: SourceName::Beads,
            code: "beads_missing".to_string(),
            detail: format!("missing {path_label}"),
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_and_done_are_not_open() {
        assert!(!is_open(Some("closed")));
        assert!(!is_open(Some("done")));
        assert!(is_open(Some("open")));
        assert!(is_open(None));
    }

    #[test]
    fn only_open_status_is_claimable() {
        assert!(is_claimable(Some("open")));
        for status in [
            "in_progress",
            "blocked",
            "deferred",
            "hooked",
            "closed",
            "done",
        ] {
            assert!(!is_claimable(Some(status)), "{status} is not claimable");
        }
        assert!(!is_claimable(None));
    }

    #[test]
    fn age_floors_and_clamps() {
        let evaluation = NaiveDate::from_ymd_opt(2026, 11, 18).expect("valid date");
        assert_eq!(age_days(Some("2026-11-10T23:59:59Z"), evaluation), Some(8));
        assert_eq!(age_days(Some("2026-11-20T00:00:00Z"), evaluation), Some(0));
        assert_eq!(age_days(Some("not a date"), evaluation), None);
        assert_eq!(age_days(None, evaluation), None);
    }
}
