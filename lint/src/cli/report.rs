//! How findings and the summary are written, as text or as JSON.

use crate::config::options::Format;
use crate::error::LintError;
use crate::finding::Finding;
use crate::lang;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

const SUMMARY_FOLDERS: usize = 10;

pub fn findings(findings: &[Finding], errors: &[LintError], format: Format) -> String {
    match format {
        Format::Text => findings
            .iter()
            .map(|f| {
                format!(
                    "{}:{}: {}: {}\n",
                    f.path.display(),
                    f.line,
                    f.check,
                    f.message
                )
            })
            .collect(),
        Format::Json => pretty(json!({
            "findings": findings
                .iter()
                .map(|f| {
                    json!({
                        "path": f.path.display().to_string(),
                        "line": f.line,
                        "check": f.check,
                        "rule": f.rule(),
                        "symbol": f.symbol,
                        "language": lang::for_path(&f.path).map_or("", |known| known.name),
                        "message": f.message,
                    })
                })
                .collect::<Vec<_>>(),
            "errors": errors.iter().map(|e| e.to_string()).collect::<Vec<_>>(),
        })),
    }
}

// Called by every JSON answer, so it lives in one place.
// oml-ignore: one-line-function
pub fn pretty(value: serde_json::Value) -> String {
    format!("{value:#}\n")
}

pub fn summary(findings: &[Finding], format: Format) -> String {
    let by_check = tally(findings.iter().map(|f| f.check.clone()));
    let by_folder = tally(findings.iter().map(folder_of));
    let files = findings
        .iter()
        .map(|f| &f.path)
        .collect::<BTreeSet<_>>()
        .len();

    match format {
        Format::Json => pretty(json!({
            "findings": findings.len(),
            "files": files,
            "by_check": by_check.iter().cloned().collect::<BTreeMap<_, _>>(),
            "by_folder": by_folder.iter().cloned().collect::<BTreeMap<_, _>>(),
        })),
        Format::Text => format!(
            "{} findings in {files} files\n\n{}\n{}",
            findings.len(),
            table("check", &by_check, by_check.len()),
            table("folder", &by_folder, SUMMARY_FOLDERS)
        ),
    }
}

fn folder_of(finding: &Finding) -> String {
    match finding.path.parent().map(|p| p.display().to_string()) {
        Some(folder) if !folder.is_empty() => folder,
        _ => ".".to_string(),
    }
}

fn tally(keys: impl Iterator<Item = String>) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();

    for key in keys {
        *counts.entry(key).or_default() += 1;
    }
    let mut rows: Vec<_> = counts.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    rows
}

fn table(title: &str, rows: &[(String, usize)], limit: usize) -> String {
    let width = rows
        .iter()
        .take(limit)
        .map(|(k, _)| k.len())
        .max()
        .unwrap_or(0);
    let lines: String = rows
        .iter()
        .take(limit)
        .map(|(key, count)| format!("{key:<width$}  {count:>5}\n"))
        .collect();
    let more = rows.len().saturating_sub(limit);

    match more {
        0 => format!("{title}\n{lines}"),
        _ => format!("{title} (top {limit} of {})\n{lines}", rows.len()),
    }
}
