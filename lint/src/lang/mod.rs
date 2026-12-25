//! What the linter knows about languages. `languages/` has one file per language with its grammar
//! knowledge; the rest are the contracts they fill: `spec` the types, `order` the trait, `registry`
//! the list, `ast` the generic tree helpers.

mod ast;
mod languages;
mod order;
mod registry;
mod spec;

pub use ast::{N, Tree, function_name, functions_of, members, walk};
pub use order::Order;
pub use registry::{LANGUAGES, base_check, find, for_path, strip_prefix};
pub use spec::{LangSpec, Language, ParsedFile, ShapeSpec};
