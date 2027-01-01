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

/// The `private` modifier makes a function private; a `val` with no getter is a constant.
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

    fn is_definition(&self, def: &N) -> bool {
        matches!(
            def.kind().as_ref(),
            "class_declaration" | "object_declaration" | "type_alias"
        )
    }

    fn is_constant(&self, def: &N) -> bool {
        def.kind() == "property_declaration" && keyword(def).as_deref() == Some("val")
    }

    fn is_global(&self, def: &N) -> bool {
        def.kind() == "property_declaration" && keyword(def).as_deref() == Some("var")
    }

    fn is_field(&self, def: &N) -> bool {
        def.kind() == "property_declaration"
    }
}

/// `val` or `var`; none for a property computed by a getter, which is read like a function.
fn keyword(def: &N) -> Option<String> {
    let computed = def.children().any(|c| c.kind() == "getter")
        || def.next().is_some_and(|next| next.kind() == "getter");

    def.dfs()
        .map(|node| node.text().to_string())
        .find(|text| text == "val" || text == "var")
        .filter(|_| !computed)
}
