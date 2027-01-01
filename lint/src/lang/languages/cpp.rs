//! C++: what the checks read of its grammar, and what `file-order` knows of its files.

use super::c;
use crate::lang::ast::N;
use crate::lang::order::Order;
use crate::lang::spec::{LangSpec, Language, SHORT_CIRCUIT};
use ast_grep_language::SupportLang;

pub const CPP: Language = Language {
    name: "cpp",
    lang: SupportLang::Cpp,
    prefix: "cpp",
    extensions: &["cpp", "cc", "cxx", "hpp", "hh", "hxx"],
    rules: include_str!("../../../rules/cpp.yml"),
    spec: LangSpec {
        functions: &["function_definition", "lambda_expression"],
        decisions: &[
            "if_statement",
            "for_statement",
            "for_range_loop",
            "while_statement",
            "do_statement",
            "case_statement",
            "catch_clause",
            "conditional_expression",
        ],
        binary_kind: "binary_expression",
        short_circuit: SHORT_CIRCUIT,
        calls: &["call_expression"],
        name_kinds: &[],
        default_marker: "default",
    },
    shape: c::SHAPE,
    order: &CppOrder,
};

/// A method under `private:`, or in a `class` before any section, is private. A namespace counts as
/// the top of a file for constants.
struct CppOrder;

impl Order for CppOrder {
    fn containers(&self) -> &'static [&'static str] {
        &[
            "translation_unit",
            "namespace_definition",
            "class_specifier",
            "struct_specifier",
        ]
    }

    fn functions(&self) -> &'static [&'static str] {
        &["function_definition", "field_declaration"]
    }

    fn scopes(&self) -> &'static [&'static str] {
        &["namespace_definition"]
    }

    fn wrappers(&self) -> &'static [&'static str] {
        c::WRAPPERS
    }

    fn is_function(&self, def: &N) -> bool {
        self.functions().contains(&def.kind().as_ref()) && is_cpp_function(def)
    }

    fn is_private(&self, def: &N) -> bool {
        in_private_section(def)
    }

    fn is_definition(&self, def: &N) -> bool {
        c::is_c_type(def) || matches!(def.kind().as_ref(), "class_specifier" | "alias_declaration")
    }

    fn is_constant(&self, def: &N) -> bool {
        c::is_c_constant(def)
    }

    fn is_global(&self, def: &N) -> bool {
        c::is_c_global(def)
    }

    fn is_field(&self, def: &N) -> bool {
        def.kind() == "field_declaration" && c::declared_name(def).is_none()
    }
}

/// A C++ method or free function. A constructor is an `identifier` inside a class, a destructor
/// and an operator have other names: none of them is ordered.
fn is_cpp_function(def: &N) -> bool {
    let in_class = def
        .parent()
        .is_some_and(|p| p.kind() == "field_declaration_list");

    c::declared_name(def).is_some_and(|name| match name.kind().as_ref() {
        "field_identifier" => true,
        "identifier" | "qualified_identifier" => !in_class,
        _ => false,
    })
}

/// Whether a member sits under `private:`, or in a `class` before any section. A `struct` starts public.
fn in_private_section(def: &N) -> bool {
    def.parent()
        .filter(|body| body.kind() == "field_declaration_list")
        .and_then(|body| body.parent())
        .is_some_and(|class| {
            def.prev_all()
                .find(|section| section.kind() == "access_specifier")
                .map_or(class.kind() == "class_specifier", |section| {
                    section.text().starts_with("private")
                })
        })
}
