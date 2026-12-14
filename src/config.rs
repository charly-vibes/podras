//! Purpose: genesis config adoption for podras's human-owned config files.
//!
//! Responsibilities:
//! - implement `genesis::config::ConfigFile` for `.podras/curation.toml`
//!   and `.podras/roadmap.toml`;
//! - build the [`registry`] that exposes both files to genesis discovery
//!   and validation;
//! - assemble the read-only [`ConfigReport`] behind `podras config`.
//!
//! Rationale: config files stay human-owned: the adoption is read and
//! validate side only, and no adopted path ever writes a config file.
//! Implementing `ConfigFile` for the existing parsed types means the
//! registry can never disagree with the parsers the brief and lens
//! actually read.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use genesis::config::{ConfigFile, ConfigRegistry, ConfigStore, ConfigValidation};
use serde::Serialize;

use crate::curation::{CURATION_REL_PATH, CurationFile};
use crate::error::Result;
use crate::roadmap::file::{ROADMAP_REL_PATH, RoadmapFile};

/// Tool name under which the curation file registers with `ConfigRegistry`.
pub const CURATION_TOOL: &str = "podras";
/// Tool name under which the roadmap file registers with `ConfigRegistry`.
pub const ROADMAP_TOOL: &str = "podras-roadmap";
/// Repository-relative directory of the relocated podras state.
pub const STATE_DIR_REL: &str = ".ddl/podras";

/// Repository-relative legacy state directory, still honoured with a warning.
pub const LEGACY_STATE_DIR_REL: &str = ".podras";

/// Environment variable overriding the resolved state directory.
pub const STATE_DIR_ENV: &str = "PODRAS_DIR";

/// Tracks whether the legacy-location warning already fired this process.
static LEGACY_WARNING_EMITTED: AtomicBool = AtomicBool::new(false);

/// Resolve the podras state directory for a repository root.
///
/// Precedence: the `PODRAS_DIR` environment variable (an explicit override;
/// an empty value means unset, and a relative value resolves against `repo`),
/// then the relocated [`STATE_DIR_REL`] directory, then the legacy
/// [`LEGACY_STATE_DIR_REL`] directory. When neither directory exists the
/// legacy path is returned so scaffolding keeps writing where podras always
/// wrote; no warning fires because no legacy state was selected. Selecting
/// an existing legacy directory warns on stderr at most once per process,
/// keeping stdout JSON pure.
pub fn state_dir(repo: &Path) -> PathBuf {
    if let Some(dir) = env_override() {
        return repo.join(dir);
    }
    let relocated = repo.join(STATE_DIR_REL);
    if relocated.is_dir() {
        return relocated;
    }
    let legacy = repo.join(LEGACY_STATE_DIR_REL);
    if legacy.is_dir() {
        warn_legacy_selected();
    }
    legacy
}

/// The `PODRAS_DIR` override, when set to a non-empty value.
fn env_override() -> Option<PathBuf> {
    let raw = std::env::var_os(STATE_DIR_ENV)?;
    if raw.is_empty() {
        return None;
    }
    Some(PathBuf::from(raw))
}

/// Warn once per process that state lives in the legacy location.
fn warn_legacy_selected() {
    if !LEGACY_WARNING_EMITTED.swap(true, Ordering::SeqCst) {
        eprintln!(
            "warning: podras state found at legacy {LEGACY_STATE_DIR_REL}/; \
             the relocated location is {STATE_DIR_REL}/ (or set {STATE_DIR_ENV})"
        );
    }
}

/// Absolute path of `curation.toml` under the resolved state directory.
pub fn curation_path(repo: &Path) -> PathBuf {
    state_dir(repo).join("curation.toml")
}

/// Absolute path of `roadmap.toml` under the resolved state directory.
pub fn roadmap_path(repo: &Path) -> PathBuf {
    state_dir(repo).join("roadmap.toml")
}

/// Absolute path of `capabilities.toml` under the resolved state directory.
pub fn capabilities_path(repo: &Path) -> PathBuf {
    state_dir(repo).join("capabilities.toml")
}

/// Build the podras config registry: both human-owned files, read-only.
pub fn registry() -> ConfigRegistry {
    let mut registry = ConfigRegistry::new();
    registry.register::<CurationFile>(CURATION_TOOL, CURATION_REL_PATH);
    registry.register::<RoadmapFile>(ROADMAP_TOOL, ROADMAP_REL_PATH);
    registry
}

impl ConfigFile for CurationFile {
    fn path(repo_root: &Path) -> PathBuf {
        curation_path(repo_root)
    }
}

impl ConfigFile for RoadmapFile {
    fn path(repo_root: &Path) -> PathBuf {
        roadmap_path(repo_root)
    }
}

/// Serializable report of one discovered config file.
#[derive(Debug, Serialize)]
pub struct ConfigFileReport {
    /// Tool name the file is registered under.
    pub tool: String,
    /// Marker path relative to the repository root.
    pub marker: String,
    /// Whether the file exists.
    pub found: bool,
}

/// Serializable report of one config validation result.
///
/// `field` carries the tool name for read failures (the registry reports
/// those under the registered tool) and the offending field otherwise.
#[derive(Debug, Serialize)]
pub struct ConfigValidationReport {
    /// Field that failed validation, or the tool name for read failures.
    pub field: String,
    /// Human-readable description of the issue.
    pub message: String,
    /// Severity: `warning` or `error`.
    pub severity: String,
}

/// Serializable payload of `podras config`.
#[derive(Debug, Serialize)]
pub struct ConfigReport {
    /// Discovered config files, one per registered tool.
    pub files: Vec<ConfigFileReport>,
    /// Validation results across the discovered files.
    pub validations: Vec<ConfigValidationReport>,
}

/// Discover and validate podras's config files in the repository (read-only).
///
/// The `found` flag and the validations resolve through [`state_dir`], so the
/// report reflects wherever state actually lives; `marker` stays the
/// repository-relative display path.
pub fn inspect(repo: &Path) -> Result<ConfigReport> {
    let registry = registry();
    let store = ConfigStore::new(registry);

    let files = [
        (CURATION_TOOL, CURATION_REL_PATH, curation_path(repo)),
        (ROADMAP_TOOL, ROADMAP_REL_PATH, roadmap_path(repo)),
    ]
    .into_iter()
    .map(|(tool, marker, path)| ConfigFileReport {
        tool: tool.to_string(),
        marker: marker.to_string(),
        found: path.exists(),
    })
    .collect();

    let validations = store
        .validate_all(repo)
        .into_iter()
        .map(|validation: ConfigValidation| {
            let severity = match validation.severity {
                genesis::config::ValidationSeverity::Warning => "warning",
                genesis::config::ValidationSeverity::Error => "error",
            };
            ConfigValidationReport {
                field: validation.field,
                message: validation.message,
                severity: severity.to_string(),
            }
        })
        .collect();

    Ok(ConfigReport { files, validations })
}
