//! `--changed-since`: the files git says changed since a ref.

use crate::error::LintError;
use crate::scan::files;
use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;

/// The files that changed since `git_ref` (not the deleted ones) and the untracked ones, as absolute paths.
pub fn files_since(git_ref: &str) -> Result<HashSet<PathBuf>, LintError> {
    let top = PathBuf::from(git(&["rev-parse", "--show-toplevel"])?.trim());
    let changed = git(&[
        "diff",
        "--no-relative",
        "--name-only",
        "-z",
        "--diff-filter=d",
        git_ref,
        "--",
    ])?;
    let untracked = git(&[
        "ls-files",
        "--others",
        "--exclude-standard",
        "--full-name",
        "-z",
    ])?;

    Ok(changed
        .split('\0')
        .chain(untracked.split('\0'))
        .filter(|name| !name.is_empty())
        .map(|name| files::real(&top.join(name)))
        .collect())
}

fn git(args: &[&str]) -> Result<String, LintError> {
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| LintError::Git(format!("cannot run git: {e}")))?;

    match output.status.success() {
        true => Ok(String::from_utf8_lossy(&output.stdout).into_owned()),
        false => Err(LintError::Git(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        )),
    }
}
