//! Which files a run reads: the walk under the paths given, the ignore patterns, and the forms of a path that let two spellings of one file meet.

use super::changed;
use crate::config::CONFIG_FILE;
use crate::config::options::Options;
use crate::error::LintError;
use crate::lang::{self, Language, ParsedFile};
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub(super) struct Source {
    pub(super) path: PathBuf,
    pub(super) language: &'static Language,
}

pub(super) fn gather(opts: &Options) -> Result<(Vec<Source>, Vec<LintError>), LintError> {
    let matcher = gitignore(opts, &opts.ignore)?;
    let (collected, errors) = collect_sources(opts, &matcher);

    Ok((only_changed(opts, collected)?, errors))
}

/// Reads a file; a byte that is not UTF-8 becomes the replacement character.
pub(super) fn read_file(source: &Source) -> Result<ParsedFile, LintError> {
    std::fs::read(&source.path)
        .map(|bytes| ParsedFile {
            path: source.path.clone(),
            language: source.language,
            source: String::from_utf8(bytes)
                .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()),
        })
        .map_err(|e| LintError::Read(source.path.clone(), e))
}

/// Patterns in `.gitignore` syntax, relative to the folder of the config.
pub(super) fn gitignore(opts: &Options, patterns: &[String]) -> Result<Gitignore, LintError> {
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

/// The path with symlinks resolved, or its absolute form when it does not exist; git reports files this way.
// Used by the scan and by git's changed files, so both sides spell a path alike.
// oml-ignore: one-line-function
pub fn real(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| absolute(path))
}

/// The absolute form of a path, or the path itself when the working folder is unknown.
// Used wherever two spellings of one file must meet: the scan, the baseline and the config.
// oml-ignore: one-line-function
pub fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

fn only_changed(opts: &Options, files: Vec<Source>) -> Result<Vec<Source>, LintError> {
    match &opts.changed_since {
        None => Ok(files),
        Some(git_ref) => {
            let changed = changed::files_since(git_ref)?;

            Ok(files
                .into_iter()
                .filter(|f| changed.contains(&real(&f.path)))
                .collect())
        }
    }
}

/// A folder named on the command line is always walked; below it, what the config ignores is skipped.
fn is_own_code(entry: &ignore::DirEntry, matcher: &Gitignore, root: &Path) -> bool {
    let abs = absolute(entry.path());

    entry.depth() == 0
        || !abs.starts_with(root)
        || !matcher
            .matched(&abs, entry.file_type().is_some_and(|kind| kind.is_dir()))
            .is_ignore()
}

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
        .filter(|_| seen.insert(real(entry.path())))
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
