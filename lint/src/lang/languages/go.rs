//! Go: what the checks read of its grammar, and what `file-order` knows of its files.

use crate::lang::ast::{N, function_name};
use crate::lang::order::Order;
use crate::lang::spec::{LangSpec, Language, SHORT_CIRCUIT, ShapeSpec};
use ast_grep_language::SupportLang;

pub const GO: Language = Language {
    name: "go",
    lang: SupportLang::Go,
    prefix: "go",
    extensions: &["go"],
    rules: include_str!("../../../rules/go.yml"),
    spec: LangSpec {
        functions: &["function_declaration", "method_declaration", "func_literal"],
        decisions: &[
            "if_statement",
            "for_statement",
            "expression_case",
            "type_case",
            "communication_case",
        ],
        binary_kind: "binary_expression",
        short_circuit: SHORT_CIRCUIT,
        calls: &["call_expression"],
        name_kinds: &[],
        default_marker: "",
    },
    shape: ShapeSpec {
        lists: &["statement_list"],
        locals: &["short_var_declaration", "var_declaration"],
        declare_first: true,
        names: &["identifier"],
    },
    order: &GoOrder,
};

/// A lowercase first letter makes a function private; `main` and `init` are called by the runtime.
struct GoOrder;

impl Order for GoOrder {
    fn containers(&self) -> &'static [&'static str] {
        &["source_file"]
    }

    fn functions(&self) -> &'static [&'static str] {
        &["function_declaration", "method_declaration"]
    }

    fn is_private(&self, def: &N) -> bool {
        let name = function_name(def, &[]);

        !matches!(name.as_str(), "main" | "init")
            && name.chars().next().is_some_and(char::is_lowercase)
    }

    fn is_constant(&self, def: &N) -> bool {
        def.kind() == "const_declaration"
    }
}
