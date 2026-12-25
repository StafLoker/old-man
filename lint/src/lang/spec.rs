//! What a language definition is made of: the kinds its grammar uses, the `Language` that holds them, and a file read in one.

use super::order::Order;
use ast_grep_language::SupportLang;
use std::path::PathBuf;

pub const SHORT_CIRCUIT: &[&str] = &["&&", "||"];

/// What each grammar calls a function, a decision point and a call.
pub struct LangSpec {
    pub functions: &'static [&'static str],
    pub decisions: &'static [&'static str],
    pub binary_kind: &'static str,
    pub short_circuit: &'static [&'static str],
    pub calls: &'static [&'static str],
    /// Kinds of a child that names a function in a grammar that gives it no `name` field.
    pub name_kinds: &'static [&'static str],
    /// The kind a `default:` label starts with: it is not a branch. Empty where there is none.
    pub default_marker: &'static str,
}

/// Where each grammar keeps the statements of a block, and which of them declare a local.
pub struct ShapeSpec {
    pub lists: &'static [&'static str],
    pub locals: &'static [&'static str],
    pub declare_first: bool,
    /// Kinds of the node that is a plain name.
    pub names: &'static [&'static str],
}

/// Everything the linter knows about one language, in one place.
pub struct Language {
    pub name: &'static str,
    pub lang: SupportLang,
    /// The prefix of its rule ids (`py-return-in-loop`).
    pub prefix: &'static str,
    pub extensions: &'static [&'static str],
    pub rules: &'static str,
    pub spec: LangSpec,
    pub shape: ShapeSpec,
    pub order: &'static dyn Order,
}

pub struct ParsedFile {
    pub path: PathBuf,
    pub language: &'static Language,
    pub source: String,
}
