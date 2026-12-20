use ast_grep_language::{LanguageExt, SupportLang};
use oml::checks::duplication::{compare, fingerprints};
use oml::finding::Finding;
use oml::lang::find;
use oml::lang::{ParsedFile, functions_of};
use std::path::PathBuf;

/// Compares two Python functions that each span at least one line, at the given threshold.
fn duplicates(first: &str, second: &str, threshold: f64) -> Vec<Finding> {
    let mut functions = Vec::new();

    for (name, source) in [("a.py", first), ("b.py", second)] {
        let file = ParsedFile {
            path: PathBuf::from(name),
            language: find(SupportLang::Python).unwrap(),
            source: source.to_string(),
        };
        let root = SupportLang::Python.ast_grep(source);
        functions.extend(fingerprints(&file, &functions_of(file.language, &root), 1));
    }
    compare(&functions, threshold)
}

const FILTER_MAP: &str = "def a(xs):\n    ys = filter(odd, xs)\n    return map(inc, ys)\n";
const RENAMED: &str = "def b(items):\n    kept = filter(odd, items)\n    return map(inc, kept)\n";
const FACTORIAL: &str = "def c(n):\n    if n > 1:\n        return n * c(n - 1)\n    return 1\n";

#[test]
fn renamed_locals_are_the_same_function() {
    assert_eq!(duplicates(FILTER_MAP, RENAMED, 1.0).len(), 1);
}

#[test]
fn different_logic_is_not_reported() {
    assert!(duplicates(FILTER_MAP, FACTORIAL, 0.5).is_empty());
}

/// Compares Python functions given as (file name, source), each spanning at least one line.
fn group_of(sources: &[(&str, &str)]) -> Vec<Finding> {
    group_at(sources, 1.0)
}

fn group_at(sources: &[(&str, &str)], threshold: f64) -> Vec<Finding> {
    let mut functions = Vec::new();

    for (name, source) in sources {
        let file = ParsedFile {
            path: PathBuf::from(name),
            language: find(SupportLang::Python).unwrap(),
            source: source.to_string(),
        };
        let root = SupportLang::Python.ast_grep(source);
        functions.extend(fingerprints(&file, &functions_of(file.language, &root), 1));
    }
    compare(&functions, threshold)
}

#[test]
fn a_group_of_copies_gets_one_finding_at_the_first() {
    let third = "def d(rows):\n    ok = filter(odd, rows)\n    return map(inc, ok)\n";
    let found = group_of(&[("a.py", FILTER_MAP), ("b.py", RENAMED), ("d.py", third)]);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, PathBuf::from("a.py"));
    assert!(
        found[0].message.contains("2 near copies"),
        "{}",
        found[0].message
    );
    assert!(found[0].message.contains("`b`") && found[0].message.contains("`d`"));
}

#[test]
fn two_separate_groups_get_two_findings() {
    let other = "def e(n):\n    if n > 1:\n        return n * c(n - 1)\n    return 1\n";
    let found = group_of(&[
        ("a.py", FILTER_MAP),
        ("c.py", FACTORIAL),
        ("b.py", RENAMED),
        ("e.py", other),
    ]);

    assert_eq!(found.len(), 2);
}

#[test]
fn the_finding_is_at_the_first_copy_of_a_file() {
    let twice = format!("{FILTER_MAP}\n\n{}", RENAMED);
    let found = group_of(&[("a.py", &twice)]);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 1);
}

#[test]
fn a_long_function_is_not_a_copy_of_a_short_one_made_of_the_same_statement() {
    let short = format!("def s(x):\n{}", "    x = f(x)\n".repeat(7));
    let long = format!("def l(x):\n{}", "    x = f(x)\n".repeat(60));

    assert!(group_of(&[("a.py", &short), ("b.py", &long)]).is_empty());
}

#[test]
fn a_hundred_twins_make_one_group_and_leave_other_functions_out() {
    let names: Vec<String> = (0..100).map(|k| format!("f{k}.py")).collect();
    let mut files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), FILTER_MAP)).collect();

    files.push(("c.py", FACTORIAL));
    let found = group_of(&files);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, PathBuf::from("f0.py"));
    assert!(
        found[0].message.contains("99 near copies") && found[0].message.contains("100%"),
        "{}",
        found[0].message
    );
}

#[test]
fn twins_and_a_near_copy_stay_one_group_with_the_lowest_score() {
    let near = "def n(xs):\n    ys = filter(odd, xs)\n    zs = map(inc, ys)\n    return zs\n";
    let found = group_at(
        &[
            ("a.py", FILTER_MAP),
            ("b.py", FILTER_MAP),
            ("c.py", FILTER_MAP),
            ("n.py", near),
        ],
        0.6,
    );

    assert_eq!(found.len(), 1);
    assert!(
        found[0].message.contains("3 near copies") && !found[0].message.contains("100%"),
        "{}",
        found[0].message
    );
}
