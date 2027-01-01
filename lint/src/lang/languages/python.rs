//! Python: what the checks read of its grammar, and what `file-order` knows of its files.

use crate::lang::ast::{N, function_name};
use crate::lang::order::Order;
use crate::lang::spec::{LangSpec, Language, ShapeSpec};
use ast_grep_language::SupportLang;

pub const PYTHON: Language = Language {
    name: "python",
    lang: SupportLang::Python,
    prefix: "py",
    extensions: &["py"],
    rules: include_str!("../../../rules/python.yml"),
    spec: LangSpec {
        functions: &["function_definition"],
        decisions: &[
            "if_statement",
            "elif_clause",
            "for_statement",
            "while_statement",
            "except_clause",
            "conditional_expression",
            "boolean_operator",
            "case_clause",
            "for_in_clause",
            "if_clause",
        ],
        binary_kind: "",
        short_circuit: &[],
        calls: &["call"],
        name_kinds: &[],
        default_marker: "",
    },
    shape: ShapeSpec {
        lists: &["block"],
        locals: &["expression_statement"],
        declare_first: false,
        names: &["identifier"],
    },
    order: &PythonOrder,
};

/// A leading `_` makes a function private; the dunder names are contract.
struct PythonOrder;

impl Order for PythonOrder {
    fn containers(&self) -> &'static [&'static str] {
        &["module", "class_definition"]
    }

    fn functions(&self) -> &'static [&'static str] {
        &["function_definition"]
    }

    fn is_private(&self, def: &N) -> bool {
        let name = function_name(def, &[]);

        name.starts_with('_') && !(name.starts_with("__") && name.ends_with("__"))
    }

    fn is_definition(&self, def: &N) -> bool {
        def.kind() == "class_definition"
    }

    fn is_constant(&self, def: &N) -> bool {
        assigned_name(def).is_some_and(|name| {
            name.chars().any(|c| c.is_ascii_uppercase())
                && name
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        })
    }

    /// A lowercase name; `__all__` and the other dunders are contract.
    fn is_global(&self, def: &N) -> bool {
        assigned_name(def).is_some_and(|name| {
            name.trim_start_matches('_')
                .starts_with(|c: char| c.is_ascii_lowercase())
                && !name.starts_with("__")
        })
    }
}

/// The plain name a statement assigns, if it is an assignment to one.
fn assigned_name(def: &N) -> Option<String> {
    def.children()
        .find(|c| c.kind() == "assignment")
        .filter(|_| def.kind() == "expression_statement")
        .and_then(|assignment| assignment.field("left"))
        .filter(|name| name.kind() == "identifier")
        .map(|name| name.text().to_string())
}
