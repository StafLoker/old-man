use ast_grep_language::SupportLang;
use std::path::Path;

/// What each grammar calls a function, a decision point and a call.
pub struct LangSpec {
    pub functions: &'static [&'static str],
    pub decisions: &'static [&'static str],
    pub binary_kind: &'static str,
    pub short_circuit: &'static [&'static str],
    pub calls: &'static [&'static str],
}

/// Where each grammar keeps the statements of a block, and which of them declare a local.
pub struct ShapeSpec {
    pub lists: &'static [&'static str],
    pub locals: &'static [&'static str],
    pub declare_first: bool,
}

/// Everything the linter knows about one language, in one place.
pub struct Language {
    pub name: &'static str,
    pub lang: SupportLang,
    /// The prefix of its rule ids (`py-return-in-loop`).
    pub prefix: &'static str,
    pub extensions: &'static [&'static str],
    /// The text of its rules file.
    pub rules: &'static str,
    pub spec: LangSpec,
    pub shape: ShapeSpec,
}

const SHORT_CIRCUIT: &[&str] = &["&&", "||"];

const PYTHON: LangSpec = LangSpec {
    functions: &["function_definition"],
    decisions: &[
        "if_statement",
        "elif_clause",
        "for_statement",
        "while_statement",
        "except_clause",
        "conditional_expression",
        "boolean_operator",
        "case_clause",
        "for_in_clause",
        "if_clause",
    ],
    binary_kind: "",
    short_circuit: &[],
    calls: &["call"],
};

const GO: LangSpec = LangSpec {
    functions: &["function_declaration", "method_declaration", "func_literal"],
    decisions: &[
        "if_statement",
        "for_statement",
        "expression_case",
        "type_case",
        "communication_case",
    ],
    binary_kind: "binary_expression",
    short_circuit: SHORT_CIRCUIT,
    calls: &["call_expression"],
};

const JS_LIKE: LangSpec = LangSpec {
    functions: &[
        "function_declaration",
        "function_expression",
        "generator_function_declaration",
        "method_definition",
        "arrow_function",
    ],
    decisions: &[
        "if_statement",
        "for_statement",
        "for_in_statement",
        "while_statement",
        "do_statement",
        "switch_case",
        "catch_clause",
        "ternary_expression",
    ],
    binary_kind: "binary_expression",
    short_circuit: &["&&", "||", "??"],
    calls: &["call_expression"],
};

const KOTLIN: LangSpec = LangSpec {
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
};

const RUST: LangSpec = LangSpec {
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
};

const JAVA: LangSpec = LangSpec {
    functions: &[
        "method_declaration",
        "constructor_declaration",
        "lambda_expression",
    ],
    decisions: &[
        "if_statement",
        "for_statement",
        "enhanced_for_statement",
        "while_statement",
        "do_statement",
        "switch_label",
        "catch_clause",
        "ternary_expression",
    ],
    binary_kind: "binary_expression",
    short_circuit: SHORT_CIRCUIT,
    calls: &["method_invocation"],
};

const C: LangSpec = LangSpec {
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
};

const CPP: LangSpec = LangSpec {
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
};

const C_LIKE_SHAPE: ShapeSpec = ShapeSpec {
    lists: &["compound_statement"],
    locals: &["declaration"],
    declare_first: true,
};

const GO_SHAPE: ShapeSpec = ShapeSpec {
    lists: &["statement_list"],
    locals: &["short_var_declaration", "var_declaration"],
    declare_first: true,
};

const RUST_SHAPE: ShapeSpec = ShapeSpec {
    lists: &["block"],
    locals: &["let_declaration"],
    declare_first: true,
};

const KOTLIN_SHAPE: ShapeSpec = ShapeSpec {
    lists: &["statements"],
    locals: &["property_declaration"],
    declare_first: true,
};

const PYTHON_SHAPE: ShapeSpec = ShapeSpec {
    lists: &["block"],
    locals: &["expression_statement"],
    declare_first: false,
};

const JS_LIKE_SHAPE: ShapeSpec = ShapeSpec {
    lists: &["statement_block"],
    locals: &["lexical_declaration"],
    declare_first: false,
};

const JAVA_SHAPE: ShapeSpec = ShapeSpec {
    lists: &["block"],
    locals: &["local_variable_declaration"],
    declare_first: false,
};

pub static LANGUAGES: [Language; 9] = [
    Language {
        name: "python",
        lang: SupportLang::Python,
        prefix: "py",
        extensions: &["py"],
        rules: include_str!("../../rules/python.yml"),
        spec: PYTHON,
        shape: PYTHON_SHAPE,
    },
    Language {
        name: "go",
        lang: SupportLang::Go,
        prefix: "go",
        extensions: &["go"],
        rules: include_str!("../../rules/go.yml"),
        spec: GO,
        shape: GO_SHAPE,
    },
    Language {
        name: "javascript",
        lang: SupportLang::JavaScript,
        prefix: "js",
        extensions: &["js", "mjs", "cjs", "jsx"],
        rules: include_str!("../../rules/javascript.yml"),
        spec: JS_LIKE,
        shape: JS_LIKE_SHAPE,
    },
    Language {
        name: "typescript",
        lang: SupportLang::TypeScript,
        prefix: "typescript",
        extensions: &["ts", "mts", "cts"],
        rules: include_str!("../../rules/typescript.yml"),
        spec: JS_LIKE,
        shape: JS_LIKE_SHAPE,
    },
    Language {
        name: "kotlin",
        lang: SupportLang::Kotlin,
        prefix: "kt",
        extensions: &["kt", "kts"],
        rules: include_str!("../../rules/kotlin.yml"),
        spec: KOTLIN,
        shape: KOTLIN_SHAPE,
    },
    Language {
        name: "rust",
        lang: SupportLang::Rust,
        prefix: "rust",
        extensions: &["rs"],
        rules: include_str!("../../rules/rust.yml"),
        spec: RUST,
        shape: RUST_SHAPE,
    },
    Language {
        name: "java",
        lang: SupportLang::Java,
        prefix: "java",
        extensions: &["java"],
        rules: include_str!("../../rules/java.yml"),
        spec: JAVA,
        shape: JAVA_SHAPE,
    },
    Language {
        name: "c",
        lang: SupportLang::C,
        prefix: "c",
        extensions: &["c", "h"],
        rules: include_str!("../../rules/c.yml"),
        spec: C,
        shape: C_LIKE_SHAPE,
    },
    Language {
        name: "cpp",
        lang: SupportLang::Cpp,
        prefix: "cpp",
        extensions: &["cpp", "cc", "cxx", "hpp", "hh", "hxx"],
        rules: include_str!("../../rules/cpp.yml"),
        spec: CPP,
        shape: C_LIKE_SHAPE,
    },
];

/// The language of a grammar, for code that holds a grammar and not a path.
// Called by the tests of every check to build a file.
// oml-ignore: one-line-function
pub fn find(lang: SupportLang) -> Option<&'static Language> {
    LANGUAGES.iter().find(|known| known.lang == lang)
}

/// The language of a file, from its extension.
pub fn for_path(path: &Path) -> Option<&'static Language> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

    LANGUAGES
        .iter()
        .find(|known| known.extensions.contains(&ext))
}

/// `rest` of an id that starts with `prefix`: `py-nested-if` with `py` gives `nested-if`.
// Read by `base_check` and by `Finding::is_named_in`, so the id rule lives in one place.
// oml-ignore: one-line-function
pub fn strip_prefix<'a>(id: &'a str, prefix: &str) -> Option<&'a str> {
    id.strip_prefix(prefix)?.strip_prefix('-')
}

/// The check an id names, with the language prefix taken off when it has one.
pub fn base_check(id: &str) -> &str {
    LANGUAGES
        .iter()
        .find_map(|known| strip_prefix(id, known.prefix))
        .unwrap_or(id)
}
