//! The `.oml.yml` file: where it is found, what it holds, and the defaults under it.

use crate::checks::{complexity, duplication, shape, style};
use crate::config::options::{Action, Format, Options, Override};
use crate::error::LintError;
use crate::scan::files;
use serde::Deserialize;
use std::path::{Path, PathBuf};

pub const CONFIG_FILE: &str = ".oml.yml";

/// What `.oml.yml` may hold. Anything else in it is an error, so a typo does not pass silently.
#[derive(Deserialize, Default)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
struct Config {
    ignore: Vec<String>,
    disable: Vec<String>,
    overrides: Vec<Override>,
    baseline: Option<PathBuf>,
    checks: Limits,
}

/// The limits of the checks, under `checks:`.
#[derive(Deserialize, Default)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
struct Limits {
    max_locals: Option<usize>,
    max_complexity: Option<usize>,
    dup_threshold: Option<f64>,
    min_dup_lines: Option<usize>,
    max_params: Option<usize>,
}

pub fn default_options(ignore_root: PathBuf) -> Options {
    Options {
        action: Action::Lint,
        format: Format::Text,
        config_file: None,
        changed_since: None,
        baseline: None,
        write_baseline: None,
        summary: false,
        max_locals: shape::DEFAULT_MAX_LOCALS,
        overrides: Vec::new(),
        paths: Vec::new(),
        max_complexity: complexity::DEFAULT_MAX_COMPLEXITY,
        dup_threshold: duplication::DEFAULT_DUP_THRESHOLD,
        min_dup_lines: duplication::DEFAULT_MIN_DUP_LINES,
        max_params: style::DEFAULT_MAX_PARAMS,
        ignore: Vec::new(),
        disable: Vec::new(),
        ignore_root,
    }
}

pub fn options_from(file: &Path) -> Result<Options, LintError> {
    let absolute = files::absolute(file);
    let file = absolute.as_path();
    let dir = file.parent().unwrap_or(Path::new("/"));
    let config: Config = serde_saphyr::from_str(
        &std::fs::read_to_string(file).map_err(|e| LintError::Read(file.to_path_buf(), e))?,
    )
    .map_err(|e| LintError::Config(file.to_path_buf(), moved_hint(e.to_string())))?;
    let mut opts = default_options(dir.to_path_buf());

    let limits = config.checks;

    opts.max_complexity = limits.max_complexity.unwrap_or(opts.max_complexity);
    opts.dup_threshold = limits.dup_threshold.unwrap_or(opts.dup_threshold);
    opts.min_dup_lines = limits.min_dup_lines.unwrap_or(opts.min_dup_lines);
    opts.max_params = limits.max_params.unwrap_or(opts.max_params);
    opts.max_locals = limits.max_locals.unwrap_or(opts.max_locals);
    opts.ignore = config.ignore;
    opts.disable = config.disable;
    opts.overrides = config.overrides;
    opts.baseline = config.baseline.map(|path| dir.join(path));
    opts.config_file = Some(file.to_path_buf());
    Ok(opts)
}

/// The options from the nearest `.oml.yml` in `dir` or above it; the defaults when there is none.
pub fn load_options(dir: &Path) -> Result<Options, LintError> {
    match dir
        .ancestors()
        .map(|d| d.join(CONFIG_FILE))
        .find(|f| f.is_file())
    {
        None => Ok(default_options(dir.to_path_buf())),
        Some(file) => options_from(&file),
    }
}

/// 0.1.0 had the limits at the top level of the file; the error then says where they went.
fn moved_hint(message: String) -> String {
    let moved = [
        "max-complexity",
        "dup-threshold",
        "min-dup-lines",
        "max-params",
        "max-locals",
    ];

    match moved.iter().any(|key| message.contains(key)) {
        true => format!("{message}\nThe limits of the checks go under `checks:` since 0.2.0."),
        false => message,
    }
}
