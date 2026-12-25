//! Generic helpers on syntax trees: walk, the functions of a file, their names and the members of a container. They name no grammar kind.

use crate::lang::Language;
use ast_grep_core::tree_sitter::StrDoc;
use ast_grep_core::{AstGrep, Node};
use ast_grep_language::SupportLang;

pub type Tree = AstGrep<StrDoc<SupportLang>>;

pub type N<'r> = Node<'r, StrDoc<SupportLang>>;

/// Visits `start` and everything below it; `descend` says whether to go inside a node.
pub fn walk<'r>(start: N<'r>, mut descend: impl FnMut(&N<'r>) -> bool) {
    let mut stack = vec![start];

    while let Some(n) = stack.pop() {
        if descend(&n) {
            stack.extend(n.children());
        }
    }
}

/// The functions of a file. Found once per file and handed to every check that needs them.
pub fn functions_of<'r>(language: &Language, root: &'r Tree) -> Vec<N<'r>> {
    let mut found = Vec::new();

    walk(root.root(), |n| {
        if language.spec.functions.contains(&n.kind().as_ref()) {
            found.push(n.clone());
        }
        true
    });
    found
}

/// The name of a function, or `<anonymous>` when it has none. A grammar with no `name` field says
/// in `name_kinds` which child holds it.
pub fn function_name(func: &N, name_kinds: &[&str]) -> String {
    let by_field = func
        .field("name")
        .or_else(|| func.field("declarator").map(leaf_declarator));
    let named = by_field.or_else(|| {
        func.children()
            .find(|c| name_kinds.contains(&c.kind().as_ref()))
    });
    named.map_or_else(|| "<anonymous>".to_string(), |n| n.text().to_string())
}

/// The named children of a container that are not comments.
pub fn members<'r>(container: &N<'r>) -> Vec<N<'r>> {
    container
        .children()
        .filter(|c| c.is_named() && !c.kind().contains("comment"))
        .collect()
}

/// The declarator inside a declarator: a field in most grammars, a child in a C++ reference
/// (`&name`), which names none.
pub fn inner_declarator<'r>(n: &N<'r>) -> Option<N<'r>> {
    n.field("declarator").or_else(|| {
        n.children()
            .find(|c| c.is_named() && c.kind().ends_with("declarator"))
    })
}

fn leaf_declarator<'r>(n: N<'r>) -> N<'r> {
    match inner_declarator(&n) {
        Some(inner) => leaf_declarator(inner),
        None => n,
    }
}
