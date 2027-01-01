//! Rust: what the checks read of its grammar, and what `file-order` knows of its files.

use crate::lang::ast::{N, function_name};
use crate::lang::order::Order;
use crate::lang::spec::{LangSpec, Language, SHORT_CIRCUIT, ShapeSpec};
use ast_grep_language::SupportLang;

pub const RUST: Language = Language {
    name: "rust",
    lang: SupportLang::Rust,
    prefix: "rust",
    extensions: &["rs"],
    rules: include_str!("../../../rules/rust.yml"),
    spec: LangSpec {
        functions: &["function_item", "closure_expression"],
        decisions: &[
            "if_expression",
            "for_expression",
            "while_expression",
            "loop_expression",
            "match_arm",
        ],
        binary_kind: "binary_expression",
        short_circuit: SHORT_CIRCUIT,
        calls: &["call_expression"],
        name_kinds: &[],
        default_marker: "",
    },
    shape: ShapeSpec {
        lists: &["block"],
        locals: &["let_declaration"],
        declare_first: true,
        names: &["identifier"],
    },
    order: &RustOrder,
};

/// A function without `pub` is private; `main` is called by the runtime.
struct RustOrder;

impl Order for RustOrder {
    fn containers(&self) -> &'static [&'static str] {
        &["source_file", "declaration_list"]
    }

    fn functions(&self) -> &'static [&'static str] {
        &["function_item"]
    }

    fn is_private(&self, def: &N) -> bool {
        function_name(def, &[]) != "main"
            && !def.children().any(|c| c.kind() == "visibility_modifier")
    }

    fn is_definition(&self, def: &N) -> bool {
        matches!(
            def.kind().as_ref(),
            "struct_item" | "enum_item" | "union_item" | "trait_item" | "type_item" | "impl_item"
        )
    }

    fn is_constant(&self, def: &N) -> bool {
        matches!(def.kind().as_ref(), "const_item" | "static_item") && !self.is_global(def)
    }

    fn is_global(&self, def: &N) -> bool {
        def.kind() == "static_item" && def.children().any(|c| c.kind() == "mutable_specifier")
    }
}
