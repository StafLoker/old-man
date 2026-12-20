pub mod baseline;
pub mod changed;
pub mod paths;
pub mod suppress;

use crate::checks::{self, complexity, duplication, shape, style};
use crate::config::CONFIG_FILE;
use crate::config::options::Options;
use crate::error::LintError;
use crate::finding::Finding;
use crate::lang::{self, Language, ParsedFile};
use ast_grep_language::LanguageExt;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use rayon::prelude::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use suppress::{Directive, Directives};

/// A file the walk found and the language its extension names; it is read when it is scanned.
struct Source {
    path: PathBuf,
    language: &'static Language,
}

/// What one file gives: its findings, its `oml-ignore` comments and the shape of its functions.
struct Scanned {
    findings: Vec<Finding>,
    directives: Vec<Directive>,
    functions: Vec<duplication::FunctionPrint>,
}

pub fn run(opts: &Options) -> Result<(Vec<Finding>, Vec<LintError>), LintError> {
    let (sources, mut errors) = gather(opts)?;
    let checker = style::StyleChecker::new(opts.max_params)?;
    let scanners = checker.scanners();
    let overrides = override_matchers(opts)?;

    let results: Vec<Result<Scanned, LintError>> = sources
        .par_iter()
        .map(|source| read_file(source).map(|file| scan_file(opts, &scanners, &file)))
        .collect();
    let (mut findings, functions, directives) = merge(&sources, results, &mut errors);

    findings.extend(duplication::compare(&functions, opts.dup_threshold));
    findings = suppress::with_unused(&directives, findings, &opts.disable);
    findings
        .retain(|f| !is_disabled(opts, &overrides, f) && !suppress::is_suppressed(&directives, f));
    findings.sort_by(|a, b| (&a.path, a.line, &a.check).cmp(&(&b.path, b.line, &b.check)));
    Ok((findings, errors))
}

/// The files to check, after the ignore patterns and `--changed-since`, and the walk errors.
fn gather(opts: &Options) -> Result<(Vec<Source>, Vec<LintError>), LintError> {
    check_disabled(opts)?;
    let matcher = gitignore(opts, &opts.ignore)?;
    let (collected, errors) = collect_sources(opts, &matcher);

    Ok((only_changed(opts, collected)?, errors))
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

/// Every check that works on one file, from one parse.
fn scan_file(opts: &Options, scanners: &style::Scanners, file: &ParsedFile) -> Scanned {
    let root = file.language.lang.ast_grep(&file.source);
    let functions = lang::functions_of(file.language, &root);
    let mut findings = scanners.check(file, &root);

    findings.extend(shape::check(file, &functions, opts.max_locals));
    if opts.runs("complexity") {
        findings.extend(complexity::check(file, &functions, opts.max_complexity));
    }
    Scanned {
        findings,
        directives: suppress::directives_in(file, &root),
        functions: match opts.runs("duplication") {
            true => duplication::fingerprints(file, &functions, opts.min_dup_lines),
            false => Vec::new(),
        },
    }
}

/// A check is off for a finding when `disable` names it, or when an override that matches its path does.
fn is_disabled(opts: &Options, overrides: &[(Gitignore, Vec<String>)], finding: &Finding) -> bool {
    let in_override = || {
        let abs = paths::absolute(&finding.path);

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
        .map(|item| Ok((gitignore(opts, &item.paths)?, item.disable.clone())))
        .collect()
}

/// With `--changed-since`, only the files git says changed since the ref, plus the new ones.
fn only_changed(opts: &Options, files: Vec<Source>) -> Result<Vec<Source>, LintError> {
    match &opts.changed_since {
        None => Ok(files),
        Some(git_ref) => {
            let changed = changed::files_since(git_ref)?;

            Ok(files
                .into_iter()
                .filter(|f| changed.contains(&paths::real(&f.path)))
                .collect())
        }
    }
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

/// Patterns in `.gitignore` syntax, relative to the folder of the config.
fn gitignore(opts: &Options, patterns: &[String]) -> Result<Gitignore, LintError> {
    let config = opts.ignore_root.join(CONFIG_FILE);
    let mut builder = GitignoreBuilder::new(&opts.ignore_root);

    for pattern in patterns {
        builder
            .add_line(None, pattern)
            .map_err(|e| LintError::Config(config.clone(), e.to_string()))?;
    }
    builder
        .build()
        .map_err(|e| LintError::Config(config, e.to_string()))
}

/// A folder named on the command line is always walked; below it, what the config ignores is skipped.
fn is_own_code(entry: &ignore::DirEntry, matcher: &Gitignore, root: &Path) -> bool {
    let abs = paths::absolute(entry.path());

    entry.depth() == 0
        || !abs.starts_with(root)
        || !matcher
            .matched(&abs, entry.file_type().is_some_and(|kind| kind.is_dir()))
            .is_ignore()
}

/// Reads a file; a byte that is not UTF-8 becomes the replacement character.
fn read_file(source: &Source) -> Result<ParsedFile, LintError> {
    std::fs::read(&source.path)
        .map(|bytes| ParsedFile {
            path: source.path.clone(),
            language: source.language,
            source: String::from_utf8(bytes)
                .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()),
        })
        .map_err(|e| LintError::Read(source.path.clone(), e))
}

/// The walk of one path given on the command line.
fn walker(root: &Path, matcher: &Gitignore, ignore_root: &Path) -> ignore::Walk {
    let matcher = matcher.clone();
    let base = ignore_root.to_path_buf();

    ignore::WalkBuilder::new(root)
        .require_git(false)
        .filter_entry(move |e| is_own_code(e, &matcher, &base))
        .build()
}

/// The entry as a file to scan: a source file of a known language, not seen before under another name.
fn source_of(entry: &ignore::DirEntry, seen: &mut HashSet<PathBuf>) -> Option<Source> {
    lang::for_path(entry.path())
        .filter(|_| entry.path().is_file())
        .filter(|_| seen.insert(paths::real(entry.path())))
        .map(|language| Source {
            path: entry.path().to_path_buf(),
            language,
        })
}

fn collect_sources(opts: &Options, matcher: &Gitignore) -> (Vec<Source>, Vec<LintError>) {
    let mut sources = Vec::new();
    let mut errors = Vec::new();
    let mut seen = HashSet::new();

    for root in &opts.paths {
        for entry in walker(root, matcher, &opts.ignore_root) {
            match entry {
                Err(e) => errors.push(LintError::Walk(e.to_string())),
                Ok(e) => sources.extend(source_of(&e, &mut seen)),
            }
        }
    }
    sources.sort_by(|a, b| a.path.cmp(&b.path));
    (sources, errors)
}
