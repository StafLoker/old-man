//! JavaScript and TypeScript: one grammar knowledge for both, since the checks read them alike.

use crate::lang::ast::N;
use crate::lang::order::Order;
use crate::lang::spec::{LangSpec, Language, ShapeSpec};
use ast_grep_language::SupportLang;

const SPEC: LangSpec = LangSpec {
    functions: &[
        "function_declaration",
        "function_expression",
        "generator_function_declaration",
        "method_definition",
        "arrow_function",
    ],
    decisions: &[
        "if_statement",
        "for_statement",
        "for_in_statement",
        "while_statement",
        "do_statement",
        "switch_case",
        "catch_clause",
        "ternary_expression",
    ],
    binary_kind: "binary_expression",
    short_circuit: &["&&", "||", "??"],
    calls: &["call_expression"],
    name_kinds: &[],
    default_marker: "default",
};

const SHAPE: ShapeSpec = ShapeSpec {
    lists: &["statement_block"],
    locals: &["lexical_declaration"],
    declare_first: false,
    names: &[
        "identifier",
        "shorthand_property_identifier",
        "shorthand_property_identifier_pattern",
    ],
};

pub const JAVASCRIPT: Language = Language {
    name: "javascript",
    lang: SupportLang::JavaScript,
    prefix: "js",
    extensions: &["js", "mjs", "cjs", "jsx"],
    rules: include_str!("../../../rules/javascript.yml"),
    spec: SPEC,
    shape: SHAPE,
    order: &JsLikeOrder,
};

pub const TYPESCRIPT: Language = Language {
    name: "typescript",
    lang: SupportLang::TypeScript,
    prefix: "typescript",
    extensions: &["ts", "mts", "cts"],
    rules: include_str!("../../../rules/typescript.yml"),
    spec: SPEC,
    shape: SHAPE,
    order: &JsLikeOrder,
};

/// `private` or `#name` makes a method private. Only class bodies are read: a top-level function
/// is public by `export`.
struct JsLikeOrder;

impl Order for JsLikeOrder {
    fn containers(&self) -> &'static [&'static str] {
        &["class_body"]
    }

    fn functions(&self) -> &'static [&'static str] {
        &["method_definition"]
    }

    fn is_private(&self, def: &N) -> bool {
        def.children()
            .any(|c| c.kind() == "accessibility_modifier" && c.text() == "private")
            || def
                .field("name")
                .is_some_and(|name| name.kind() == "private_property_identifier")
    }

    fn is_field(&self, def: &N) -> bool {
        matches!(
            def.kind().as_ref(),
            "public_field_definition" | "field_definition"
        )
    }
}
