use std::fmt;
use std::path::PathBuf;

/// The kinds of failure the tool can hit, so the caller can react to each.
pub enum LintError {
    /// The command line did not parse, or asked for `--help` or `--version`.
    Usage(clap::Error),
    BadArgument(String),
    Rules(String),
    Read(PathBuf, std::io::Error),
    Walk(String),
    Config(PathBuf, String),
    Git(String),
    Write(PathBuf, std::io::Error),
    Exists(PathBuf),
}

impl fmt::Display for LintError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LintError::Usage(e) => write!(f, "{e}"),
            LintError::BadArgument(m) => write!(f, "bad argument: {m}"),
            LintError::Rules(m) => write!(f, "cannot load the style rules: {m}"),
            LintError::Read(p, e) => write!(f, "cannot read {}: {e}", p.display()),
            LintError::Walk(m) => write!(f, "cannot walk the paths: {m}"),
            LintError::Config(p, m) => write!(f, "bad config {}: {m}", p.display()),
            LintError::Git(m) => write!(f, "git: {m}"),
            LintError::Write(p, e) => write!(f, "cannot write {}: {e}", p.display()),
            LintError::Exists(p) => write!(f, "{} already exists, not overwritten", p.display()),
        }
    }
}
