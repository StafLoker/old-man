use ast_grep_language::{LanguageExt, SupportLang};
use oml::checks::shape;
use oml::lang::find;
use oml::lang::{ParsedFile, functions_of};
use std::path::PathBuf;

fn checks(lang: SupportLang, source: &str) -> Vec<String> {
    let file = ParsedFile {
        path: PathBuf::from("t"),
        language: find(lang).unwrap(),
        source: source.to_string(),
    };
    let root = lang.ast_grep(source);

    shape::check(
        &file,
        &functions_of(file.language, &root),
        shape::DEFAULT_MAX_LOCALS,
    )
    .into_iter()
    .map(|f| f.check)
    .collect()
}

#[test]
fn single_use_variable_in_each_language() {
    let cases = [
        (
            SupportLang::C,
            "int f() {\n    int x = g();\n    return x;\n}\n",
        ),
        (
            SupportLang::Go,
            "func f() int {\n\tx := g()\n\treturn x\n}\n",
        ),
        (
            SupportLang::Rust,
            "fn f() -> i32 {\n    let x = g();\n    x\n}\n",
        ),
        (
            SupportLang::Kotlin,
            "fun f(): Int {\n    val x = g()\n    return x\n}\n",
        ),
        (SupportLang::Python, "def f():\n    x = g()\n    return x\n"),
        (
            SupportLang::JavaScript,
            "function f() {\n  const x = g();\n  return x;\n}\n",
        ),
        (
            SupportLang::Java,
            "class K {\n  int f() {\n    int x = g();\n    return x;\n  }\n}\n",
        ),
    ];

    for (lang, source) in cases {
        assert_eq!(checks(lang, source), ["single-use-variable"], "{lang:?}");
    }
}

#[test]
fn a_variable_used_again_or_not_returned_is_fine() {
    let used_again = "func f() int {\n\tx := g()\n\th(x)\n\treturn x\n}\n";
    let augmented = "def f():\n    x = g()\n    x += 1\n    return x\n";
    let other_name = "def f():\n    ok = a == b\n    return ok2\n";

    assert!(checks(SupportLang::Go, used_again).is_empty());
    assert!(checks(SupportLang::Python, augmented).is_empty());
    assert!(checks(SupportLang::Python, other_name).is_empty());
}

#[test]
fn declarations_after_code_need_more_than_three_locals() {
    let few = "int f() {\n    int a;\n    g();\n    int b;\n    return 0;\n}\n";
    let many =
        "int f() {\n    int a;\n    int b;\n    int c;\n    g();\n    int d;\n    return 0;\n}\n";

    assert!(checks(SupportLang::C, few).is_empty());
    assert_eq!(checks(SupportLang::C, many), ["declare-at-top"]);
}

#[test]
fn declarations_after_code_are_found_in_java_but_not_a_loop_variable() {
    let many = "class K {\n  int f() {\n    int a = 1;\n    int b = 2;\n    int c = 3;\n    g();\n    int d = 4;\n    return a + b + c + d;\n  }\n}\n";
    let in_loops = "class K {\n  int f() {\n    int a = 1;\n    int b = 2;\n    int c = 3;\n    for (int i = 0; i < a; i++) { g(i); }\n    try (var in = open()) { g(in); }\n    return a + b + c;\n  }\n}\n";

    assert_eq!(checks(SupportLang::Java, many), ["declare-at-top"]);
    assert!(checks(SupportLang::Java, in_loops).is_empty());
}

#[test]
fn a_loop_variable_is_not_a_late_declaration_in_c_and_cpp() {
    let source = "int f() {\n    int a = 1;\n    int b = 2;\n    int c = 3;\n    for (int i = 0; i < a; i++) { g(i); }\n    return a + b + c;\n}\n";

    assert!(checks(SupportLang::C, source).is_empty());
    assert!(checks(SupportLang::Cpp, source).is_empty());
}

#[test]
fn a_variable_that_is_the_whole_next_statement_is_found() {
    let found = [
        "def f():\n    x = g()\n    return x\n",
        "def f():\n    x = g()\n    y = x\n    return y\n",
    ];

    for source in found {
        assert!(!checks(SupportLang::Python, source).is_empty(), "{source}");
    }
}

#[test]
fn a_variable_that_names_a_value_or_helps_the_next_line_is_fine() {
    let fine = [
        ("a literal", "def f():\n    n = 3\n    return n\n"),
        ("a condition", "def f():\n    ok = a < b\n    return ok\n"),
        (
            "an argument",
            "def f():\n    token = read(c)\n    return use(token)\n",
        ),
        ("an operand", "def f():\n    x = g()\n    return 2 * x\n"),
        (
            "read later",
            "def f():\n    x = g()\n    y = 1\n    return x\n",
        ),
        (
            "read twice",
            "def f():\n    x = g()\n    h(x)\n    return x\n",
        ),
        ("a parameter", "def f(x):\n    x = g()\n    return x\n"),
    ];

    for (why, source) in fine {
        assert!(checks(SupportLang::Python, source).is_empty(), "{why}");
    }
}

#[test]
fn the_name_is_judged_by_the_syntax_not_by_the_text() {
    let comment = "int f() {\n    int rc = g();\n    /* rc is the result */\n    return rc;\n}\n";
    let spaced = "def f(a):\n    x = g(a)\n    y = x\n    return y\n";
    let two_declared = "int f() {\n    int x = g(), y = 2;\n    return x;\n}\n";
    let field = "int f(struct s *p) {\n    int x = g();\n    return p->x;\n}\n";

    assert_eq!(checks(SupportLang::C, comment), ["single-use-variable"]);
    assert_eq!(checks(SupportLang::Python, spaced).len(), 2);
    assert!(checks(SupportLang::C, two_declared).is_empty());
    assert!(checks(SupportLang::C, field).is_empty());
}

#[test]
fn a_shorthand_property_counts_as_a_read() {
    let source =
        "function f() {\n    const x = g();\n    const y = x;\n    return h({ x }, y);\n}\n";

    assert!(!checks(SupportLang::JavaScript, source).contains(&"single-use-variable".to_string()));
}
