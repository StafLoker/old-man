//! `Options`: everything a run reads from the arguments and the config.

use serde::Deserialize;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, clap::ValueEnum)]
pub enum Format {
    Text,
    Json,
}

pub enum Action {
    Lint,
    Explain(Option<String>),
    Init,
    PrintConfig,
}

/// A different `disable` for some paths, such as the tests.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Override {
    pub paths: Vec<String>,
    #[serde(default)]
    pub disable: Vec<String>,
}

pub struct Options {
    pub action: Action,
    pub format: Format,
    pub config_file: Option<PathBuf>,
    pub changed_since: Option<String>,
    pub baseline: Option<PathBuf>,
    pub write_baseline: Option<PathBuf>,
    pub summary: bool,
    pub max_locals: usize,
    pub overrides: Vec<Override>,
    pub paths: Vec<PathBuf>,
    pub max_complexity: usize,
    pub dup_threshold: f64,
    pub min_dup_lines: usize,
    pub max_params: usize,
    pub ignore: Vec<String>,
    pub disable: Vec<String>,
    pub ignore_root: PathBuf,
}

impl Options {
    /// Whether a module of checks has one on: `disable` naming all of them skips the work, not only the findings.
    pub fn runs(&self, checks: &[&str]) -> bool {
        checks
            .iter()
            .any(|check| !self.disable.iter().any(|id| id == check))
    }
}
