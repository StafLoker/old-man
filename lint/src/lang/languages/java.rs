//! Java: what the checks read of its grammar, and what `file-order` knows of its files.

use crate::lang::ast::N;
use crate::lang::order::{Order, has_modifier};
use crate::lang::spec::{LangSpec, Language, SHORT_CIRCUIT, ShapeSpec};
use ast_grep_language::SupportLang;

pub const JAVA: Language = Language {
    name: "java",
    lang: SupportLang::Java,
    prefix: "java",
    extensions: &["java"],
    rules: include_str!("../../../rules/java.yml"),
    spec: LangSpec {
        functions: &[
            "method_declaration",
            "constructor_declaration",
            "lambda_expression",
        ],
        decisions: &[
            "if_statement",
            "for_statement",
            "enhanced_for_statement",
            "while_statement",
            "do_statement",
            "switch_label",
            "catch_clause",
            "ternary_expression",
        ],
        binary_kind: "binary_expression",
        short_circuit: SHORT_CIRCUIT,
        calls: &["method_invocation"],
        name_kinds: &[],
        default_marker: "default",
    },
    shape: ShapeSpec {
        lists: &["block"],
        locals: &["local_variable_declaration"],
        declare_first: false,
        names: &["identifier"],
    },
    order: &JavaOrder,
};

/// The `private` modifier makes a method private. Constructors are not ordered.
struct JavaOrder;

impl Order for JavaOrder {
    fn containers(&self) -> &'static [&'static str] {
        &["class_body", "interface_body", "enum_body_declarations"]
    }

    fn functions(&self) -> &'static [&'static str] {
        &["method_declaration"]
    }

    fn is_private(&self, def: &N) -> bool {
        has_modifier(def, "private")
    }

    fn is_field(&self, def: &N) -> bool {
        def.kind() == "field_declaration"
    }
}
