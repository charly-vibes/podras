//! Purpose: render the capabilities lens into the genesis envelope, its JSON
//! Schema, and a standalone markdown narrative.
//!
//! Responsibilities:
//! - [`assemble`] reads the openspec evidence row, the derived inventory, and
//!   the curated file, joins them, and bounds the entry list at
//!   [`CAPABILITIES_BOUND`] with a declared truncation;
//! - [`envelope`], [`to_json`], and [`schema`] mirror the brief envelope
//!   path so on-demand and committed runs serialize identically;
//! - [`markdown`] renders the narrative lens from enums and constraints
//!   only: ids, counts, activity, lifecycle, in-flight lists, and warnings —
//!   never prose, advice, or a verdict.
//!
//! Rationale: the lens is a separate render path from the brief and roadmap
//! lenses (design decision 32). The curated file is the one source whose
//! breakage is a hard error here: unlike the readers, a human-owned decision
//! record that fails to load cannot be degraded into defaults without
//! silently discarding a human decision. Warnings are filtered after the
//! bound so no advisory names an entry the envelope no longer carries.

use std::path::Path;

use chrono::NaiveDate;
use genesis::envelope::{Envelope, EnvelopeKind};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::capabilities::warnings::CapabilitiesWarning;
use crate::model::{SourceStatus, Truncation};

/// Entry bound for the envelope (decision 32).
pub const CAPABILITIES_BOUND: usize = 25;

/// Envelope schema version string.
pub const SCHEMA_VERSION: &str = "capabilities.v1";

/// Committed narrative artifact name; written by the `--write` path.
pub const MARKDOWN_FILE: &str = "CAPABILITIES.md";

/// Committed envelope artifact name; written by the `--write` path.
pub const JSON_FILE: &str = "CAPABILITIES.json";

/// JSON Schema dialect emitted for the payload.
const JSON_SCHEMA_2020_12: &str = "https://json-schema.org/draft/2020-12/schema";

/// Truncation map key for the bounded capability entry list.
const BOUND_SECTION: &str = "capabilities";

/// The capabilities payload carried inside the genesis envelope wrapper.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CapabilitiesLens {
    /// Envelope schema identifier.
    pub schema_version: String,
    /// Evaluation clock pinning every date-sensitive decision.
    #[schemars(with = "String")]
    pub as_of: NaiveDate,
    /// The single evidence row for the openspec store.
    pub sources: Vec<SourceStatus>,
    /// Joined capability entries, sorted by id, bounded at
    /// [`CAPABILITIES_BOUND`].
    pub capabilities: Vec<crate::capabilities::warnings::CapabilityView>,
    /// Declared truncation of the entry list.
    pub truncation: Truncation,
    /// Advisories over the retained entries only; never naming a dropped id.
    pub warnings: Vec<CapabilitiesWarning>,
}

/// Assemble the bounded capabilities lens for the repository.
///
/// The evidence row is the openspec source row exactly as the brief path
/// reports it: an absent or unlistable store yields a `missing` row and an
/// empty entry list, never an error. Curated-file load failures are hard
/// domain errors (`capabilities_parse_error` / `capabilities_invalid`) —
/// this is the one command that fails on a broken curated file.
pub fn assemble(repo: &Path, as_of: NaiveDate) -> crate::error::Result<CapabilitiesLens> {
    let inventory = crate::capabilities::inventory::read(repo);
    let curated = crate::capabilities::file::load(repo)?;

    let context = crate::readers::ReadContext {
        repo_root: repo.to_path_buf(),
        as_of: Some(as_of),
        branch: None,
    };
    let evidence = crate::readers::specs::read(&context, as_of);

    let joined = crate::capabilities::warnings::join(&inventory, curated.as_ref(), as_of);

    // Bound the entries first, then keep only warnings whose subject survives:
    // orphan deltas, unknown curated ids, and the review warning name subjects
    // outside the entry list, so they pass through untouched.
    let total = joined.entries.len();
    let omitted = total.saturating_sub(CAPABILITIES_BOUND);
    let dropped: std::collections::HashSet<String> = joined
        .entries
        .iter()
        .skip(CAPABILITIES_BOUND)
        .map(|entry| entry.id.clone())
        .collect();
    let retained: Vec<_> = joined
        .entries
        .into_iter()
        .take(CAPABILITIES_BOUND)
        .collect();
    let warnings: Vec<_> = joined
        .warnings
        .into_iter()
        .filter(|warning| !dropped.contains(warning.subject.as_str()))
        .collect();

    let mut omitted_counts = std::collections::BTreeMap::new();
    if omitted > 0 {
        omitted_counts.insert(
            BOUND_SECTION.to_string(),
            u32::try_from(omitted).unwrap_or(u32::MAX),
        );
    }

    Ok(CapabilitiesLens {
        schema_version: SCHEMA_VERSION.to_string(),
        as_of,
        sources: vec![evidence.status],
        capabilities: retained,
        truncation: Truncation {
            applied: omitted > 0,
            omitted_counts,
        },
        warnings,
    })
}

/// Build the agent envelope for the capabilities lens.
///
/// The payload is the lens itself; the wrapper carries no warnings or hints,
/// because every warning is a typed field inside the lens.
pub fn envelope(lens: &CapabilitiesLens) -> crate::error::Result<Envelope<CapabilitiesLens>> {
    Ok(Envelope::success(
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_VERSION"),
        EnvelopeKind::Ok,
        lens.clone(),
        Vec::new(),
        Vec::new(),
    ))
}

/// Render the agent envelope as pretty JSON with a trailing newline.
pub fn to_json(lens: &CapabilitiesLens) -> crate::error::Result<String> {
    let wrapped = envelope(lens)?;
    let mut rendered = serde_json::to_string_pretty(&wrapped)?;
    rendered.push('\n');
    Ok(rendered)
}

/// Render the capabilities JSON Schema in the 2020-12 dialect, file-ready.
pub fn schema() -> crate::error::Result<String> {
    let mut schema = schemars::schema_for!(CapabilitiesLens);
    schema.ensure_object().insert(
        "$schema".to_string(),
        serde_json::Value::String(JSON_SCHEMA_2020_12.to_string()),
    );
    let mut rendered = serde_json::to_string_pretty(&schema)?;
    rendered.push('\n');
    Ok(rendered)
}

/// Render the capabilities lens as a standalone markdown narrative.
///
/// A pure function of the lens value: every line states an enum value or a
/// count, empty sections render their header with zero rows, and the only
/// wall-clock instant in any committed run is the genesis wrapper's
/// `generated_at`, never here.
pub fn markdown(lens: &CapabilitiesLens) -> String {
    let mut out = String::new();
    out.push_str("# Capabilities lens\n\n");
    out.push_str(&format!("- as of: {}\n", lens.as_of));
    let evidence = lens
        .sources
        .first()
        .map(|row| {
            format!(
                "openspec ({})",
                match row.status {
                    crate::model::SourceState::Present => "present",
                    crate::model::SourceState::Missing => "missing",
                    crate::model::SourceState::Unreadable => "unreadable",
                }
            )
        })
        .unwrap_or_else(|| "openspec (missing)".to_string());
    out.push_str(&format!("- evidence: {evidence}\n"));
    if lens.truncation.applied {
        let omitted = lens
            .truncation
            .omitted_counts
            .get(BOUND_SECTION)
            .copied()
            .unwrap_or_default();
        out.push_str(&format!(
            "- truncated: {omitted} capability entries omitted\n"
        ));
    }
    out.push('\n');

    out.push_str("## Capabilities\n");
    for entry in &lens.capabilities {
        let lifecycle = match entry.lifecycle_status {
            Some(crate::capabilities::file::CapabilityStatus::Experimental) => "experimental",
            Some(crate::capabilities::file::CapabilityStatus::Stable) => "stable",
            Some(crate::capabilities::file::CapabilityStatus::Deprecated) => "deprecated",
            None => "null",
        };
        out.push_str(&format!(
            "- {} (requirements: {}; activity: {}; lifecycle: {})\n",
            entry.id,
            entry.requirement_count,
            activity_label(entry.activity),
            lifecycle,
        ));
        if entry.in_flight_total == 0 {
            out.push_str("  - in-flight: none\n");
        } else {
            let shown = entry.in_flight.len();
            if shown < entry.in_flight_total {
                out.push_str(&format!(
                    "  - in-flight: {} ({shown} of {} shown)\n",
                    entry.in_flight.join(", "),
                    entry.in_flight_total,
                ));
            } else {
                out.push_str(&format!("  - in-flight: {}\n", entry.in_flight.join(", "),));
            }
        }
    }
    out.push('\n');

    out.push_str("## Warnings\n");
    for warning in &lens.warnings {
        out.push_str(&format!(
            "- {} — {} — {}\n",
            warning_code(warning.code),
            warning.subject,
            warning.detail,
        ));
    }
    out
}

/// The rendered activity vocabulary.
fn activity_label(activity: crate::capabilities::warnings::Activity) -> &'static str {
    match activity {
        crate::capabilities::warnings::Activity::InFlight => "in-flight",
        crate::capabilities::warnings::Activity::Quiescent => "quiescent",
    }
}

/// The rendered serde warning code.
fn warning_code(code: crate::capabilities::warnings::CapabilitiesWarningKind) -> &'static str {
    use crate::capabilities::warnings::CapabilitiesWarningKind::*;
    match code {
        DeprecatedCapabilityTouched => "deprecated_capability_touched",
        OrphanDelta => "orphan_delta",
        UnknownCuratedId => "unknown_curated_id",
        CapabilitiesReviewOverdue => "capabilities_review_overdue",
    }
}
