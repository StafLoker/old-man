//! What `file-order` asks of a language: the `Order` trait, and what the languages that share a modifier syntax read through it.

use super::ast::N;

/// What `file-order` asks of a language: a unit struct that implements `containers`, `functions`
/// and the predicates that apply; the defaults say "none". Per container, in the order written:
/// - a constant after the first function goes first (only in a file or a scope);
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
