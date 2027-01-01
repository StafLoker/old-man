//! What `file-order` asks of a language: the `Order` trait, and what the languages that share a modifier syntax read through it.

use super::ast::N;

/// What `file-order` asks of a language: a unit struct that implements `containers`, `functions`
/// and the predicates that apply; the defaults say "none". Per container, in the order written:
/// - a constant or a global variable after the first function or definition, and a constant after a
///   global variable, go first (only in a file or a scope), unless `stays` says they cannot;
/// - an attribute after the first function goes first (only in a class);
/// - the first public function after a private one is reported.
pub trait Order: Sync {
    /// Node kinds whose members are put in order: a file, a class body. A node with a `body` field
    /// (a Python class) holds them there.
    fn containers(&self) -> &'static [&'static str];

    fn functions(&self) -> &'static [&'static str];

    /// Node kinds, besides the file itself, whose constants go first too (a C++ namespace).
    fn scopes(&self) -> &'static [&'static str] {
        &[]
    }

    /// Node kinds that only hold members (an `#ifdef`, `extern "C"`, a template): their members are
    /// read as if they stood where the wrapper is.
    fn wrappers(&self) -> &'static [&'static str] {
        &[]
    }

    fn is_function(&self, def: &N) -> bool {
        self.functions().contains(&def.kind().as_ref())
    }

    /// Whether `def` is a definition, besides the functions, that the data of a file goes above: a
    /// type, a function bound to a name.
    fn is_definition(&self, _def: &N) -> bool {
        false
    }

    /// Whether `def` declares a variable of the file that can change.
    fn is_global(&self, _def: &N) -> bool {
        false
    }

    /// Whether a declaration has to stay below the definitions named in `above`: it uses one.
    fn stays(&self, def: &N, above: &[String]) -> bool {
        def.dfs().any(|node| {
            node.kind().contains("identifier") && above.iter().any(|name| name == &node.text())
        })
    }

    /// Whether a function is private, as the file itself says. Nothing is private by default.
    fn is_private(&self, _def: &N) -> bool {
        false
    }

    fn is_constant(&self, _def: &N) -> bool {
        false
    }

    fn is_field(&self, _def: &N) -> bool {
        false
    }
}

/// Whether the modifiers of `node` hold the word `word`. An annotation is not a modifier: the
/// `"private"` in `@SuppressWarnings("private")` is its argument.
pub(super) fn has_modifier(node: &N, word: &str) -> bool {
    node.children()
        .filter(|c| c.kind() == "modifiers")
        .any(|modifiers| {
            modifiers
                .children()
                .filter(|modifier| !modifier.kind().contains("annotation"))
                .any(|modifier| {
                    modifier
                        .text()
                        .split(|ch: char| !ch.is_alphanumeric())
                        .any(|found| found == word)
                })
        })
}
