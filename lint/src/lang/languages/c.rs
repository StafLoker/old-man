//! C: what the checks read of its grammar, and what `file-order` knows of its files.

use crate::lang::ast::{N, inner_declarator};
use crate::lang::order::Order;
use crate::lang::spec::{LangSpec, Language, SHORT_CIRCUIT, ShapeSpec};
use ast_grep_language::SupportLang;

/// Node kinds of the C family that only hold members.
pub(super) const WRAPPERS: &[&str] = &[
    "preproc_if",
    "preproc_ifdef",
    "preproc_else",
    "preproc_elif",
    "linkage_specification",
    "template_declaration",
];

pub(super) const SHAPE: ShapeSpec = ShapeSpec {
    lists: &["compound_statement"],
    locals: &["declaration"],
    declare_first: true,
    names: &["identifier"],
};

pub const C: Language = Language {
    name: "c",
    lang: SupportLang::C,
    prefix: "c",
    extensions: &["c", "h"],
    rules: include_str!("../../../rules/c.yml"),
    spec: LangSpec {
        functions: &["function_definition"],
        decisions: &[
            "if_statement",
            "for_statement",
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
    shape: SHAPE,
    order: &COrder,
};

/// Only the constants are ordered: C defines each function before its callers, so the order of its
/// functions says nothing about what is public.
struct COrder;

impl Order for COrder {
    fn containers(&self) -> &'static [&'static str] {
        &["translation_unit"]
    }

    fn functions(&self) -> &'static [&'static str] {
        &["function_definition"]
    }

    fn wrappers(&self) -> &'static [&'static str] {
        WRAPPERS
    }

    fn is_definition(&self, def: &N) -> bool {
        is_c_type(def)
    }

    fn is_constant(&self, def: &N) -> bool {
        is_c_constant(def)
    }

    fn is_global(&self, def: &N) -> bool {
        is_c_global(def)
    }
}

/// The name a C or C++ definition or member declaration gives to the function it declares; none
/// when it declares data.
pub(super) fn declared_name<'r>(def: &N<'r>) -> Option<N<'r>> {
    let mut declarator = inner_declarator(def);

    while declarator
        .as_ref()
        .is_some_and(|d| d.kind() != "function_declarator")
    {
        declarator = declarator.and_then(|d| inner_declarator(&d));
    }
    declarator.and_then(|d| d.field("declarator"))
}

pub(super) fn is_c_type(def: &N) -> bool {
    matches!(
        def.kind().as_ref(),
        "type_definition" | "struct_specifier" | "union_specifier" | "enum_specifier"
    )
}

/// A variable the file owns: not a constant, a prototype or an `extern` declaration.
pub(super) fn is_c_global(def: &N) -> bool {
    def.kind() == "declaration"
        && declared_name(def).is_none()
        && !is_c_constant(def)
        && !def
            .children()
            .any(|c| c.kind() == "storage_class_specifier" && c.text() == "extern")
}

pub(super) fn is_c_constant(def: &N) -> bool {
    let kind = def.kind();

    kind == "preproc_def"
        || (kind == "declaration"
            && declared_name(def).is_none()
            && def
                .children()
                .filter(|c| c.kind() == "type_qualifier")
                .any(|c| c.text() == "const" || c.text() == "constexpr"))
}
