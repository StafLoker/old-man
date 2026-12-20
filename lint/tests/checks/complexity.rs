use ast_grep_language::{LanguageExt, SupportLang};
use oml::checks::complexity;
use oml::lang::find;
use oml::lang::{ParsedFile, functions_of};
use std::path::PathBuf;

/// Complexity of the first function: the lowest limit at which it is no longer reported.
fn cc_of_first(lang: SupportLang, source: &str) -> usize {
    let file = ParsedFile {
        path: PathBuf::from("t"),
        language: find(lang).unwrap(),
        source: source.to_string(),
    };
    let root = lang.ast_grep(source);
    let first_line = complexity::check(&file, &functions_of(file.language, &root), 0)
        .iter()
        .map(|f| f.line)
        .min()
        .expect("a function in the source");

    (0..100)
        .find(|max| {
            complexity::check(&file, &functions_of(file.language, &root), *max)
                .iter()
                .all(|f| f.line != first_line)
        })
        .expect("complexity below 100")
}

#[test]
fn straight_line_is_one() {
    assert_eq!(
        cc_of_first(SupportLang::Python, "def f(a):\n    return a\n"),
        1
    );
}

#[test]
fn counts_branches_loops_and_short_circuits() {
    let py = "def f(a, b):\n    if a and b:\n        return 1\n    for x in a:\n        pass\n    return 0\n";
    assert_eq!(cc_of_first(SupportLang::Python, py), 4);
    let go = "package p\nfunc f(a, b bool) int {\n\tif a && b {\n\t\treturn 1\n\t}\n\tfor a {\n\t}\n\treturn 0\n}\n";
    assert_eq!(cc_of_first(SupportLang::Go, go), 4);
    let c = "int f(int a, int b) {\n    if (a || b) {\n        return 1;\n    }\n    return a ? 1 : 0;\n}\n";
    assert_eq!(cc_of_first(SupportLang::C, c), 4);
}

#[test]
fn counts_the_same_in_the_other_grammars() {
    let rust = "fn f(a: bool, b: bool) -> i32 {\n    if a && b {\n        return 1;\n    }\n    for x in 0..3 {}\n    match a {\n        true => 1,\n        false => 2,\n    }\n}\n";
    assert_eq!(cc_of_first(SupportLang::Rust, rust), 6);
    let java = "class K {\n    int f(boolean a, boolean b) {\n        if (a && b) {\n            return 1;\n        }\n        for (int x : y) {}\n        while (a) {}\n        return a ? 1 : 0;\n    }\n}\n";
    assert_eq!(cc_of_first(SupportLang::Java, java), 6);
    let kotlin = "fun f(a: Boolean, b: Boolean): Int {\n    if (a && b) {\n        return 1\n    }\n    for (x in y) {}\n    return if (a) 1 else 0\n}\n";
    assert_eq!(cc_of_first(SupportLang::Kotlin, kotlin), 5);
    let ts = "function f(a: boolean, b: boolean): number {\n  if (a && b) { return 1 }\n  return a ? 1 : 0\n}\n";
    assert_eq!(cc_of_first(SupportLang::TypeScript, ts), 4);
}

#[test]
fn a_nested_function_is_not_counted_in_its_parent() {
    let js = "function f(a) {\n  const g = () => { if (a) { return 1 } }\n  return g\n}\n";
    assert_eq!(cc_of_first(SupportLang::JavaScript, js), 1);
}

#[test]
fn a_default_arm_adds_no_branch_in_c_and_java() {
    let c = "int f(int a) {\n    switch (a) {\n        case 1:\n            return 1;\n        default:\n            return 0;\n    }\n}\n";
    let java = "class K {\n    int f(int a) {\n        switch (a) {\n            case 1:\n                return 1;\n            default:\n                return 0;\n        }\n    }\n}\n";

    assert_eq!(cc_of_first(SupportLang::C, c), 2);
    assert_eq!(cc_of_first(SupportLang::Java, java), 2);
}
