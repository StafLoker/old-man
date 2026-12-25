//! Kotlin: what the checks read of its grammar, and what `file-order` knows of its files.

use crate::lang::ast::N;
use crate::lang::order::{Order, has_modifier};
use crate::lang::spec::{LangSpec, Language, ShapeSpec};
use ast_grep_language::SupportLang;

pub const KOTLIN: Language = Language {
    name: "kotlin",
    lang: SupportLang::Kotlin,
    prefix: "kt",
    extensions: &["kt", "kts"],
    rules: include_str!("../../../rules/kotlin.yml"),
    spec: LangSpec {
        functions: &["function_declaration", "anonymous_function"],
        decisions: &[
            "if_expression",
            "for_statement",
            "while_statement",
            "do_while_statement",
            "when_entry",
            "catch_block",
            "conjunction_expression",
            "disjunction_expression",
            "elvis_expression",
        ],
        binary_kind: "",
        short_circuit: &[],
        calls: &["call_expression"],
        name_kinds: &["simple_identifier"],
        default_marker: "",
    },
    shape: ShapeSpec {
        lists: &["statements"],
        locals: &["property_declaration"],
        declare_first: true,
        names: &["simple_identifier"],
    },
    order: &KotlinOrder,
};

/// The `private` modifier makes a function private; `const val` is a constant.
struct KotlinOrder;

impl Order for KotlinOrder {
    fn containers(&self) -> &'static [&'static str] {
        &["source_file", "class_body"]
    }

    fn functions(&self) -> &'static [&'static str] {
        &["function_declaration"]
    }

    fn is_private(&self, def: &N) -> bool {
        has_modifier(def, "private")
    }

    fn is_constant(&self, def: &N) -> bool {
        def.kind() == "property_declaration" && has_modifier(def, "const")
    }

    fn is_field(&self, def: &N) -> bool {
        def.kind() == "property_declaration"
    }
}
