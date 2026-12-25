use crate::common::{self, oml, text};
use std::fs;

fn temp(name: &str) -> std::path::PathBuf {
    common::temp("ignore", name)
}

fn lint(dir: &std::path::Path, source: &str) -> String {
    fs::write(dir.join("a.py"), source).unwrap();
    text(&oml(dir, &["a.py"]).stdout)
}

fn config(dir: &std::path::Path, text: &str) {
    fs::write(dir.join(".oml.yml"), text).unwrap();
}

/// Whether a finding of `check` is in the output, as the check and not as a name inside a message.
fn has(out: &str, check: &str) -> bool {
    out.contains(&format!(": {check}: "))
}

const LOOP: &str = "def f(xs):\n    for x in xs:\n        return x\n";

#[test]
fn a_comment_above_silences_a_style_check() {
    let dir = temp("style");
    let ignored =
        "def f(xs):\n    for x in xs:\n        # oml-ignore: return-in-loop\n        return x\n";

    assert!(has(&lint(&dir, LOOP), "return-in-loop"));
    assert_eq!(lint(&dir, ignored), "");
}

#[test]
fn a_comment_above_the_first_copy_silences_duplication() {
    let dir = temp("duplication");
    let copies =
        "def a(x):\n    y = x + 1\n    return y\n\n\ndef b(x):\n    y = x + 1\n    return y\n";
    let ignored = format!("# oml-ignore: duplication\n{copies}");

    config(
        &dir,
        "checks:\n  min-dup-lines: 1\ndisable: [single-use-variable]\n",
    );
    assert!(has(&lint(&dir, copies), "duplication"));
    assert_eq!(lint(&dir, &ignored), "");
}

#[test]
fn a_comment_on_the_same_line_works() {
    let dir = temp("same-line");
    let source = "def f(xs):\n    for x in xs:\n        return x  # oml-ignore: return-in-loop\n";

    assert_eq!(lint(&dir, source), "");
}

#[test]
fn a_comment_names_several_checks_and_a_reason() {
    let dir = temp("several");
    let source = "def f(xs):\n    for x in xs:\n        # oml-ignore: return-in-loop, nested-if -- the reason\n        return x\n";
    let out = lint(&dir, source);

    assert!(!has(&out, "return-in-loop"));
    assert!(out.contains("`nested-if` finds nothing"), "{out}");
}

#[test]
fn a_comment_for_another_check_or_far_away_silences_nothing() {
    let dir = temp("other");
    let other = "def f(xs):\n    for x in xs:\n        # oml-ignore: nested-if\n        return x\n";
    let far = "# oml-ignore: return-in-loop\n\ndef f(xs):\n    for x in xs:\n        return x\n";

    assert!(has(&lint(&dir, other), "return-in-loop"));
    assert!(has(&lint(&dir, far), "return-in-loop"));
}

#[test]
fn the_language_prefixed_id_is_accepted() {
    let dir = temp("prefixed");
    let source =
        "def f(xs):\n    for x in xs:\n        # oml-ignore: py-return-in-loop\n        return x\n";

    assert_eq!(lint(&dir, source), "");
}

#[test]
fn a_string_that_holds_the_marker_is_no_comment() {
    let dir = temp("string");
    let source = "def f(xs):\n    for x in xs:\n        s = \"oml-ignore: return-in-loop\"\n        return x\n";
    let out = lint(&dir, source);

    assert!(has(&out, "return-in-loop"));
    assert!(!has(&out, "unused-ignore"));
}

#[test]
fn a_comment_that_names_no_check_is_reported() {
    let dir = temp("unknown");
    let source =
        "def f(xs):\n    for x in xs:\n        # oml-ignore: return-in-lop\n        return x\n";
    let out = lint(&dir, source);

    assert!(has(&out, "unused-ignore"));
    assert!(out.contains("`return-in-lop` is not a check"), "{out}");
    assert!(has(&out, "return-in-loop"), "the typo silences nothing");
}

#[test]
fn a_comment_that_finds_nothing_is_reported_at_its_line() {
    let dir = temp("unused");
    let source = "# oml-ignore: return-in-loop\nVALUE = 1\n";
    let out = lint(&dir, source);

    assert!(out.starts_with("a.py:1: unused-ignore: "), "{out}");
    assert!(out.contains("`return-in-loop` finds nothing"), "{out}");
}

#[test]
fn a_comment_that_works_is_not_reported() {
    let dir = temp("used");

    assert_eq!(
        lint(
            &dir,
            "def f(xs):\n    for x in xs:\n        # oml-ignore: return-in-loop\n        return x\n"
        ),
        ""
    );
}

#[test]
fn a_comment_for_a_disabled_check_is_not_judged() {
    let dir = temp("idle");

    config(&dir, "disable: [nested-if]\n");
    assert_eq!(lint(&dir, "# oml-ignore: nested-if\nVALUE = 1\n"), "");
}

#[test]
fn unused_ignore_can_be_turned_off() {
    let dir = temp("off");

    config(&dir, "disable: [unused-ignore]\n");
    assert_eq!(lint(&dir, "# oml-ignore: return-in-loop\nVALUE = 1\n"), "");
}

#[test]
fn comments_one_under_the_other_speak_of_the_same_line() {
    let dir = temp("stacked");
    let source = "def f(a, b, c, d, e): return a\n";
    let stacked = "# oml-ignore: too-many-params\n# oml-ignore: one-line-function\ndef f(a, b, c, d, e): return a\n";

    assert!(has(&lint(&dir, source), "too-many-params"));
    assert!(has(&lint(&dir, source), "one-line-function"));
    assert_eq!(lint(&dir, stacked), "");
}
