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

/// `private` or `#name` makes a method private. A top-level function is public by `export`, so at
/// the top of a file only the data is ordered: `const`, then `let` and `var`.
struct JsLikeOrder;

impl Order for JsLikeOrder {
    fn containers(&self) -> &'static [&'static str] {
        &["program", "class_body"]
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

    fn is_definition(&self, def: &N) -> bool {
        matches!(
            def.kind().as_ref(),
            "function_declaration"
                | "generator_function_declaration"
                | "class_declaration"
                | "abstract_class_declaration"
                | "interface_declaration"
                | "type_alias_declaration"
                | "enum_declaration"
        ) || binds_a_function(def)
    }

    fn is_constant(&self, def: &N) -> bool {
        def.kind() == "lexical_declaration"
            && def.text().starts_with("const")
            && !binds_a_function(def)
    }

    fn is_global(&self, def: &N) -> bool {
        def.kind() == "variable_declaration"
            || (def.kind() == "lexical_declaration" && def.text().starts_with("let"))
    }

    fn is_field(&self, def: &N) -> bool {
        matches!(
            def.kind().as_ref(),
            "public_field_definition" | "field_definition"
        )
    }
}

/// `const load = () => {}`: a function, though it is declared like data.
fn binds_a_function(def: &N) -> bool {
    def.children()
        .filter_map(|declarator| declarator.field("value"))
        .any(|value| {
            matches!(
                value.kind().as_ref(),
                "arrow_function" | "function_expression"
            )
        })
}
