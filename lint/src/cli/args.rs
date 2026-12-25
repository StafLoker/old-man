//! The command line: the arguments `oml` accepts and the `Options` they make.

use crate::checks::style;
use crate::config::options::{Action, Format, Options};
use crate::config::{default_options, load_options, options_from};
use crate::error::LintError;
use clap::{Args, Parser, Subcommand};
use std::path::{Path, PathBuf};

/// `oml [lint] <path>...`: `lint` is the default command, so the word can be left out.
/// A path named like a command is written `./init`.
#[derive(Parser)]
#[command(
    name = "oml",
    version,
    about = "Style linter for the old-man rules",
    after_help = "Settings, checks to turn off and paths to ignore go in .oml.yml (nearest one up from the current folder).\nThe .gitignore files are always respected.\n\nExit code: 0 no findings, 1 findings (they are printed), 2 bad arguments or a file could not be read.",
    args_conflicts_with_subcommands = true,
    disable_help_subcommand = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    #[command(flatten)]
    lint: LintArgs,
}

#[derive(Subcommand)]
enum Command {
    /// Check the paths; the default, so the word can be left out
    Lint(LintArgs),
    /// List every check, or say why one exists with a bad and a good example
    Explain {
        id: Option<String>,
        #[arg(long, value_enum)]
        format: Option<Format>,
    },
    /// Print the settings in force, and the file they came from
    Config {
        /// Use this config file instead of the nearest .oml.yml
        #[arg(long)]
        config: Option<PathBuf>,
    },
    /// Write an example .oml.yml in the current folder
    Init,
}

#[derive(Args, Default)]
struct LintArgs {
    paths: Vec<PathBuf>,
    /// How findings are printed
    #[arg(long, value_enum)]
    format: Option<Format>,
    /// Use this config file instead of the nearest .oml.yml
    #[arg(long)]
    config: Option<PathBuf>,
    /// Only the files git says changed since REF, and the new ones
    #[arg(long, value_name = "REF")]
    changed_since: Option<String>,
    /// Hide the findings recorded in FILE; only new ones are shown
    #[arg(long, value_name = "FILE")]
    baseline: Option<PathBuf>,
    /// Record the findings of this run in FILE (exit 0)
    #[arg(long, value_name = "FILE")]
    write_baseline: Option<PathBuf>,
    /// Count findings per check and per folder instead of listing them
    #[arg(long)]
    summary: bool,
}

struct Request {
    action: Action,
    args: LintArgs,
}

/// The options for a run: the command line over the config file it names, or the nearest `.oml.yml`.
pub fn options_for(args: &[String], dir: &Path) -> Result<Options, LintError> {
    let request = parse(args)?;
    let base = match (&request.action, &request.args.config) {
        (Action::Init | Action::Explain(_), _) => Ok(default_options(dir.to_path_buf())),
        (_, Some(file)) => options_from(file),
        (_, None) => load_options(dir),
    }?;

    apply(request, base)
}

fn parse(args: &[String]) -> Result<Request, LintError> {
    let cli = Cli::try_parse_from(std::iter::once("oml").chain(args.iter().map(String::as_str)))
        .map_err(LintError::Usage)?;

    Ok(match cli.command {
        None => Request {
            action: Action::Lint,
            args: cli.lint,
        },
        Some(Command::Lint(args)) => Request {
            action: Action::Lint,
            args,
        },
        Some(Command::Explain { id, format }) => Request {
            action: Action::Explain(id),
            args: LintArgs {
                format,
                ..LintArgs::default()
            },
        },
        Some(Command::Config { config }) => Request {
            action: Action::PrintConfig,
            args: LintArgs {
                config,
                ..LintArgs::default()
            },
        },
        Some(Command::Init) => Request {
            action: Action::Init,
            args: LintArgs::default(),
        },
    })
}

fn apply(request: Request, base: Options) -> Result<Options, LintError> {
    let (args, mut opts) = (request.args, base);

    opts.action = request.action;
    opts.format = args.format.unwrap_or(opts.format);
    opts.changed_since = args.changed_since;
    opts.baseline = args.baseline.or(opts.baseline);
    opts.write_baseline = args.write_baseline;
    opts.summary = args.summary;
    opts.paths = args.paths;
    validate(&opts)?;

    match (&opts.action, opts.paths.is_empty(), &opts.changed_since) {
        (Action::Lint, true, None) => Err(LintError::BadArgument("no path given".into())),
        (Action::Lint, true, Some(_)) => {
            opts.paths.push(PathBuf::from("."));
            Ok(opts)
        }
        _ => Ok(opts),
    }
}

/// A setting out of range is an error, so a typo does not quietly turn a check off.
fn validate(opts: &Options) -> Result<(), LintError> {
    let rules = [
        ("max-complexity must be 1 or more", opts.max_complexity >= 1),
        ("min-dup-lines must be 1 or more", opts.min_dup_lines >= 1),
        (
            style::MAX_PARAMS_ERROR,
            opts.max_params >= style::MIN_MAX_PARAMS,
        ),
        (
            "dup-threshold must be above 0 and at most 1",
            opts.dup_threshold > 0.0 && opts.dup_threshold <= 1.0,
        ),
        (
            "--changed-since needs a git ref, not an option",
            opts.changed_since
                .as_ref()
                .is_none_or(|r| !r.starts_with('-')),
        ),
        (
            "--write-baseline cannot be used with --changed-since: it would drop the findings of the files not checked",
            opts.write_baseline.is_none() || opts.changed_since.is_none(),
        ),
    ];

    match rules.iter().find(|(_, in_range)| !in_range) {
        Some((message, _)) => Err(LintError::BadArgument(message.to_string())),
        None => Ok(()),
    }
}
