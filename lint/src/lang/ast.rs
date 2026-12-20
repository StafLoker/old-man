use crate::lang::Language;
use ast_grep_core::tree_sitter::StrDoc;
use ast_grep_core::{AstGrep, Node};
use ast_grep_language::SupportLang;

/// The syntax tree of one file.
pub type Tree = AstGrep<StrDoc<SupportLang>>;

/// One node of a tree.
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

/// The name of a function, or `<anonymous>` when it has none.
pub fn function_name(func: &N) -> String {
    let by_field = func
        .field("name")
        .or_else(|| func.field("declarator").map(leaf_declarator));
    let named = by_field.or_else(|| func.children().find(|c| c.kind() == "simple_identifier"));
    named.map_or_else(|| "<anonymous>".to_string(), |n| n.text().to_string())
}

fn leaf_declarator<'r>(n: N<'r>) -> N<'r> {
    match n.field("declarator") {
        Some(inner) => leaf_declarator(inner),
        None => n,
    }
}

/// The named children of a container that are not comments.
pub fn members<'r>(container: &N<'r>) -> Vec<N<'r>> {
    container
        .children()
        .filter(|c| c.is_named() && !c.kind().contains("comment"))
        .collect()
}
