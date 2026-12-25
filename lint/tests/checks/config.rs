use crate::common;
use oml::cli::options_for;
use oml::config::{CONFIG_FILE, load_options, options_from};
use oml::error::LintError;
use oml::scan::run;
use std::fs;
use std::path::{Path, PathBuf};

const BAD_LOOP: &str = "def f(xs):\n    for x in xs:\n        return x\n";

/// A project folder with a file in `app/` and one in `tests/`, and the given config.
fn project(name: &str, config: Option<&str>) -> PathBuf {
    let dir = common::temp("cfg", name);

    for sub in ["app", "tests"] {
        fs::create_dir_all(dir.join(sub)).unwrap();
        fs::write(dir.join(sub).join("a.py"), BAD_LOOP).unwrap();
    }
    if let Some(text) = config {
        fs::write(dir.join(CONFIG_FILE), text).unwrap();
    }
    dir
}

fn findings_in(dir: &Path, path: &str) -> usize {
    let args = [dir.join(path).display().to_string()];
    let opts = options_for(&args, dir).ok().unwrap();

    run(&opts).ok().unwrap().0.len()
}

#[test]
fn nothing_is_ignored_without_a_config() {
    let dir = project("none", None);

    assert_eq!(findings_in(&dir, "."), 2);
}

#[test]
fn ignored_paths_are_skipped_but_a_named_folder_is_walked() {
    let dir = project("ignore", Some("ignore:\n  - tests/\n"));

    assert_eq!(findings_in(&dir, "."), 1);
    assert_eq!(findings_in(&dir, "tests"), 1);
}

#[test]
fn an_unknown_key_is_a_config_error() {
    let dir = project("typo", Some("ignor:\n  - tests/\n"));

    assert!(matches!(load_options(&dir), Err(LintError::Config(..))));
}

#[test]
fn only_the_named_check_is_disabled() {
    let dir = project("disable-other", Some("disable:\n  - py-nested-if\n"));

    assert_eq!(findings_in(&dir, "."), 2);
}

#[test]
fn an_unknown_check_in_disable_is_an_error() {
    let dir = project("disable-typo", Some("disable:\n  - py-return-in-lop\n"));
    let args = [dir.display().to_string()];
    let opts = options_for(&args, &dir).ok().unwrap();

    assert!(matches!(run(&opts), Err(LintError::Config(..))));
}

const BAD_GO_LOOP: &str = "package a\n\nfunc f(xs []int) int {\n\tfor _, x := range xs {\n\t\treturn x\n\t}\n\treturn 0\n}\n";

/// A folder with the same bad loop in Python and in Go, and the given config.
fn two_languages(name: &str, config: &str) -> PathBuf {
    let dir = common::temp("cfg", name);

    fs::write(dir.join("a.py"), BAD_LOOP).unwrap();
    fs::write(dir.join("a.go"), BAD_GO_LOOP).unwrap();
    fs::write(dir.join(CONFIG_FILE), config).unwrap();
    dir
}

fn found(dir: &Path) -> Vec<String> {
    let args = [dir.display().to_string()];
    let opts = options_for(&args, dir).ok().unwrap();

    run(&opts)
        .ok()
        .unwrap()
        .0
        .into_iter()
        .map(|f| {
            format!(
                "{}:{}",
                f.path.extension().unwrap().to_str().unwrap(),
                f.check
            )
        })
        .collect()
}

#[test]
fn a_finding_reports_the_same_id_in_every_language() {
    let dir = two_languages("same-id", "ignore: []\n");

    assert_eq!(found(&dir), ["go:return-in-loop", "py:return-in-loop"]);
}

#[test]
fn a_global_id_disables_the_check_in_every_language() {
    let dir = two_languages("global-id", "disable:\n  - return-in-loop\n");

    assert!(found(&dir).is_empty());
}

#[test]
fn a_language_id_disables_the_check_in_that_language_only() {
    let dir = two_languages("lang-id", "disable:\n  - go-return-in-loop\n");

    assert_eq!(found(&dir), ["py:return-in-loop"]);
}

#[test]
fn an_override_disables_a_check_for_some_paths_only() {
    let dir = project(
        "override",
        Some("overrides:\n  - paths: [tests/]\n    disable: [return-in-loop]\n"),
    );

    assert_eq!(findings_in(&dir, "."), 1);
}

#[test]
fn an_unknown_check_in_an_override_is_an_error() {
    let dir = project(
        "override-typo",
        Some("overrides:\n  - paths: [tests/]\n    disable: [return-in-lop]\n"),
    );
    let args = [dir.display().to_string()];
    let opts = options_for(&args, &dir).ok().unwrap();

    assert!(matches!(run(&opts), Err(LintError::Config(..))));
}

const LATE_LOCAL: &str = "package a\n\nfunc f() int {\n\ta := 1\n\tb := 2\n\tc := 3\n\tg()\n\td := 4\n\treturn a + b + c + d\n}\n";

#[test]
fn max_locals_in_the_config_moves_the_limit_of_declare_at_top() {
    let strict = two_languages("locals-default", "ignore: []\n");
    let loose = two_languages("locals-loose", "checks:\n  max-locals: 10\n");

    fs::write(strict.join("b.go"), LATE_LOCAL).unwrap();
    fs::write(loose.join("b.go"), LATE_LOCAL).unwrap();
    assert!(found(&strict).contains(&"go:declare-at-top".to_string()));
    assert!(!found(&loose).contains(&"go:declare-at-top".to_string()));
}

#[test]
fn the_example_loads_and_the_schema_names_the_same_keys() {
    let example = fs::read_to_string(".oml.example.yml").unwrap();
    let schema: serde_json::Value =
        serde_json::from_str(&fs::read_to_string("oml.schema.json").unwrap()).unwrap();
    let used: serde_json::Value = serde_saphyr::from_str(&example).unwrap();
    let mut in_example: Vec<&String> = used.as_object().unwrap().keys().collect();
    let mut in_schema: Vec<&String> = schema["properties"].as_object().unwrap().keys().collect();

    in_example.sort();
    in_schema.sort();
    assert!(options_from(std::path::Path::new(".oml.example.yml")).is_ok());
    assert_eq!(in_example, in_schema);
}

const FIVE_PARAMS: &str = "def f(a, b, c, d, e):\n    return a\n";

#[test]
fn five_parameters_are_flagged_unless_max_params_says_otherwise() {
    let strict = two_languages("params-default", "ignore: []\n");
    let loose = two_languages("params-loose", "checks:\n  max-params: 6\n");

    fs::write(strict.join("c.py"), FIVE_PARAMS).unwrap();
    fs::write(loose.join("c.py"), FIVE_PARAMS).unwrap();
    assert!(found(&strict).contains(&"py:too-many-params".to_string()));
    assert!(!found(&loose).contains(&"py:too-many-params".to_string()));
}

#[test]
fn settings_out_of_range_are_an_error() {
    for (name, config) in [
        ("zero-complexity", "checks:\n  max-complexity: 0\n"),
        ("big-threshold", "checks:\n  dup-threshold: 7\n"),
        ("zero-lines", "checks:\n  min-dup-lines: 0\n"),
    ] {
        let dir = two_languages(name, config);
        let args = [dir.display().to_string()];

        assert!(
            matches!(options_for(&args, &dir), Err(LintError::BadArgument(_))),
            "{name}"
        );
    }
}

#[test]
fn an_old_top_level_limit_says_where_it_went() {
    let dir = two_languages("old-limit", "max-complexity: 15\n");
    let args = [dir.display().to_string()];
    let text = match options_for(&args, &dir) {
        Err(error) => error.to_string(),
        Ok(_) => String::new(),
    };

    assert!(text.contains("under `checks:`"), "{text}");
}
