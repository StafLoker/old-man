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

    fn is_constant(&self, def: &N) -> bool {
        is_upper_assignment(def)
    }
}

fn is_upper_assignment(def: &N) -> bool {
    def.kind() == "expression_statement"
        && def
            .children()
            .find(|c| c.kind() == "assignment")
            .and_then(|assignment| assignment.field("left"))
            .is_some_and(|name| {
                name.kind() == "identifier"
                    && name.text().chars().any(|c| c.is_ascii_uppercase())
                    && name
                        .text()
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            })
}
