use crate::common::{self, oml};
use oml::checks::style::{self, StyleChecker};
use oml::checks::{CHECKS, complexity, duplication, order, shape};
use oml::lang::base_check;
use oml::scan::suppress;
use std::fs;
use std::process::Output;

const BAD_LOOP: &str = "def f(xs):\n    for x in xs:\n        return x\n";

fn temp(name: &str) -> std::path::PathBuf {
    common::temp("cli", name)
}

fn json_of(output: &Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn json_output_has_one_object_per_finding() {
    let dir = temp("json");
    fs::write(dir.join("a.py"), BAD_LOOP).unwrap();

    let out = oml(&dir, &["--format", "json", "a.py"]);
    let found = &json_of(&out)["findings"][0];

    assert_eq!(out.status.code(), Some(1));
    assert_eq!(found["check"], "return-in-loop");
    assert_eq!(found["language"], "python");
    assert_eq!(found["line"], 3);
}

#[test]
fn the_table_of_checks_is_the_set_of_checks_that_exist() {
    let mut existing: Vec<&str> = [
        style::CHECKS.as_slice(),
        shape::CHECKS.as_slice(),
        complexity::CHECKS.as_slice(),
        duplication::CHECKS.as_slice(),
        order::CHECKS.as_slice(),
        suppress::CHECKS.as_slice(),
    ]
    .concat();
    let mut listed: Vec<&str> = CHECKS.iter().map(|c| c.id).collect();

    existing.sort_unstable();
    listed.sort_unstable();

    assert_eq!(existing, listed);
}

#[test]
fn the_table_prints_the_defaults_in_use() {
    let printed: String = CHECKS
        .iter()
        .map(|c| c.parameters)
        .collect::<Vec<_>>()
        .join(", ");
    let defaults = [
        ("max-params", style::DEFAULT_MAX_PARAMS.to_string()),
        ("max-locals", shape::DEFAULT_MAX_LOCALS.to_string()),
        (
            "max-complexity",
            complexity::DEFAULT_MAX_COMPLEXITY.to_string(),
        ),
        (
            "dup-threshold",
            duplication::DEFAULT_DUP_THRESHOLD.to_string(),
        ),
        (
            "min-dup-lines",
            duplication::DEFAULT_MIN_DUP_LINES.to_string(),
        ),
    ];

    for (name, value) in defaults {
        assert!(
            printed.contains(&format!("{name} (default {value})")),
            "{name}"
        );
    }
}

#[test]
fn the_style_checks_are_the_ids_the_rules_files_report() {
    let rules = StyleChecker::new(style::DEFAULT_MAX_PARAMS).ok().unwrap();
    let mut reported: Vec<&str> = rules.ids().into_iter().map(base_check).collect();
    let mut declared = style::CHECKS.to_vec();

    reported.sort_unstable();
    reported.dedup();
    declared.sort_unstable();

    assert_eq!(reported, declared);
}

#[test]
fn list_checks_in_json_names_every_check() {
    let out = oml(&temp("list"), &["explain", "--format", "json"]);

    assert_eq!(json_of(&out).as_array().unwrap().len(), CHECKS.len());
}

#[test]
fn explain_gives_the_why_and_accepts_a_language_prefix() {
    let out = oml(
        &temp("explain"),
        &["explain", "go-nested-if", "--format", "json"],
    );
    let value = json_of(&out);

    assert_eq!(value["id"], "nested-if");
    assert!(value["why"].as_str().unwrap().contains("Two conditions"));
}

#[test]
fn explain_of_an_unknown_check_exits_with_two() {
    let out = oml(&temp("explain-bad"), &["explain", "nope"]);

    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn init_writes_the_example_once() {
    let dir = temp("init");

    assert_eq!(oml(&dir, &["init"]).status.code(), Some(0));
    assert!(dir.join(".oml.yml").is_file());
    assert_eq!(oml(&dir, &["init"]).status.code(), Some(2));
}

#[test]
fn print_config_names_the_file_it_came_from() {
    let dir = temp("print");
    fs::write(dir.join("mine.yml"), "checks:\n  max-complexity: 7\n").unwrap();

    let out = oml(&dir, &["config", "--config", "mine.yml"]);
    let text = String::from_utf8(out.stdout).unwrap();

    assert!(text.contains("mine.yml"));
    assert!(text.contains("max-complexity: 7"));
}

#[test]
fn json_findings_carry_the_rule_id_that_ignore_comments_accept() {
    let dir = temp("rule");
    std::fs::write(
        dir.join("a.py"),
        "def f(xs):\n    for x in xs:\n        return x\n",
    )
    .unwrap();
    let output = oml(&dir, &["--format", "json", "."]);
    let text = String::from_utf8_lossy(&output.stdout).to_string();

    assert!(text.contains("\"rule\": \"py-return-in-loop\""), "{text}");
}

fn error_text(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn a_command_rejects_the_options_of_another() {
    let out = oml(&temp("misplaced"), &["init", "--format", "json"]);

    assert_eq!(out.status.code(), Some(2));
    assert!(error_text(&out).contains("unexpected argument '--format'"));
}

#[test]
fn lint_can_be_named_or_left_out() {
    let dir = temp("lint-word");
    fs::write(dir.join("a.py"), BAD_LOOP).unwrap();

    assert_eq!(
        oml(&dir, &["a.py"]).stdout,
        oml(&dir, &["lint", "a.py"]).stdout
    );
    assert_eq!(oml(&dir, &["lint", "a.py"]).status.code(), Some(1));
}
