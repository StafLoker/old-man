use crate::common::{oml, temp, text};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LOOP: &str = "def f(xs):\n    for x in xs:\n        return x\n";

fn folder(name: &str) -> PathBuf {
    temp("regress", name)
}

fn git(dir: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(["-c", "user.email=a@b.c", "-c", "user.name=n"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();

    assert!(done.status.success(), "{}", text(&done.stderr));
}

#[test]
fn a_config_named_without_a_folder_still_ignores_paths() {
    let dir = folder("config-here");
    fs::create_dir_all(dir.join("skip")).unwrap();
    fs::write(dir.join("skip/b.py"), LOOP).unwrap();
    fs::write(dir.join("a.py"), "VALUE = (1, 2)\n").unwrap();
    fs::write(dir.join(".oml.yml"), "ignore: [skip/]\n").unwrap();

    let out = oml(&dir, &["--config", ".oml.yml", "."]);

    assert!(!text(&out.stdout).contains("skip"), "{}", text(&out.stdout));
}

#[test]
fn changed_files_with_accents_are_checked() {
    let dir = folder("accent");

    git(&dir, &["init", "-q"]);
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "start"]);
    fs::write(dir.join("café.py"), LOOP).unwrap();

    let out = oml(&dir, &["--changed-since", "HEAD"]);

    assert_eq!(out.status.code(), Some(1), "{}", text(&out.stdout));
    assert!(text(&out.stdout).contains("café.py"));
}

#[test]
fn a_baseline_cannot_be_written_from_a_partial_run() {
    let dir = folder("partial-write");
    let out = oml(
        &dir,
        &["--changed-since", "HEAD", "--write-baseline", "b.json", "."],
    );

    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("cannot be used with --changed-since"));
}

#[test]
fn a_partial_run_does_not_call_the_other_entries_stale() {
    let dir = folder("partial-stale");
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("a.py"), LOOP).unwrap();
    fs::write(dir.join("sub/b.py"), LOOP).unwrap();
    oml(&dir, &["--write-baseline", "base.json", "."]);

    let partial = oml(&dir, &["--baseline", "base.json", "a.py"]);
    let whole = oml(&dir, &["--baseline", "base.json", "."]);

    assert!(
        !text(&partial.stderr).contains("no longer exist"),
        "{}",
        text(&partial.stderr)
    );
    assert!(!text(&whole.stderr).contains("no longer exist"));
}

#[test]
fn a_comparison_without_spaces_is_not_a_hand_off() {
    let dir = folder("compare");
    fs::write(
        dir.join("a.py"),
        "def f(a):\n    v = compute()\n    return a==v\n",
    )
    .unwrap();

    let out = oml(&dir, &["a.py"]);

    assert!(
        !text(&out.stdout).contains("single-use-variable"),
        "{}",
        text(&out.stdout)
    );
}

#[test]
fn a_comment_after_code_speaks_of_its_own_line_only() {
    let dir = folder("trailing");
    fs::write(
        dir.join("a.py"),
        "x = []  # oml-ignore: global-state\ny = []\n",
    )
    .unwrap();

    let out = text(&oml(&dir, &["a.py"]).stdout);

    assert!(out.contains("a.py:2: global-state"), "{out}");
    assert!(!out.contains("a.py:1:"), "{out}");
}

#[test]
fn explain_works_beside_a_broken_config() {
    let dir = folder("explain-broken");
    fs::write(dir.join(".oml.yml"), "bogus: 1\n").unwrap();

    let out = oml(&dir, &["explain", "nested-if"]);

    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
}

#[test]
fn max_params_reaches_the_rules_of_every_language() {
    let dir = folder("max-params");
    let samples = [
        ("a.py", "def f(a, b, c):\n    return a\n"),
        (
            "a.go",
            "package a\n\nfunc f(a int, b int, c int) int {\n\treturn a\n}\n",
        ),
        (
            "a.ts",
            "function f(a: number, b: number, c: number) {\n  return a;\n}\n",
        ),
        ("a.js", "function f(a, b, c) {\n  return a;\n}\n"),
        ("a.rs", "fn f(a: u8, b: u8, c: u8) -> u8 {\n    a\n}\n"),
        (
            "a.java",
            "class A {\n    int f(int a, int b, int c) {\n        return a;\n    }\n}\n",
        ),
        (
            "a.kt",
            "fun f(a: Int, b: Int, c: Int): Int {\n    return a\n}\n",
        ),
        ("a.c", "int f(int a, int b, int c) {\n    return a;\n}\n"),
        ("a.cpp", "int f(int a, int b, int c) {\n    return a;\n}\n"),
    ];

    for (name, source) in samples {
        fs::write(dir.join(name), source).unwrap();
    }
    let loose = text(&oml(&dir, &["--format", "json", "."]).stdout);

    fs::write(dir.join(".oml.yml"), "checks:\n  max-params: 3\n").unwrap();
    let strict = text(&oml(&dir, &["--format", "json", "."]).stdout);

    assert!(!loose.contains("too-many-params"), "{loose}");
    assert_eq!(
        strict.matches("\"check\": \"too-many-params\"").count(),
        samples.len(),
        "{strict}"
    );
    assert!(strict.contains("3+ parameters"), "{strict}");
}

#[test]
fn changed_files_are_found_through_a_symlinked_folder() {
    let real = folder("link-real");
    let link = real.with_file_name(format!("oml-regress-link-sym-{}", std::process::id()));

    git(&real, &["init", "-q"]);
    git(&real, &["commit", "-q", "--allow-empty", "-m", "start"]);
    fs::write(real.join("a.py"), LOOP).unwrap();
    let _ = fs::remove_file(&link);
    std::os::unix::fs::symlink(&real, &link).unwrap();

    let file = link.join("a.py");
    let out = oml(&real, &["--changed-since", "HEAD", file.to_str().unwrap()]);

    assert_eq!(out.status.code(), Some(1), "{}", text(&out.stdout));
}

#[test]
fn words_after_the_double_dash_are_paths_even_when_they_look_like_options() {
    let dir = folder("literal");

    let help = oml(&dir, &["--", "--help"]);
    let config = oml(&dir, &["--", "--config"]);

    assert_eq!(help.status.code(), Some(2), "{}", text(&help.stdout));
    assert_eq!(config.status.code(), Some(2), "{}", text(&config.stderr));
}

#[test]
fn a_max_params_below_two_is_refused_by_every_command() {
    let dir = folder("max-params-low");
    fs::write(dir.join(".oml.yml"), "checks:\n  max-params: 1\n").unwrap();

    let out = oml(&dir, &["config"]);

    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stdout));
    assert!(
        text(&out.stderr).contains("max-params"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn a_comment_about_unused_ignore_is_judged_too() {
    let dir = folder("meta");
    let silenced = "# oml-ignore: unused-ignore -- kept for the next release\n# oml-ignore: return-in-loop\nVALUE = 1\n";
    let idle = "# oml-ignore: unused-ignore\nVALUE = 1\n";

    fs::write(dir.join("a.py"), silenced).unwrap();
    let quiet = oml(&dir, &["a.py"]);
    fs::write(dir.join("a.py"), idle).unwrap();
    let loud = text(&oml(&dir, &["a.py"]).stdout);

    assert_eq!(quiet.status.code(), Some(0), "{}", text(&quiet.stdout));
    assert!(loud.contains("a.py:1: unused-ignore"), "{loud}");
}

#[test]
fn every_line_of_a_block_comment_after_code_speaks_of_its_own_line_only() {
    let dir = folder("block-trailing");
    let source = "int f(int a) { for (;;) { return a; } } /* note\n * oml-ignore: return-in-loop */\nint g(int a) { for (;;) { return a; } }\n";

    fs::write(dir.join("a.c"), source).unwrap();
    let out = text(&oml(&dir, &["a.c"]).stdout);

    assert!(out.contains("a.c:3: return-in-loop"), "{out}");
}

#[test]
fn a_config_word_that_is_the_value_of_another_option_names_no_config() {
    let dir = folder("config-as-value");

    fs::write(dir.join("a.py"), "VALUE = 1\n").unwrap();
    let out = oml(&dir, &["--format", "--config", "missing.yml", "a.py"]);
    let error = text(&out.stderr);

    assert_eq!(out.status.code(), Some(2), "{error}");
    assert!(error.contains("--format"), "{error}");
    assert!(!error.contains("missing.yml"), "{error}");
}

#[test]
fn a_repeated_config_and_a_missing_value_are_errors() {
    let dir = folder("config-first");

    fs::write(dir.join("a.py"), "VALUE = 1\n").unwrap();
    fs::write(dir.join("one.yml"), "checks:\n  max-params: 3\n").unwrap();
    let first = oml(
        &dir,
        &["config", "--config", "one.yml", "--config", "missing.yml"],
    );
    let bare = oml(&dir, &["--config"]);

    assert_eq!(first.status.code(), Some(2), "{}", text(&first.stdout));
    assert!(
        text(&first.stderr).contains("cannot be used multiple times"),
        "{}",
        text(&first.stderr)
    );
    assert_eq!(bare.status.code(), Some(2), "{}", text(&bare.stdout));
}

#[test]
fn writing_a_baseline_from_one_file_keeps_the_entries_of_the_others() {
    let dir = folder("baseline-merge");

    fs::write(dir.join("a.py"), LOOP).unwrap();
    fs::write(dir.join("b.py"), LOOP).unwrap();
    oml(&dir, &["--write-baseline", "base.json", "."]);
    fs::write(dir.join("a.py"), "VALUE = 1\n").unwrap();
    oml(&dir, &["--write-baseline", "base.json", "a.py"]);
    let recorded = fs::read_to_string(dir.join("base.json")).unwrap();
    let rerun = oml(&dir, &["--baseline", "base.json", "."]);

    assert!(recorded.contains("b.py"), "{recorded}");
    assert!(!recorded.contains("a.py"), "{recorded}");
    assert_eq!(rerun.status.code(), Some(0), "{}", text(&rerun.stdout));
}

#[test]
fn a_ref_that_looks_like_an_option_is_refused_in_the_equals_form_too() {
    let dir = folder("ref-equals");
    let out = oml(&dir, &["--changed-since=--output=leak.txt", "."]);

    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stdout));
    assert!(!dir.join("leak.txt").exists());
}

#[test]
fn a_file_reached_through_a_symlink_is_checked_once() {
    let dir = folder("link-once");
    let link = dir.join("link.py");

    fs::write(dir.join("a.py"), LOOP).unwrap();
    std::os::unix::fs::symlink(dir.join("a.py"), &link).unwrap();
    let out = text(&oml(&dir, &["a.py", "link.py"]).stdout);

    assert_eq!(out.matches("return-in-loop").count(), 1, "{out}");
}
