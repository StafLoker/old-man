use crate::checks::{self, CHECKS, CheckInfo};
use crate::cli::report::{self, pretty};
use crate::config::CONFIG_FILE;
use crate::config::options::{Action, Format, Options};
use crate::error::LintError;
use crate::finding::Finding;
use crate::lang;
use crate::scan::baseline;
use crate::scan::paths;
use crate::scan::run;
use serde_json::json;
use std::path::{Path, PathBuf};

const EXAMPLE_CONFIG: &str = include_str!("../../.oml.example.yml");

/// What a run prints and the code it exits with.
pub struct Outcome {
    pub out: String,
    pub err: String,
    pub code: u8,
}

impl Outcome {
    /// A command that only prints, and succeeds.
    fn text(out: String) -> Outcome {
        Outcome {
            out,
            err: String::new(),
            code: 0,
        }
    }
}

/// Runs the command `opts` names; `dir` is where `init` writes.
pub fn execute(opts: &Options, dir: &Path) -> Result<Outcome, LintError> {
    match &opts.action {
        Action::Lint => lint(opts),
        Action::Explain(None) => Ok(Outcome::text(list_checks(opts.format))),
        Action::Explain(Some(id)) => explain(id, opts.format).map(Outcome::text),
        Action::Init => init(dir).map(Outcome::text),
        Action::PrintConfig => Ok(Outcome::text(show_config(opts))),
    }
}

/// Checks the paths and reports the findings, through the baseline when there is one.
fn lint(opts: &Options) -> Result<Outcome, LintError> {
    let (found, errors) = run(opts)?;
    let (findings, note) = through_baseline(opts, found)?;
    let err: String = errors.iter().map(|e| format!("oml: {e}\n")).collect();
    let count = match opts.write_baseline {
        Some(_) => String::new(),
        None => format!("{} findings\n", findings.len()),
    };
    let code = match (errors.is_empty(), findings.is_empty()) {
        (false, _) => 2,
        (true, false) => 1,
        (true, true) => 0,
    };

    Ok(Outcome {
        out: match opts.summary {
            true => report::summary(&findings, opts.format),
            false => report::findings(&findings, &errors, opts.format),
        },
        err: format!("{err}{note}{count}"),
        code,
    })
}

/// What the baseline does to this run: record every finding, or hide the ones it already holds.
fn through_baseline(
    opts: &Options,
    findings: Vec<Finding>,
) -> Result<(Vec<Finding>, String), LintError> {
    let scanned: Vec<PathBuf> = match opts.changed_since {
        Some(_) => Vec::new(),
        None => opts
            .paths
            .iter()
            .map(|path| paths::absolute(path))
            .collect(),
    };

    match (&opts.write_baseline, &opts.baseline) {
        (Some(file), _) => {
            baseline::write(file, &findings, &opts.ignore_root, &scanned)?;
            let note = format!(
                "baseline written: {} findings in {}\n",
                findings.len(),
                file.display()
            );
            Ok((Vec::new(), note))
        }
        (None, Some(file)) => {
            let applied = baseline::apply(file, findings, &opts.ignore_root, &scanned)?;
            let stale = match applied.stale {
                0 => String::new(),
                n => format!(
                    "{n} recorded findings no longer exist; refresh with --write-baseline\n"
                ),
            };
            let note = format!(
                "{} findings hidden by {}\n{stale}",
                applied.hidden,
                file.display()
            );
            Ok((applied.shown, note))
        }
        (None, None) => Ok((findings, String::new())),
    }
}

fn list_checks(format: Format) -> String {
    match format {
        Format::Text => CHECKS
            .iter()
            .map(|c| format!("{:<22} {}\n", c.id, c.summary))
            .collect(),
        Format::Json => pretty(json!(CHECKS.iter().map(info_json).collect::<Vec<_>>())),
    }
}

fn explain(id: &str, format: Format) -> Result<String, LintError> {
    let known = lang::base_check(id);
    let info = checks::find(known).ok_or_else(|| {
        LintError::BadArgument(format!("unknown check `{id}`. See `oml explain`"))
    })?;

    match format {
        Format::Text => Ok(format!(
            "{}\n{}\n\nLanguages: {}\nParameters: {}\n\nWhy: {}\n\nBad:\n{}\n\nGood:\n{}\n",
            info.id,
            info.summary,
            info.scope.languages().join(", "),
            if info.parameters.is_empty() {
                "none"
            } else {
                info.parameters
            },
            info.why,
            indented(info.bad),
            indented(info.good),
        )),
        Format::Json => {
            let mut value = info_json(info);
            value["why"] = json!(info.why);
            value["bad"] = json!(info.bad);
            value["good"] = json!(info.good);
            Ok(pretty(value))
        }
    }
}

fn info_json(c: &CheckInfo) -> serde_json::Value {
    json!({
        "id": c.id,
        "languages": c.scope.languages(),
        "summary": c.summary,
        "parameters": c.parameters,
    })
}

fn indented(code: &str) -> String {
    code.lines()
        .map(|l| format!("    {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The settings in force, and the file they came from.
fn show_config(opts: &Options) -> String {
    let mut text = format!(
        "# from: {}\nmax-complexity: {}\ndup-threshold: {}\nmin-dup-lines: {}\nmax-params: {}\nmax-locals: {}\n",
        opts.config_file
            .as_ref()
            .map_or("none (defaults)".to_string(), |p| p.display().to_string()),
        opts.max_complexity,
        opts.dup_threshold,
        opts.min_dup_lines,
        opts.max_params,
        opts.max_locals
    );

    text.push_str(&list_of("ignore", &opts.ignore));
    text.push_str(&list_of("disable", &opts.disable));
    for item in &opts.overrides {
        text.push_str(&format!(
            "overrides:\n  - paths: {:?}\n    disable: {:?}\n",
            item.paths, item.disable
        ));
    }
    text
}

fn list_of(key: &str, items: &[String]) -> String {
    match items.is_empty() {
        true => format!("{key}: []\n"),
        false => format!(
            "{key}:\n{}",
            items
                .iter()
                .map(|i| format!("  - {i}\n"))
                .collect::<String>()
        ),
    }
}

/// Writes the example config in `dir`, unless one is already there.
fn init(dir: &Path) -> Result<String, LintError> {
    let file = dir.join(CONFIG_FILE);

    match file.exists() {
        true => Err(LintError::Exists(file)),
        false => std::fs::write(&file, EXAMPLE_CONFIG)
            .map(|()| format!("wrote {}\n", file.display()))
            .map_err(|e| LintError::Write(file, e)),
    }
}
