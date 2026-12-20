mod ast;
mod table;

pub use ast::{N, Tree, function_name, functions_of, members, walk};
pub use table::{
    LANGUAGES, LangSpec, Language, ShapeSpec, base_check, find, for_path, strip_prefix,
};

use std::path::PathBuf;

/// A source file read from disk, with the language its extension names.
pub struct ParsedFile {
    pub path: PathBuf,
    pub language: &'static Language,
    pub source: String,
}
