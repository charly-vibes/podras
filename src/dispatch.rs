//! Purpose: route a parsed [`Cli`] to the podras command layer.
//!
//! Responsibilities:
//! - own the exit-code contract of the brief gates (`--check`, `--fresh`),
//!   which short-circuit the common dispatch because their failures map to
//!   their own 0/1/2 codes instead of the catch-all exit 1;
//! - dispatch every subcommand arm, resolving the repository root first;
//! - map domain errors to miette diagnostics.
//!
//! Rationale: the binary entry point stays a thin boundary (`main.rs` holds
//! only the clap surface), while the routing logic — the part that grew with
//! every lens and gate — lives in one reviewable module.

use std::path::PathBuf;
use std::process::ExitCode;

use miette::Report;

use genesis::guide::OutputFormat;

use crate::{BetAction, Cli, Command};

/// Route one parsed CLI invocation to the command layer.
pub(crate) fn run(cli: Cli) -> miette::Result<ExitCode> {
    let Cli {
        command,
        verbose,
        format,
    } = cli;
    let format = format.format();
    let verbosity = verbose.verbosity();
    // Effective JSON mode for the lens verbs: the already-resolved format
    // folds `--json`, `--human`, and the non-TTY auto-detect together, so a
    // piped run emits envelopes by default and global `--human` forces the
    // narrative back on stdout.
    let json = format == OutputFormat::Json;
    // The drift gate owns its exit-code contract (0 match, 1 drift, 2 usage or
    // dependency error), so it short-circuits the common dispatch, whose
    // failures always map to exit 1.
    if let Command::Brief(args) = &command
        && args.check
    {
        // Repository resolution failure is a dependency error, so the gate
        // owns its 2-class here instead of run()'s catch-all exit 1.
        let repo = match repository() {
            Ok(repo) => repo,
            Err(report) => {
                eprintln!("{report:?}");
                return Ok(ExitCode::from(podras::commands::DRIFT_USAGE));
            }
        };
        return podras::commands::brief_check(&repo, args.date)
            .map(ExitCode::from)
            .map_err(into_report);
    }
    // The freshness gate owns its exit-code contract the same way (0 fresh,
    // 1 stale, 2 usage or unevaluable source), so it short-circuits too.
    if let Command::Brief(args) = &command
        && args.fresh.is_some()
    {
        let repo = match repository() {
            Ok(repo) => repo,
            Err(report) => {
                eprintln!("{report:?}");
                return Ok(ExitCode::from(podras::commands::FRESH_USAGE));
            }
        };
        return podras::commands::brief_fresh(
            &repo,
            args.fresh.as_deref().unwrap_or(&[]),
            args.as_of,
        )
        .map(ExitCode::from)
        .map_err(into_report);
    }
    let outcome = match command {
        Command::Brief(args) => {
            let repo = repository()?;
            podras::commands::brief(&repo, json, args.write, args.as_of, args.out_dir.as_deref())
                .map_err(into_report)
        }
        Command::Roadmap(args) => {
            let repo = repository()?;
            podras::commands::roadmap(&repo, json, args.write, args.as_of, args.out_dir.as_deref())
                .map_err(into_report)
        }
        Command::Capabilities(args) => {
            let repo = repository()?;
            podras::commands::capabilities(
                &repo,
                json,
                args.write,
                args.as_of,
                args.schema,
                args.out_dir.as_deref(),
            )
            .map_err(into_report)
        }
        Command::Harvest(args) => {
            let repo = repository()?;
            podras::commands::harvest(&repo, json, args.as_of).map_err(into_report)
        }
        Command::Focus { id } => {
            let repo = repository()?;
            podras::commands::focus(&repo, &id).map_err(into_report)
        }
        Command::Park(args) => {
            let repo = repository()?;
            podras::commands::park(&repo, &args.id, &args.reason, &args.resurface)
                .map_err(into_report)
        }
        Command::Bet(args) => {
            let repo = repository()?;
            bet(&repo, args.action).map_err(into_report)
        }
        Command::Init => {
            let repo = repository()?;
            podras::commands::init(&repo).map_err(into_report)
        }
        Command::Schema => podras::commands::schema().map_err(into_report),
        Command::AgentsDoc => podras::commands::agents_doc().map_err(into_report),
        Command::Doctor(args) => {
            let repo = repository()?;
            podras::commands::doctor(&repo, args.fix, format, verbosity).map_err(into_report)
        }
        Command::Config => {
            let repo = repository()?;
            podras::commands::config(&repo, format, verbosity).map_err(into_report)
        }
        Command::Feedback(args) => {
            let repo = repository()?;
            podras::commands::feedback(
                &repo,
                &args.kind,
                args.title.as_deref(),
                args.dry_run,
                args.from_last_error,
                format,
                verbosity,
            )
            .map_err(into_report)
        }
        Command::Status => {
            let repo = repository()?;
            podras::commands::status(&repo, format, verbosity).map_err(into_report)
        }
    };
    outcome.map(|()| ExitCode::SUCCESS)
}

/// Dispatch one bet verb, defaulting the decision date to today.
fn bet(repo: &std::path::Path, action: BetAction) -> podras::Result<()> {
    match action {
        BetAction::Add(args) => podras::commands::bet_add(
            repo,
            podras::verbs::bet::AddBet {
                id: args.id,
                title: args.title,
                outcome: args.outcome,
                horizon: args.horizon,
                appetite_weeks: args.appetite_weeks,
                owner: args.owner,
                epic: args.epic,
            },
            as_of_arg(&args.as_of),
        ),
        BetAction::Admit(args) => podras::commands::bet_admit(
            repo,
            &args.id,
            &args.epic,
            &args.review_or_kill,
            as_of_arg(&args.as_of),
        ),
        BetAction::Defer(args) => {
            podras::commands::bet_defer(repo, &args.id, &args.revive_when, as_of_arg(&args.as_of))
        }
        BetAction::Kill(args) => podras::commands::bet_kill(
            repo,
            &args.id,
            args.reason.as_deref(),
            as_of_arg(&args.as_of),
        ),
    }
}

/// The `--as-of` decision date, defaulting to today.
fn as_of_arg(as_of: &Option<chrono::NaiveDate>) -> chrono::NaiveDate {
    (*as_of).unwrap_or_else(|| chrono::Utc::now().date_naive())
}

fn repository() -> miette::Result<PathBuf> {
    genesis::git::repo_root()
        .map_err(|error| miette::miette!("cannot locate repository root: {error}"))
}

fn into_report(error: podras::Error) -> Report {
    Report::new(error)
}
