//! One run over the files: gather them, scan each in parallel, and apply `disable` and the overrides.

use super::files::{self, Source};
use super::suppress::{self, Directive, Directives};
use crate::checks::{self, complexity, duplication, order, shape, style};
use crate::config::CONFIG_FILE;
use crate::config::options::Options;
use crate::error::LintError;
use crate::finding::Finding;
use crate::lang::{self, ParsedFile};
use ast_grep_language::LanguageExt;
use ignore::gitignore::Gitignore;
use rayon::prelude::*;

struct Scanned {
    findings: Vec<Finding>,
    directives: Vec<Directive>,
    functions: Vec<duplication::FunctionPrint>,
}

pub fn run(opts: &Options) -> Result<(Vec<Finding>, Vec<LintError>), LintError> {
    check_disabled(opts)?;
    scan_all(opts)
}

fn scan_all(opts: &Options) -> Result<(Vec<Finding>, Vec<LintError>), LintError> {
    let (sources, mut errors) = files::gather(opts)?;
    let checker = style::StyleChecker::new(opts.max_params)?;
    let scanners = checker.scanners();
    let overrides = override_matchers(opts)?;

    let results: Vec<Result<Scanned, LintError>> = sources
        .par_iter()
        .map(|source| files::read_file(source).map(|file| scan_file(opts, &scanners, &file)))
        .collect();
    let (mut findings, functions, directives) = merge(&sources, results, &mut errors);

    findings.extend(duplication::compare(&functions, opts.dup_threshold));
    findings = suppress::with_unused(&directives, findings, &opts.disable);
    findings
        .retain(|f| !is_disabled(opts, &overrides, f) && !suppress::is_suppressed(&directives, f));
    findings.sort_by(|a, b| (&a.path, a.line, &a.check).cmp(&(&b.path, b.line, &b.check)));
    Ok((findings, errors))
}

/// The results of all files as one: findings, function shapes, and the comments by path.
/// A file that could not be read adds its error to `errors` and gives nothing else.
fn merge<'s>(
    sources: &'s [Source],
    results: Vec<Result<Scanned, LintError>>,
    errors: &mut Vec<LintError>,
) -> (
    Vec<Finding>,
    Vec<duplication::FunctionPrint>,
    Directives<'s>,
) {
    let mut findings = Vec::new();
    let mut functions = Vec::new();
    let mut directives = Directives::new();

    for (source, result) in sources.iter().zip(results) {
        match result {
            Err(error) => errors.push(error),
            Ok(one) => {
                findings.extend(one.findings);
                functions.extend(one.functions);
                if !one.directives.is_empty() {
                    directives.insert(source.path.as_path(), one.directives);
                }
            }
        }
    }
    (findings, functions, directives)
}

fn scan_file(opts: &Options, scanners: &style::Scanners, file: &ParsedFile) -> Scanned {
    let root = file.language.lang.ast_grep(&file.source);
    let functions = lang::functions_of(file.language, &root);
    let mut findings = scanners.check(file, &root);

    if opts.runs(&shape::CHECKS) {
        findings.extend(shape::check(file, &functions, opts.max_locals));
    }
    if opts.runs(&order::CHECKS) {
        findings.extend(order::check(file, &root));
    }
    if opts.runs(&complexity::CHECKS) {
        findings.extend(complexity::check(file, &functions, opts.max_complexity));
    }
    Scanned {
        findings,
        directives: suppress::directives_in(file, &root),
        functions: match opts.runs(&duplication::CHECKS) {
            true => duplication::fingerprints(file, &functions, opts.min_dup_lines),
            false => Vec::new(),
        },
    }
}

/// A check is off for a finding when `disable` names it, or when an override that matches its path does.
fn is_disabled(opts: &Options, overrides: &[(Gitignore, Vec<String>)], finding: &Finding) -> bool {
    let in_override = || {
        let abs = files::absolute(&finding.path);

        overrides.iter().any(|(matcher, disable)| {
            abs.starts_with(&opts.ignore_root)
                && matcher.matched_path_or_any_parents(&abs, false).is_ignore()
                && finding.is_named_in(disable)
        })
    };

    finding.is_named_in(&opts.disable) || (!overrides.is_empty() && in_override())
}

fn override_matchers(opts: &Options) -> Result<Vec<(Gitignore, Vec<String>)>, LintError> {
    opts.overrides
        .iter()
        .map(|item| Ok((files::gitignore(opts, &item.paths)?, item.disable.clone())))
        .collect()
}

/// A check named in `disable` that does not exist is an error, so a typo does not leave a check on.
fn check_disabled(opts: &Options) -> Result<(), LintError> {
    let mut named: Vec<&String> = opts.disable.iter().collect();
    named.extend(opts.overrides.iter().flat_map(|o| o.disable.iter()));
    let unknown = named
        .into_iter()
        .find(|id| checks::find(lang::base_check(id)).is_none());

    match unknown {
        Some(id) => Err(LintError::Config(
            opts.ignore_root.join(CONFIG_FILE),
            format!("unknown check `{id}` in disable"),
        )),
        None => Ok(()),
    }
}
