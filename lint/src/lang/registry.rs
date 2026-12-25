//! The list of languages and the lookups: by grammar, by file extension and by check id.

use super::languages::{c, cpp, go, java, js_ts, kotlin, python, rust};
use super::spec::Language;
use ast_grep_language::SupportLang;
use std::path::Path;

pub static LANGUAGES: [Language; 9] = [
    python::PYTHON,
    go::GO,
    js_ts::JAVASCRIPT,
    js_ts::TYPESCRIPT,
    kotlin::KOTLIN,
    rust::RUST,
    java::JAVA,
    c::C,
    cpp::CPP,
];

/// The language of a grammar, for code that holds a grammar and not a path.
// Called by the tests of every check to build a file.
// oml-ignore: one-line-function
pub fn find(lang: SupportLang) -> Option<&'static Language> {
    LANGUAGES.iter().find(|known| known.lang == lang)
}

pub fn for_path(path: &Path) -> Option<&'static Language> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

    LANGUAGES
        .iter()
        .find(|known| known.extensions.contains(&ext))
}

/// `rest` of an id that starts with `prefix`: `py-nested-if` with `py` gives `nested-if`.
// Read by `base_check` and by `Finding::is_named_in`, so the id rule lives in one place.
// oml-ignore: one-line-function
pub fn strip_prefix<'a>(id: &'a str, prefix: &str) -> Option<&'a str> {
    id.strip_prefix(prefix)?.strip_prefix('-')
}

/// The check an id names, with the language prefix taken off when it has one.
pub fn base_check(id: &str) -> &str {
    LANGUAGES
        .iter()
        .find_map(|known| strip_prefix(id, known.prefix))
        .unwrap_or(id)
}
