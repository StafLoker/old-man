//! Baselines: record the findings of a run, and hide them in the next ones.

use crate::error::LintError;
use crate::finding::Finding;
use crate::scan::files;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Entry {
    path: String,
    check: String,
    message: String,
    count: usize,
}

#[derive(Serialize, Deserialize)]
struct Baseline {
    version: u32,
    findings: Vec<Entry>,
}

type Key = (String, String, String);

/// Records the findings of this run in `file`, so the next runs show only new ones. The entries of
/// files this run did not scan stay as they were: a partial run says nothing about them.
pub fn write(
    file: &Path,
    findings: &[Finding],
    root: &Path,
    scanned: &[PathBuf],
) -> Result<(), LintError> {
    let mut counts: BTreeMap<Key, usize> = recorded_outside(file, root, scanned)?;

    for finding in findings {
        *counts.entry(key_of(finding, root)).or_default() += 1;
    }
    let entries = counts
        .into_iter()
        .map(|((path, check, message), count)| Entry {
            path,
            check,
            message,
            count,
        })
        .collect();
    let text = serde_json::to_string_pretty(&Baseline {
        version: VERSION,
        findings: entries,
    })
    .map_err(|e| LintError::Config(file.to_path_buf(), e.to_string()))?;

    std::fs::write(file, format!("{text}\n")).map_err(|e| LintError::Write(file.to_path_buf(), e))
}

pub struct Applied {
    pub shown: Vec<Finding>,
    pub hidden: usize,
    /// Recorded findings that no longer exist: the code was fixed, so the entry can go.
    pub stale: usize,
}

/// The findings that are not in the baseline. A finding hides only as many times as the baseline
/// recorded it, so a second copy of an accepted one still shows.
pub fn apply(
    file: &Path,
    findings: Vec<Finding>,
    root: &Path,
    scanned: &[PathBuf],
) -> Result<Applied, LintError> {
    let baseline = load(file)?;

    Ok(hide_accepted(baseline, findings, root, scanned))
}

fn load(file: &Path) -> Result<Baseline, LintError> {
    let baseline: Baseline = serde_json::from_str(
        &std::fs::read_to_string(file).map_err(|e| LintError::Read(file.to_path_buf(), e))?,
    )
    .map_err(|e| LintError::Config(file.to_path_buf(), e.to_string()))?;

    match baseline.version {
        VERSION => Ok(baseline),
        other => Err(LintError::Config(
            file.to_path_buf(),
            format!("baseline version {other} is not supported (expected {VERSION})"),
        )),
    }
}

/// The recorded findings of files this run did not scan; none when the baseline does not exist yet.
fn recorded_outside(
    file: &Path,
    root: &Path,
    scanned: &[PathBuf],
) -> Result<BTreeMap<Key, usize>, LintError> {
    match file.exists() {
        false => Ok(BTreeMap::new()),
        true => Ok(load(file)?
            .findings
            .into_iter()
            .filter(|e| !was_scanned(&root.join(&e.path), scanned))
            .map(|e| ((e.path, e.check, e.message), e.count))
            .collect()),
    }
}

/// Path from the config folder, check, and what the finding is about: the function or variable
/// when it has one, else the message. Not the line and not the numbers in the message, so a
/// finding does not come back when the code moves or the function gets a little better.
fn key_of(finding: &Finding, root: &Path) -> Key {
    let abs = files::absolute(&finding.path);

    (
        abs.strip_prefix(root)
            .unwrap_or(&abs)
            .display()
            .to_string()
            .replace('\\', "/"),
        finding.check.clone(),
        finding
            .symbol
            .clone()
            .unwrap_or_else(|| finding.message.clone()),
    )
}

fn hide_accepted(
    baseline: Baseline,
    findings: Vec<Finding>,
    root: &Path,
    scanned: &[PathBuf],
) -> Applied {
    let mut left: BTreeMap<Key, usize> = baseline
        .findings
        .into_iter()
        .map(|e| ((e.path, e.check, e.message), e.count))
        .collect();
    let (mut shown, mut hidden) = (Vec::new(), 0);

    for finding in findings {
        match left.get_mut(&key_of(&finding, root)) {
            Some(count) if *count > 0 => {
                *count -= 1;
                hidden += 1;
            }
            _ => shown.push(finding),
        }
    }
    Applied {
        shown,
        hidden,
        stale: left
            .iter()
            .filter(|((path, _, _), _)| was_scanned(&root.join(path), scanned))
            .map(|(_, count)| count)
            .sum(),
    }
}

/// `scanned` holds absolute paths. An entry is stale only when its file was part of this run; a partial run says nothing about the rest.
// Read by the merge in `write` and by the stale count, so both agree on what a run covered.
// oml-ignore: one-line-function
fn was_scanned(file: &Path, scanned: &[PathBuf]) -> bool {
    scanned.iter().any(|path| file.starts_with(path))
}
