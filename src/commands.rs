//! Purpose: implement the CLI commands shared by the binary and tests.
//!
//! Responsibilities:
//! - own one function per subcommand, operating on a resolved repository root;
//! - wire the brief read path: context, collect, assemble, render, optional write;
//! - wire the roadmap lens read path and its separate render/write pair;
//! - emit the JSON Schema for the brief model.
//!
//! Rationale: keeping commands in the library lets integration tests and the
//! binary share exactly one dispatch layer; the binary only maps errors to
//! miette and exit codes.

use std::path::Path;
use std::process::Command;

use chrono::NaiveDate;
use genesis::guide::{OutputFormat, Verbosity};

use crate::error::{Error, Result};
use crate::model::Brief;
use crate::readers::{self, ReadContext};
use crate::roadmap::file::ROADMAP_REL_PATH;

/// Render the brief for the repository.
///
/// Degraded sources are values, not failures: every source (present, missing,
/// or unreadable) still produces a row and the command exits 0. The roadmap
/// lens degrades the same way: a malformed or unreadable `.podras/roadmap.toml`
/// omits the `roadmap` object, appends one curation warning naming the load
/// failure, and still exits 0. Only a write failure or an unusable render is a
/// hard error.
///
/// Output: the narrative by default, the envelope with `--json`; `--write`
/// commits both artifacts into `out_dir` (the repository root unless supplied)
/// and prints their names instead of the narrative, or the envelope when
/// `--json` is also set.
pub fn brief(
    repo: &Path,
    json: bool,
    write: bool,
    as_of: Option<NaiveDate>,
    out_dir: Option<&Path>,
) -> Result<()> {
    let inputs = readers::collect(&read_context(repo, as_of))?;
    let brief = assemble_with_roadmap(repo, &inputs);
    let reentry = inputs
        .whisper
        .as_ref()
        .and_then(|whisper| whisper.next_action.as_deref());
    emit_brief(repo, &brief, reentry, json, write, out_dir)
}

/// The stderr prefix every drift-gate diagnostic carries.
pub const BRIEF_DRIFT_PREFIX: &str = "brief-drift:";

/// Exit code of `podras brief --check` when every committed render matches.
pub const DRIFT_MATCH: u8 = 0;

/// Exit code of `podras brief --check` when an artifact drifted from a fresh
/// render; stderr names the divergent artifact.
pub const DRIFT_DETECTED: u8 = 1;

/// Exit code of `podras brief --check` on usage or dependency errors.
pub const DRIFT_USAGE: u8 = 2;

/// Verify committed renders against a fresh regeneration (`podras brief
/// --check`).
///
/// The drift gate: exit 0 when every committed render matches a regeneration
/// at its evaluation date, 1 when an artifact drifted (named on stderr), 2 on
/// usage or dependency errors. The evaluation date resolves per render:
/// explicit argument, then `PODRAS_DRIFT_AS_OF`, then the render's recorded
/// `as_of` (falling back to the date prefix of `generated_at` for renders
/// written before `as_of` was recorded). Volatile fields (wall-clock stamps,
/// the content hash, git recency) and clone-local provenance (curation mtime,
/// per-source observation stamps, absolute-path details) are normalized away,
/// so the gate compares content, never freshness or recency. The check never
/// writes the working tree: regeneration lands in a temporary directory that
/// is always removed, and stdout stays empty on success so gates compose in
/// hooks.
pub fn brief_check(repo: &Path, as_of_arg: Option<NaiveDate>) -> Result<u8> {
    let markdown = repo.join(crate::write::MARKDOWN_FILE);
    let json = repo.join(crate::write::JSON_FILE);
    let caps_markdown = repo.join(crate::capabilities::render::MARKDOWN_FILE);
    let caps_json = repo.join(crate::capabilities::render::JSON_FILE);

    if !markdown.exists() && !json.exists() && !caps_markdown.exists() && !caps_json.exists() {
        eprintln!(
            "{BRIEF_DRIFT_PREFIX} no committed renders ({}, {}); nothing to check",
            crate::write::MARKDOWN_FILE,
            crate::write::JSON_FILE
        );
        return Ok(DRIFT_MATCH);
    }
    if markdown.exists() != json.exists() {
        drift_usage(&format!(
            "incomplete committed renders: {} and {} must exist together",
            crate::write::MARKDOWN_FILE,
            crate::write::JSON_FILE
        ));
        return Ok(DRIFT_USAGE);
    }
    if caps_markdown.exists() != caps_json.exists() {
        drift_usage(&format!(
            "incomplete committed capabilities renders: {} and {} must exist together",
            crate::capabilities::render::MARKDOWN_FILE,
            crate::capabilities::render::JSON_FILE
        ));
        return Ok(DRIFT_USAGE);
    }

    let env_as_of = match std::env::var("PODRAS_DRIFT_AS_OF") {
        Err(_) => None,
        Ok(value) => match NaiveDate::parse_from_str(&value, "%Y-%m-%d") {
            Ok(date) => Some(date),
            Err(_) => {
                drift_usage(&format!(
                    "invalid evaluation date '{value}' (expected YYYY-MM-DD)"
                ));
                return Ok(DRIFT_USAGE);
            }
        },
    };

    let tmp = TempGate::new()?;
    if markdown.exists() {
        let code = gate_brief_pair(repo, tmp.path(), &markdown, &json, as_of_arg, env_as_of)?;
        if code != DRIFT_MATCH {
            return Ok(code);
        }
    }
    if caps_markdown.exists() {
        let code = gate_caps_pair(
            repo,
            tmp.path(),
            &caps_markdown,
            &caps_json,
            as_of_arg,
            env_as_of,
        )?;
        if code != DRIFT_MATCH {
            return Ok(code);
        }
    }
    Ok(DRIFT_MATCH)
}

/// Print one gate usage diagnostic on stderr.
fn drift_usage(message: &str) {
    eprintln!("{BRIEF_DRIFT_PREFIX} {message}");
}

/// The stderr prefix every freshness-gate diagnostic carries.
pub const BRIEF_FRESH_PREFIX: &str = "brief-fresh:";

/// Exit code of `podras brief --fresh` when every selected source is fresh.
pub const FRESH_PASS: u8 = 0;

/// Exit code of `podras brief --fresh` when a selected source is stale;
/// stderr names the source, its observation date, and the refresh hint.
pub const FRESH_STALE: u8 = 1;

/// Exit code of `podras brief --fresh` on usage errors or when a selected
/// source cannot be evaluated (unknown: no readable data).
pub const FRESH_USAGE: u8 = 2;

/// Judge source currency instead of rendering (`podras brief --fresh`).
///
/// The freshness gate: exit 0 when every selected source is fresh at the
/// evaluation date (`--as-of`, else the wall clock), 1 when one is stale,
/// 2 when a selected source cannot be evaluated (no readable data) or the
/// argument list names an undeclared source. The default set is all five
/// declared sources; arguments narrow it, so a stale source outside the
/// selection never fails the gate. The gate runs the normal brief read
/// path and reuses its per-source staleness results — no separate
/// freshness logic — and it renders nothing: stdout stays empty so gates
/// compose in hooks, and `podras brief` itself stays fault-resistant (the
/// gate alone enforces).
pub fn brief_fresh(repo: &Path, selected: &[String], as_of_arg: Option<NaiveDate>) -> Result<u8> {
    let mut names: Vec<crate::model::SourceName> = Vec::with_capacity(selected.len());
    for raw in selected {
        match parse_source_name(raw) {
            Some(name) => names.push(name),
            None => {
                eprintln!(
                    "{BRIEF_FRESH_PREFIX} unknown source '{raw}'; declared sources: beads, git, openspec, whisper, curation"
                );
                return Ok(FRESH_USAGE);
            }
        }
    }
    let names = if names.is_empty() {
        &crate::model::SourceName::DECLARED[..]
    } else {
        &names[..]
    };

    let inputs = readers::collect(&read_context(repo, as_of_arg))?;
    for row in &inputs.sources {
        if !names.contains(&row.name) {
            continue;
        }
        if row.staleness == crate::model::Staleness::Unknown {
            eprintln!(
                "{BRIEF_FRESH_PREFIX} unknown source: {} has no readable data; cannot judge freshness",
                source_label(row.name)
            );
            return Ok(FRESH_USAGE);
        }
        if row.staleness == crate::model::Staleness::Stale {
            let observed = row
                .observed_at
                .expect("a stale row always carries its observation instant")
                .format("%Y-%m-%d");
            eprintln!(
                "{BRIEF_FRESH_PREFIX} stale: {} observed_at {observed} exceeds its {}-day horizon; refresh with: {}",
                source_label(row.name),
                crate::freshness::horizon_days(row.name),
                crate::freshness::refresh_hint(row.name),
            );
            return Ok(FRESH_STALE);
        }
    }
    Ok(FRESH_PASS)
}

/// Parse one `--fresh` argument against the declared source names.
fn parse_source_name(raw: &str) -> Option<crate::model::SourceName> {
    match raw {
        "beads" => Some(crate::model::SourceName::Beads),
        "git" => Some(crate::model::SourceName::Git),
        "openspec" => Some(crate::model::SourceName::Openspec),
        "whisper" => Some(crate::model::SourceName::Whisper),
        "curation" => Some(crate::model::SourceName::Curation),
        _ => None,
    }
}

/// The snake_case label of a declared source, as the envelope serializes it.
fn source_label(source: crate::model::SourceName) -> &'static str {
    match source {
        crate::model::SourceName::Beads => "beads",
        crate::model::SourceName::Git => "git",
        crate::model::SourceName::Openspec => "openspec",
        crate::model::SourceName::Whisper => "whisper",
        crate::model::SourceName::Curation => "curation",
    }
}

/// Resolve one gate's evaluation date: the explicit date, else
/// `PODRAS_DRIFT_AS_OF`, else the render's recorded `as_of` (falling back to
/// the date prefix of `generated_at` for renders written before `as_of` was
/// recorded).
fn resolve_committed_as_of(
    json: &Path,
    as_of_arg: Option<NaiveDate>,
    env_as_of: Option<NaiveDate>,
) -> Option<NaiveDate> {
    if let Some(date) = as_of_arg.or(env_as_of) {
        return Some(date);
    }
    let text = std::fs::read_to_string(json).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let data = value.get("data")?;
    let recorded = data.get("as_of").and_then(|v| v.as_str()).or_else(|| {
        data.get("generated_at")
            .and_then(|v| v.as_str())
            .and_then(|s| s.get(..10))
    });
    recorded.and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
}

/// Gate the committed brief pair: regenerate at the evaluation date and diff
/// normalized content.
fn gate_brief_pair(
    repo: &Path,
    tmp: &Path,
    markdown: &Path,
    json: &Path,
    as_of_arg: Option<NaiveDate>,
    env_as_of: Option<NaiveDate>,
) -> Result<u8> {
    let Some(as_of) = resolve_committed_as_of(json, as_of_arg, env_as_of) else {
        drift_usage(&format!(
            "cannot read .data.as_of from {}; pass YYYY-MM-DD or set PODRAS_DRIFT_AS_OF",
            json.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("BRIEF.json")
        ));
        return Ok(DRIFT_USAGE);
    };

    let inputs = readers::collect(&read_context(repo, Some(as_of)))?;
    let brief = assemble_with_roadmap(repo, &inputs);
    let reentry = inputs
        .whisper
        .as_ref()
        .and_then(|whisper| whisper.next_action.as_deref());
    crate::write::write_renders_to(repo, tmp, &brief, reentry)?;

    let markdown_name = crate::write::MARKDOWN_FILE;
    let json_name = crate::write::JSON_FILE;
    let normalized_json = |path: &Path| -> Option<serde_json::Value> {
        let text = std::fs::read_to_string(path).ok()?;
        let mut value: serde_json::Value = serde_json::from_str(&text).ok()?;
        strip_brief_volatile(&mut value);
        Some(value)
    };
    let normalized_markdown = |path: &Path| -> Option<String> {
        std::fs::read_to_string(path)
            .ok()
            .map(|text| strip_brief_volatile_markdown(&text))
    };

    let (committed_markdown, committed_json) =
        (normalized_markdown(markdown), normalized_json(json));
    let (regenerated_markdown, regenerated_json) = (
        normalized_markdown(&tmp.join(markdown_name)),
        normalized_json(&tmp.join(json_name)),
    );
    let (Some(committed_markdown), Some(committed_json)) = (committed_markdown, committed_json)
    else {
        eprintln!("{BRIEF_DRIFT_PREFIX} cannot normalize committed {markdown_name} / {json_name}");
        return Ok(DRIFT_DETECTED);
    };
    let (Some(regenerated_markdown), Some(regenerated_json)) =
        (regenerated_markdown, regenerated_json)
    else {
        eprintln!("{BRIEF_DRIFT_PREFIX} cannot normalize the regenerated renders");
        return Ok(DRIFT_DETECTED);
    };

    let mut drifted = Vec::new();
    if committed_markdown != regenerated_markdown {
        drifted.push(markdown_name);
    }
    if committed_json != regenerated_json {
        drifted.push(json_name);
    }
    report_pair_verdict(markdown_name, json_name, &drifted, &as_of);
    Ok(if drifted.is_empty() {
        DRIFT_MATCH
    } else {
        DRIFT_DETECTED
    })
}

/// Gate the committed capabilities pair. Both artifacts are pure functions of
/// the lens, so the JSON normalization only drops the genesis wrapper's
/// `generated_at` and the markdown is diffed whole.
fn gate_caps_pair(
    repo: &Path,
    tmp: &Path,
    markdown: &Path,
    json: &Path,
    as_of_arg: Option<NaiveDate>,
    env_as_of: Option<NaiveDate>,
) -> Result<u8> {
    let Some(as_of) = resolve_committed_as_of(json, as_of_arg, env_as_of) else {
        drift_usage(&format!(
            "cannot read .data.as_of from {}; pass YYYY-MM-DD or set PODRAS_DRIFT_AS_OF",
            json.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("CAPABILITIES.json")
        ));
        return Ok(DRIFT_USAGE);
    };

    let lens = crate::capabilities::render::assemble(repo, as_of)?;
    crate::write::write_capabilities_renders_to(tmp, &lens)?;

    let markdown_name = crate::capabilities::render::MARKDOWN_FILE;
    let json_name = crate::capabilities::render::JSON_FILE;
    let normalized_json = |path: &Path| -> Option<serde_json::Value> {
        let text = std::fs::read_to_string(path).ok()?;
        let mut value: serde_json::Value = serde_json::from_str(&text).ok()?;
        if let Some(data) = value.get_mut("data").and_then(|d| d.as_object_mut()) {
            data.remove("generated_at");
        }
        Some(value)
    };
    let committed_markdown = std::fs::read_to_string(markdown).ok();
    let regenerated_markdown = std::fs::read_to_string(tmp.join(markdown_name)).ok();
    let (Some(committed_markdown), Some(committed_json)) =
        (committed_markdown, normalized_json(json))
    else {
        eprintln!("{BRIEF_DRIFT_PREFIX} cannot normalize committed {markdown_name} / {json_name}");
        return Ok(DRIFT_DETECTED);
    };
    let (Some(regenerated_markdown), Some(regenerated_json)) =
        (regenerated_markdown, normalized_json(&tmp.join(json_name)))
    else {
        eprintln!("{BRIEF_DRIFT_PREFIX} cannot normalize the regenerated renders");
        return Ok(DRIFT_DETECTED);
    };

    let mut drifted = Vec::new();
    if committed_markdown != regenerated_markdown {
        drifted.push(markdown_name);
    }
    if committed_json != regenerated_json {
        drifted.push(json_name);
    }
    report_pair_verdict(markdown_name, json_name, &drifted, &as_of);
    Ok(if drifted.is_empty() {
        DRIFT_MATCH
    } else {
        DRIFT_DETECTED
    })
}

/// Report the gate verdict on stderr: the match line, or every divergent
/// artifact plus the re-render hint. Stdout stays empty either way so gates
/// compose in hooks.
fn report_pair_verdict(markdown: &str, json: &str, drifted: &[&str], as_of: &NaiveDate) {
    if drifted.is_empty() {
        eprintln!("{BRIEF_DRIFT_PREFIX} {markdown} and {json} match a fresh render at {as_of}");
        return;
    }
    for artifact in drifted {
        eprintln!("{BRIEF_DRIFT_PREFIX} {artifact} drifted from a fresh render at {as_of}");
    }
    eprintln!("{BRIEF_DRIFT_PREFIX} re-run: podras brief --write --as-of {as_of}");
}

/// Strip volatile and clone-local fields from a committed brief envelope.
///
/// Git recency is HEAD-relative by construction: every commit moves the
/// recent list, head_sha, and the recent-omission count, so those fields are
/// normalized out. The wall-clock stamp, the content hash, per-source
/// warnings, the genesis author, the curation mtime, and the per-source
/// clone-local provenance (observed_at/staleness and absolute-path details)
/// are dropped too. Everything else — identity, roadmap, curation sections,
/// cli_version — must match exactly.
fn strip_brief_volatile(value: &mut serde_json::Value) {
    let Some(root) = value.as_object_mut() else {
        return;
    };
    if let Some(meta) = root.get_mut("meta").and_then(|m| m.as_object_mut()) {
        meta.remove("author");
    }
    let Some(data) = root.get_mut("data").and_then(|d| d.as_object_mut()) else {
        return;
    };
    // `as_of` is the gate's own evaluation clock (see
    // [`resolve_committed_as_of`]), so it is compared through resolution, not
    // content: renders written before it was recorded must still match.
    for key in [
        "generated_at",
        "as_of",
        "source_hash",
        "warnings",
        "recent",
        "head_sha",
    ] {
        data.remove(key);
    }
    if let Some(omitted) = data
        .get_mut("truncation")
        .and_then(|t| t.get_mut("omitted_counts"))
        .and_then(|o| o.as_object_mut())
    {
        omitted.remove("recent");
    }
    if let Some(curation) = data.get_mut("curation").and_then(|c| c.as_object_mut()) {
        curation.remove("updated_at");
    }
    if let Some(sources) = data.get_mut("sources").and_then(|s| s.as_array_mut()) {
        for source in sources {
            if let Some(row) = source.as_object_mut() {
                for key in ["observed_at", "staleness", "detail"] {
                    row.remove(key);
                }
            }
        }
    }
}

/// Strip the clone-local tail from the brief narrative.
///
/// Compare the narrative through the health section and stop at the final
/// sources/freshness section, whose mtimes and stamp are clone-local. The
/// Recent section is HEAD-relative (see [`strip_brief_volatile`]) and is
/// skipped whole. This detects content drift, not freshness or recency drift.
fn strip_brief_volatile_markdown(text: &str) -> String {
    let mut normalized = String::with_capacity(text.len());
    let mut in_recent = false;
    for line in text.lines() {
        if line.starts_with("## Sources & freshness") {
            break;
        }
        if line.starts_with("Freshness: generated_at ") {
            continue;
        }
        if line.starts_with("## Recent") {
            in_recent = true;
            continue;
        }
        if line.starts_with("## ") {
            in_recent = false;
        }
        if in_recent {
            continue;
        }
        normalized.push_str(line);
        normalized.push('\n');
    }
    normalized
}

/// A temporary regeneration directory removed when the gate finishes.
struct TempGate(std::path::PathBuf);

impl TempGate {
    fn new() -> Result<Self> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!(
            "podras-brief-drift-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).map_err(Error::Io)?;
        Ok(Self(dir))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempGate {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Render the roadmap lens for the repository.
///
/// The lens is read-only and additive: `.podras/roadmap.toml` is never
/// scaffolded or written here, and a malformed file is a hard domain error
/// rather than a degraded source — `podras brief` is the command that degrades
/// and warns instead. Candidates and review dates are rendered, never
/// inferred; no verb admits, defers, or kills a bet.
pub fn roadmap(
    repo: &Path,
    json: bool,
    write: bool,
    as_of: Option<NaiveDate>,
    out_dir: Option<&Path>,
) -> Result<()> {
    // The file is read before any source collection: a missing or malformed
    // roadmap is reported without paying for a full read pass.
    let Some(file) = crate::roadmap::file::load(repo)? else {
        return Err(Error::Domain {
            code: "roadmap_missing",
            message: format!("no {ROADMAP_REL_PATH} for this repository"),
            suggestion: Some(
                "create .podras/roadmap.toml with the [identity], [[bets]], [[no_gos]] and \
                 [[invariants]] tables described in README.md#roadmap-state"
                    .into(),
            ),
        });
    };
    let inputs = readers::collect(&read_context(repo, as_of))?;
    let evaluation = inputs.as_of.unwrap_or(inputs.now);
    let records = crate::readers::beads::read_records(repo);
    let view = crate::roadmap::assemble(&file, &records, &openspec_ids(&inputs), evaluation);
    let brief = crate::roadmap::attach(crate::brief::assemble(&inputs), Some(view));

    let target = out_dir.unwrap_or(repo);
    if write {
        crate::write::write_roadmap_renders_to(target, &brief)?;
    }
    if json {
        if write {
            print_pair_written(
                out_dir.is_some(),
                target,
                crate::write::ROADMAP_MARKDOWN_FILE,
                crate::write::ROADMAP_JSON_FILE,
                true,
            )?;
        }
        return print_envelope(&brief);
    }
    if write {
        return print_pair_written(
            out_dir.is_some(),
            target,
            crate::write::ROADMAP_MARKDOWN_FILE,
            crate::write::ROADMAP_JSON_FILE,
            false,
        );
    }
    println!("{}", crate::render::roadmap::render(&brief)?.trim_end());
    Ok(())
}

/// Render the capabilities lens for the repository.
///
/// The lens is read-only: the openspec evidence row degrades to a `missing`
/// row when the store is absent, but the curated `.podras/capabilities.toml`
/// is a human decision record, so a file that fails to load is a hard domain
/// error here. The entry list is bounded at
/// [`crate::capabilities::render::CAPABILITIES_BOUND`] with a declared
/// truncation, and warnings never name a dropped entry.
///
/// The curated decision record is validated in every mode — `--schema`
/// included — so a broken `.podras/capabilities.toml` fails the command
/// before any output. Output precedence: `--schema` prints the JSON Schema;
/// `--json` prints the genesis envelope; the narrative is the default.
/// `--write` commits the
/// `CAPABILITIES.md` / `CAPABILITIES.json` pair into `out_dir` (the repository
/// root unless supplied) and prints their names instead of the narrative, or
/// the envelope when `--json` is also set.
pub fn capabilities(
    repo: &Path,
    json: bool,
    write: bool,
    as_of: Option<NaiveDate>,
    schema: bool,
    out_dir: Option<&Path>,
) -> Result<()> {
    let evaluation = as_of.unwrap_or_else(|| chrono::Utc::now().date_naive());
    // Assemble validates the curated decision record, so a malformed
    // `.podras/capabilities.toml` is a hard domain error in every mode —
    // `--schema` included (decision 30: the error belongs to this command).
    let lens = crate::capabilities::render::assemble(repo, evaluation)?;
    if schema {
        println!("{}", crate::capabilities::render::schema()?.trim_end());
        return Ok(());
    }
    let target = out_dir.unwrap_or(repo);
    if write {
        crate::write::write_capabilities_renders_to(target, &lens)?;
    }
    if json {
        if write {
            print_pair_written(
                out_dir.is_some(),
                target,
                crate::capabilities::render::MARKDOWN_FILE,
                crate::capabilities::render::JSON_FILE,
                true,
            )?;
        }
        println!(
            "{}",
            crate::capabilities::render::to_json(&lens)?.trim_end()
        );
        return Ok(());
    }
    if write {
        return print_pair_written(
            out_dir.is_some(),
            target,
            crate::capabilities::render::MARKDOWN_FILE,
            crate::capabilities::render::JSON_FILE,
            false,
        );
    }
    println!(
        "{}",
        crate::capabilities::render::markdown(&lens).trim_end()
    );
    Ok(())
}

/// Assemble the brief, attaching the roadmap lens when its file loads.
///
/// An absent file means the brief carries no `roadmap` object at all; a
/// present file, even one with zero bets, is a present lens. A file that fails
/// to load never fails the brief: the lens is omitted and exactly one curation
/// warning records why, so the command keeps its "degraded sources are values"
/// contract. `podras roadmap` is the verb where a broken file stays a hard
/// error.
fn assemble_with_roadmap(repo: &Path, inputs: &crate::brief::BriefInputs) -> Brief {
    let file = match crate::roadmap::file::load(repo) {
        Ok(Some(file)) => file,
        Ok(None) => return crate::brief::assemble(inputs),
        Err(error) => {
            let mut brief = crate::brief::assemble(inputs);
            brief.warnings.push(roadmap_load_warning(&error));
            crate::brief::sort_warnings_in_place(&mut brief.warnings);
            return crate::roadmap::attach(brief, None);
        }
    };
    let evaluation = inputs.as_of.unwrap_or(inputs.now);
    let records = crate::readers::beads::read_records(repo);
    let view = crate::roadmap::assemble(&file, &records, &openspec_ids(inputs), evaluation);
    crate::roadmap::attach(crate::brief::assemble(inputs), Some(view))
}

/// The spec and change ids the openspec reading observed, in id order.
///
/// Invariant `enforced_by` references resolve against these directory ids. An
/// absent or unreadable store contributes none, which is what makes every
/// reference unresolved — and warned about — in a repository with no openspec
/// store.
fn openspec_ids(inputs: &crate::brief::BriefInputs) -> Vec<String> {
    // `SpecSummary.changes` carries BOTH the change and the spec directories:
    // the specs reader chains them (src/readers/specs.rs `present`). Splitting
    // that field at the source would silently empty this set and make every
    // `enforced_by` reference unresolved.
    let mut ids: Vec<String> = inputs
        .specs
        .iter()
        .flat_map(|specs| specs.changes.iter().map(|item| item.id.clone()))
        .collect();
    ids.sort();
    ids
}

/// Describe a roadmap load failure as one curation warning.
///
/// A domain error contributes its own stable code; anything else (I/O and the
/// errors `load` does not classify) is `roadmap_unreadable`. The detail keeps
/// the loader's message verbatim behind a `roadmap:` prefix so the warning
/// names the failing file and rule.
fn roadmap_load_warning(error: &Error) -> crate::model::Warning {
    let (code, message) = match error {
        Error::Domain { code, message, .. } => (*code, message.clone()),
        other => ("roadmap_unreadable", other.to_string()),
    };
    crate::model::Warning {
        source: crate::model::SourceName::Curation,
        code: code.to_string(),
        detail: format!("roadmap: {message}"),
    }
}

/// Emit the brief: envelope, write report, or narrative, in that precedence.
fn emit_brief(
    repo: &Path,
    brief: &Brief,
    reentry: Option<&str>,
    json: bool,
    write: bool,
    out_dir: Option<&Path>,
) -> Result<()> {
    let target = out_dir.unwrap_or(repo);
    if write {
        crate::write::write_renders_to(repo, target, brief, reentry)?;
    }
    if json {
        if write {
            print_pair_written(
                out_dir.is_some(),
                target,
                crate::write::MARKDOWN_FILE,
                crate::write::JSON_FILE,
                true,
            )?;
        }
        return print_envelope(brief);
    }
    if write {
        return print_written(out_dir.is_some(), target);
    }
    print_narrative(brief, reentry)
}

/// Print the brief envelope, trimming the trailing newline.
fn print_envelope(brief: &Brief) -> Result<()> {
    println!("{}", crate::render::envelope::to_json(brief)?.trim_end());
    Ok(())
}

/// Print the names of the two written artifacts.
fn print_written(named: bool, target: &Path) -> Result<()> {
    print_pair_written(
        named,
        target,
        crate::write::MARKDOWN_FILE,
        crate::write::JSON_FILE,
        false,
    )
}

/// Print two written artifact names, prefixing the directory when named.
///
/// In JSON mode the report goes to stderr so piped stdout carries only the
/// envelope; Human mode keeps it on stdout.
fn print_pair_written(
    named: bool,
    target: &Path,
    markdown: &str,
    json: &str,
    json_mode: bool,
) -> Result<()> {
    let line = if named {
        format!(
            "wrote {}, {}",
            target.join(markdown).display(),
            target.join(json).display()
        )
    } else {
        format!("wrote {markdown}, {json}")
    };
    if json_mode {
        eprintln!("{line}");
    } else {
        println!("{line}");
    }
    Ok(())
}

/// Print the human narrative.
fn print_narrative(brief: &Brief, reentry: Option<&str>) -> Result<()> {
    let narrative = crate::render::markdown::render(brief, reentry)?;
    println!("{}", narrative.trim_end());
    Ok(())
}

/// Harvest mismatch candidates without writing curation or tracker state.
///
/// Degraded sources are values, not failures: harvest exits 0 with the same
/// source rows and warnings as the brief. There is deliberately no `--write`,
/// no output directory, and no curation flag: candidates are proposed, never
/// promoted, filed, or closed.
pub fn harvest(repo: &Path, json: bool, as_of: Option<NaiveDate>) -> Result<()> {
    let inputs = readers::collect(&read_context(repo, as_of))?;
    let harvest = crate::harvest::assemble(repo, &inputs);

    if json {
        println!("{}", crate::harvest::to_json(&harvest)?.trim_end());
    } else {
        println!("{}", crate::harvest::render(&harvest).trim_end());
    }

    Ok(())
}

/// Build the read context for one run.
fn read_context(repo: &Path, as_of: Option<NaiveDate>) -> ReadContext {
    ReadContext {
        repo_root: repo.to_path_buf(),
        as_of,
        branch: current_branch(repo),
    }
}

/// Resolve the current branch name without failing the brief.
///
/// A detached HEAD (`HEAD`) and an unreadable ref both yield `None`; git
/// degradation is reported by the git reader, not by this helper.
fn current_branch(repo: &Path) -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(repo)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let branch = String::from_utf8(output.stdout).ok()?.trim().to_string();
    if branch.is_empty() || branch == "HEAD" {
        None
    } else {
        Some(branch)
    }
}

/// Select the curated focus item for the repository.
pub fn focus(repo: &Path, id: &str) -> Result<()> {
    crate::verbs::focus::run(repo, id)
}

/// Park an item until its resurface trigger.
pub fn park(repo: &Path, id: &str, reason: &str, resurface: &str) -> Result<()> {
    crate::verbs::park::run(repo, id, reason, resurface)
}

/// Append one shaping bet to the roadmap file (stage 7).
pub fn bet_add(repo: &Path, bet: crate::verbs::bet::AddBet, as_of: NaiveDate) -> Result<()> {
    crate::verbs::bet::add(repo, bet, as_of)
}

/// Admit a shaping bet: the dated shaping-to-committed decision (stage 7).
pub fn bet_admit(
    repo: &Path,
    id: &str,
    epic: &str,
    review_or_kill: &str,
    as_of: NaiveDate,
) -> Result<()> {
    crate::verbs::bet::admit(repo, id, epic, review_or_kill, as_of)
}

/// Defer a shaping, committed, or building bet until its revive trigger.
pub fn bet_defer(repo: &Path, id: &str, revive_when: &str, as_of: NaiveDate) -> Result<()> {
    crate::verbs::bet::defer(repo, id, revive_when, as_of)
}

/// Kill a bet from any status, optionally recording why.
pub fn bet_kill(repo: &Path, id: &str, reason: Option<&str>, as_of: NaiveDate) -> Result<()> {
    crate::verbs::bet::kill(repo, id, reason, as_of)
}

/// Initialize podras state for the repository.
pub fn init(repo: &Path) -> Result<()> {
    crate::verbs::init::run(repo)
}

/// Emit the brief JSON Schema (2020-12) to stdout.
pub fn schema() -> Result<()> {
    print!("{}", crate::render::envelope::schema()?);
    Ok(())
}

/// Print the podras agent guide to stdout (`podras agents-doc`).
///
/// The guide is static (`crate::agents_doc::GUIDE`): `ddl agents sync`
/// captures it per podras version and copies the `<!-- always -->` section
/// verbatim into the root agent block (DDL-5e98.2.7).
pub fn agents_doc() -> Result<()> {
    print!("{}", crate::agents_doc::GUIDE);
    Ok(())
}

/// Print a genesis envelope as pretty JSON, trimming the trailing newline.
fn print_genesis_envelope<T: serde::Serialize>(
    envelope: genesis::envelope::Envelope<T>,
) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(&envelope)?.trim_end());
    Ok(())
}

/// The verbosity level above which normal human output is shown.
const NORMAL_VERBOSITY: u8 = genesis::guide::Verbosity::Normal as u8;

/// Run `podras doctor`: check podras's adopted surfaces and print the report.
///
/// The doctor is read-only: no check offers an auto-fix, so `--fix` can
/// never mutate state. A degraded surface is data, not a failure — the
/// command exits 0 whenever the checks could run, exactly like `brief`.
/// Output is a `doctor` JSON envelope on non-TTY (or `--json`) and
/// `[status]` check lines with `--human`.
pub fn doctor(repo: &Path, fix: bool, format: OutputFormat, verbosity: Verbosity) -> Result<()> {
    let report = crate::doctor::run(repo, fix)?;
    match format {
        OutputFormat::Json => print_genesis_envelope(report.to_envelope(env!("CARGO_PKG_VERSION"))),
        OutputFormat::Human => {
            if verbosity.should_show(NORMAL_VERBOSITY) {
                println!(
                    "podras doctor: {} pass, {} warn, {} fail",
                    report.summary.pass, report.summary.warn, report.summary.fail
                );
                for check in &report.checks {
                    let status = if check.status.is_pass() {
                        "pass"
                    } else if check.status.is_fail() {
                        "fail"
                    } else {
                        "warn"
                    };
                    println!("  [{status}] {}: {}", check.name, check.message);
                }
            }
            Ok(())
        }
    }
}

/// Run `podras config`: discover and validate podras's human-owned config
/// files (read-only).
///
/// The config adoption is read and validate side only; missing files are
/// reported as absent, never created. Output is a JSON envelope on non-TTY
/// (or `--json`) and one line per config file or validation with `--human`.
pub fn config(repo: &Path, format: OutputFormat, verbosity: Verbosity) -> Result<()> {
    let report = crate::config::inspect(repo)?;
    match format {
        OutputFormat::Json => {
            let warnings = report
                .validations
                .iter()
                .filter(|validation| validation.severity == "error")
                .map(|validation| genesis::envelope::Warning {
                    rule_name: validation.field.clone(),
                    entity_id: None,
                    message: validation.message.clone(),
                    suggested_remediation: None,
                })
                .collect();
            print_genesis_envelope(genesis::envelope::Envelope::success(
                env!("CARGO_PKG_VERSION"),
                env!("CARGO_PKG_VERSION"),
                genesis::envelope::EnvelopeKind::Ok,
                &report,
                warnings,
                Vec::new(),
            ))
        }
        OutputFormat::Human => {
            if verbosity.should_show(NORMAL_VERBOSITY) {
                for file in &report.files {
                    let state = if file.found { "found" } else { "missing" };
                    println!("{state}: {} ({})", file.tool, file.marker);
                }
                for validation in &report.validations {
                    println!(
                        "{}: {}: {}",
                        validation.severity, validation.field, validation.message
                    );
                }
            }
            Ok(())
        }
    }
}

/// Run `podras feedback`: report an issue against podras's repository.
///
/// The request delegates to `genesis::feedback::handle_feedback` with
/// podras's repo context; a dry run previews the body on stderr and the
/// outcome lands in the envelope payload on stdout (JSON) or one message
/// line (`--human`).
pub fn feedback(
    repo: &Path,
    kind: &str,
    title: Option<&str>,
    dry_run: bool,
    from_last_error: bool,
    format: OutputFormat,
    verbosity: Verbosity,
) -> Result<()> {
    let data = crate::feedback::run(repo, kind, title, dry_run, from_last_error)?;
    match format {
        OutputFormat::Json => print_genesis_envelope(genesis::envelope::Envelope::success(
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_VERSION"),
            genesis::envelope::EnvelopeKind::Ok,
            &data,
            Vec::new(),
            Vec::new(),
        )),
        OutputFormat::Human => {
            if verbosity.should_show(NORMAL_VERBOSITY) {
                println!("{}", data.message);
            }
            Ok(())
        }
    }
}

/// Run `podras status`: aggregate podras's health surfaces into one report.
///
/// Status is read-only and never fails on a degraded repository: sections
/// carry the observed health and the command exits 0. Output is a JSON
/// envelope on non-TTY (or `--json`) and section lines with `--human`.
pub fn status(repo: &Path, format: OutputFormat, verbosity: Verbosity) -> Result<()> {
    let report = crate::status::build(repo)?;
    let report = crate::status::StatusReport::from_multi(report);
    match format {
        OutputFormat::Json => print_genesis_envelope(report.to_envelope(env!("CARGO_PKG_VERSION"))),
        OutputFormat::Human => {
            if verbosity.should_show(NORMAL_VERBOSITY) {
                let summary = report.summary;
                println!(
                    "podras status: {} tools, {} healthy, {} warning, {} error",
                    summary.total, summary.healthy, summary.warnings, summary.errors
                );
                for section in &report.sections {
                    let level = if section.level.is_error() {
                        "error"
                    } else if section.level.is_issue() {
                        "warning"
                    } else {
                        "healthy"
                    };
                    println!("  {}: {} ({})", section.tool, section.summary, level);
                    for item in &section.items {
                        println!("    {}: {}", item.label, item.value);
                    }
                    for suggestion in &section.suggestions {
                        println!("    -> {suggestion}");
                    }
                }
            }
            Ok(())
        }
    }
}
