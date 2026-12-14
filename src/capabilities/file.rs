//! Purpose: model the optional curated `.podras/capabilities.toml` file.
//!
//! Responsibilities:
//! - declare the `last_reviewed` field and `[[capabilities]]` entries as
//!   closed serde structs with the closed `experimental|stable|deprecated`
//!   status enum;
//! - load the file, treating absence as legal (`None`) and distinct from an
//!   empty-but-present file;
//! - aggregate every semantic violation into one `capabilities_invalid`
//!   domain error; TOML syntax errors, unknown keys, and unreadable files
//!   are `capabilities_parse_error`.
//!
//! Rationale: the curated file is a human decision record, so its shape
//! belongs in one place, mirroring `crate::roadmap::file`; humans are the
//! only writers, so this module never saves. The status is stored as a raw
//! string so an off-enum value is a validation violation, not a serde parse
//! error that would hide the other problems in the file.

use std::collections::BTreeSet;
use std::path::Path;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Repository-relative curated capabilities path.
pub const CAPABILITIES_REL_PATH: &str = ".podras/capabilities.toml";

/// Parsed `.podras/capabilities.toml`.
///
/// A present file with zero `[[capabilities]]` entries is a present — not
/// absent — lens, so absence and emptiness stay distinct.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CapabilitiesFile {
    /// Human-edited date string, kept verbatim.
    pub last_reviewed: Option<String>,
    /// Curated capability lifecycle records.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<CuratedCapability>,
}

/// One `[[capabilities]]` entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CuratedCapability {
    /// Capability slug, `^[a-z0-9][a-z0-9-]*$`.
    pub id: String,
    /// Raw status string, validated against the closed enum below.
    pub status: String,
    /// Who owns the lifecycle decision.
    pub owner: Option<String>,
    /// When the current status took effect, kept verbatim.
    pub since: Option<String>,
    /// Replacing capability, for deprecated entries.
    pub superseded_by: Option<String>,
}

/// Closed lifecycle enum, exposed for consumers after validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStatus {
    /// Under trial; may be promoted or dropped.
    Experimental,
    /// A committed surface others may rely on.
    Stable,
    /// Scheduled for removal, with `superseded_by` naming the successor.
    Deprecated,
}

impl FromStr for CapabilityStatus {
    type Err = String;

    fn from_str(raw: &str) -> std::result::Result<Self, Self::Err> {
        match raw {
            "experimental" => Ok(Self::Experimental),
            "stable" => Ok(Self::Stable),
            "deprecated" => Ok(Self::Deprecated),
            _ => Err(format!(
                "unknown status `{raw}` (expected experimental|stable|deprecated)"
            )),
        }
    }
}

/// Load the curated capabilities file, returning `None` when absent.
///
/// Absence is legal and is not this layer's error. A malformed file — TOML
/// syntax, an unknown key, or a file that cannot be read as UTF-8 — is
/// `capabilities_parse_error`; a well-formed file violating a semantic rule
/// is `capabilities_invalid` with every violation joined by `"; "`.
pub fn load(repo: &Path) -> Result<Option<CapabilitiesFile>> {
    let path = crate::config::capabilities_path(repo);
    let raw = match std::fs::read_to_string(&path) {
        Ok(raw) => raw,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(Error::Domain {
                code: "capabilities_parse_error",
                message: format!("{CAPABILITIES_REL_PATH}: {error}"),
                suggestion: Some(
                    "make .podras/capabilities.toml a readable UTF-8 file, or delete it when the \
                     project has no curated capabilities"
                        .to_string(),
                ),
            });
        }
    };
    let file: CapabilitiesFile = toml::from_str(&raw).map_err(|error| Error::Domain {
        code: "capabilities_parse_error",
        message: format!("{CAPABILITIES_REL_PATH}: {error}"),
        suggestion: Some(
            "fix the TOML, or delete .podras/capabilities.toml when the project has no curated \
             capabilities"
                .to_string(),
        ),
    })?;
    validate(&file).map_err(|message| Error::Domain {
        code: "capabilities_invalid",
        message: format!("{CAPABILITIES_REL_PATH}: {message}"),
        suggestion: Some(
            "fix the listed entries; ids are slugs and status is one of \
             experimental|stable|deprecated"
                .to_string(),
        ),
    })?;
    Ok(Some(file))
}

/// Check every semantic rule, returning one message per violation.
///
/// The messages are aggregated by [`validate`] so a human sees every problem
/// at once; the order is entries in file order, one message per violated rule.
pub fn violations(file: &CapabilitiesFile) -> Vec<String> {
    let mut violations = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, capability) in file.capabilities.iter().enumerate() {
        let at = |what: String| format!("capabilities[{index}] (`{}`): {what}", capability.id);

        if !is_slug(&capability.id) {
            violations.push(at(format!(
                "id `{}` is not a slug (lowercase letters, digits, and `-`, starting with a \
                 letter or digit)",
                capability.id
            )));
        }
        if !seen.insert(capability.id.as_str()) {
            violations.push(at(format!("duplicate id `{}`", capability.id)));
        }
        if CapabilityStatus::from_str(&capability.status).is_err() {
            violations.push(at(format!(
                "status `{}` is not one of experimental|stable|deprecated",
                capability.status
            )));
        }
    }
    violations
}

/// Validate a capabilities file, joining every violation into one message.
pub fn validate(file: &CapabilitiesFile) -> std::result::Result<(), String> {
    let violations = violations(file);
    if violations.is_empty() {
        return Ok(());
    }
    Err(violations.join("; "))
}

/// True when `id` matches `^[a-z0-9][a-z0-9-]*$`.
fn is_slug(id: &str) -> bool {
    let mut characters = id.chars();
    let starts_well = characters
        .next()
        .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit());
    starts_well
        && characters.all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
}
