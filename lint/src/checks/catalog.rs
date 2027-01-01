//! The table `oml explain` prints: what each check is, why it exists, and a bad and a good example.

use super::{complexity, duplication, order, shape, style};
use crate::lang::LANGUAGES;
use crate::scan::suppress;

pub enum Scope {
    Every,
    /// Only the languages whose style puts the locals first.
    DeclareFirst,
}

impl Scope {
    pub fn languages(&self) -> Vec<&'static str> {
        LANGUAGES
            .iter()
            .filter(|l| match self {
                Scope::Every => true,
                Scope::DeclareFirst => l.shape.declare_first,
            })
            .map(|l| l.name)
            .collect()
    }
}

pub struct CheckInfo {
    pub id: &'static str,
    pub scope: Scope,
    pub summary: &'static str,
    pub parameters: &'static str,
    pub why: &'static str,
    pub bad: &'static str,
    pub good: &'static str,
}

pub const CHECKS: &[CheckInfo] = &[
    CheckInfo {
        id: style::BREAK_IN_LOOP,
        scope: Scope::Every,
        summary: "`break` inside a loop",
        parameters: "",
        why: "The loop header should say when the loop stops. A `break` hides a second exit in the body, so the reader has to read all of it to know.",
        bad: "for x in xs:\n    if x.ok:\n        found = x\n        break",
        good: "i = 0\nwhile i < len(xs) and found is None:\n    if xs[i].ok:\n        found = xs[i]\n    i += 1",
    },
    CheckInfo {
        id: style::RETURN_IN_LOOP,
        scope: Scope::Every,
        summary: "`return` inside a loop",
        parameters: "",
        why: "A function with one exit point is read once, from top to bottom. A `return` in a loop adds an exit the header does not show.",
        bad: "for x in xs:\n    if x == y:\n        return x\nreturn None",
        good: "i = 0\nwhile i < len(xs) and xs[i] != y:\n    i += 1\nreturn xs[i] if i < len(xs) else None",
    },
    CheckInfo {
        id: style::NESTED_IF,
        scope: Scope::Every,
        summary: "an `if` whose only content is another `if`, with no `else`",
        parameters: "",
        why: "Two conditions that must both hold are one condition. Nesting adds a level of indentation and no information.",
        bad: "if a:\n    if b:\n        run()",
        good: "if a and b:\n    run()",
    },
    CheckInfo {
        id: style::TOO_MANY_PARAMS,
        scope: Scope::Every,
        summary: "more parameters than `max-params` allows (5 or more by default)",
        parameters: "max-params (default 5)",
        why: "A call with many positional values is easy to get wrong and hard to read. Data that travels together should be one type.",
        bad: "def send(host, port, user, password, retries, timeout): ...",
        good: "def send(connection: Connection): ...",
    },
    CheckInfo {
        id: style::ONE_LINE_FUNCTION,
        scope: Scope::Every,
        summary: "a function whose body is one `return`",
        parameters: "",
        why: "A wrapper for one expression makes the reader jump to read what the expression already said. Methods of Rust and Go types and Go `New*` constructors are not flagged.",
        bad: "def total(order):\n    return order.items.sum()",
        good: "order.items.sum()   # where it is used",
    },
    CheckInfo {
        id: style::GLOBAL_STATE,
        scope: Scope::Every,
        summary: "mutable state at module or file scope (constants are fine)",
        parameters: "",
        why: "State anyone can change from anywhere makes every function depend on what ran before it. Keep the data in the scope that owns it and pass it in.",
        bad: "cache = {}\n\ndef get(k):\n    return cache.get(k)",
        good: "class Cache:\n    def __init__(self):\n        self.items = {}",
    },
    CheckInfo {
        id: style::GENERIC_ERROR,
        scope: Scope::Every,
        summary: "a generic error type: `raise Exception`, `throw new Error`, `errors.New`, `Box<dyn Error>`...",
        parameters: "",
        why: "A caller can only react differently to failures it can tell apart. One generic error forces a string comparison or a catch-all.",
        bad: "raise Exception(\"user not found\")",
        good: "raise UserNotFound(user_id)",
    },
    CheckInfo {
        id: shape::DECLARE_AT_TOP,
        scope: Scope::DeclareFirst,
        summary: "more than `max-locals` locals and one declared after the first statement of logic",
        parameters: "max-locals (default 3)",
        why: "The locals are the data the function works on. Declared together at the top, the reader sees the data before the logic, and a variable is declared once and reused.",
        bad: "func f() {\n\ta := 1\n\tdo()\n\tb := 2\n}",
        good: "func f() {\n\tvar a, b int\n\ta = 1\n\tdo()\n\tb = 2\n}",
    },
    CheckInfo {
        id: shape::SINGLE_USE_VARIABLE,
        scope: Scope::Every,
        summary: "a variable written once and only handed on in the next statement (`return x`, `y = x`)",
        parameters: "",
        why: "A variable written once and read on the next line adds a name and a line and says nothing the expression did not.",
        bad: "subtotal = order.items.sum()\nreturn subtotal",
        good: "return order.items.sum()",
    },
    CheckInfo {
        id: order::FILE_ORDER,
        scope: Scope::Every,
        summary: "a constant or a global declared after code, a constant after a global, an attribute after a method, or a public function after a private one",
        parameters: "",
        why: "A reader going top to bottom should meet the constants and the public surface first and the details after. A public member below the private ones is found by reading past them.",
        bad: "def _clean(x): ...\n\ndef load(path): ...",
        good: "def load(path): ...\n\ndef _clean(x): ...",
    },
    CheckInfo {
        id: suppress::UNUSED_IGNORE,
        scope: Scope::Every,
        summary: "an `oml-ignore` comment that names no check, or finds nothing on its line or the code below it",
        parameters: "",
        why: "A comment that silences nothing stays behind when the code changes, and then hides the next real finding that lands on that line.",
        bad: "# oml-ignore: return-in-loop\nvalue = compute()",
        good: "value = compute()",
    },
    CheckInfo {
        id: complexity::COMPLEXITY,
        scope: Scope::Every,
        summary: "a function with a cyclomatic complexity above the limit",
        parameters: "max-complexity (default 10)",
        why: "Every branch is a path the reader and the tests must cover. Past the limit the function does more than one thing.",
        bad: "a function with 12 independent branches",
        good: "split it where it changes what it is doing",
    },
    CheckInfo {
        id: duplication::DUPLICATION,
        scope: Scope::Every,
        summary: "two functions of the same language with the same structure",
        parameters: "dup-threshold (default 0.95), min-dup-lines (default 8)",
        why: "The same shape written twice is fixed twice, and one copy is forgotten.",
        bad: "two functions that differ only in a name or a constant",
        good: "one function that takes the difference as an argument",
    },
];

// Called from the config check and from `explain`, so it lives in one place.
// oml-ignore: one-line-function
pub fn find(id: &str) -> Option<&'static CheckInfo> {
    CHECKS.iter().find(|c| c.id == id)
}
