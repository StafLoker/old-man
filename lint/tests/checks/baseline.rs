use crate::common::{oml, temp, text};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

const LOOP: &str = "def f(xs):\n    for x in xs:\n        return x\n";

fn folder(name: &str) -> PathBuf {
    temp("base", name)
}

fn lint(dir: &Path, args: &[&str]) -> Output {
    oml(dir, &[args, &["."]].concat())
}

fn out(output: &Output) -> String {
    text(&output.stdout)
}

#[test]
fn writing_a_baseline_exits_zero_and_records_the_findings() {
    let dir = folder("write");
    fs::write(dir.join("a.py"), LOOP).unwrap();

    let written = lint(&dir, &["--write-baseline", "base.json"]);
    let text = fs::read_to_string(dir.join("base.json")).unwrap();

    assert_eq!(written.status.code(), Some(0));
    assert!(text.contains("return-in-loop"), "{text}");
}

#[test]
fn findings_in_the_baseline_are_hidden() {
    let dir = folder("hide");
    fs::write(dir.join("a.py"), LOOP).unwrap();
    lint(&dir, &["--write-baseline", "base.json"]);

    let again = lint(&dir, &["--baseline", "base.json"]);

    assert_eq!(again.status.code(), Some(0));
    assert!(out(&again).is_empty());
}

#[test]
fn a_new_finding_shows_even_when_the_old_ones_moved() {
    let dir = folder("new");
    fs::write(dir.join("a.py"), LOOP).unwrap();
    lint(&dir, &["--write-baseline", "base.json"]);
    fs::write(
        dir.join("a.py"),
        format!("# moved\n# down\n{LOOP}\ndef g(ys):\n    while ys:\n        if ys:\n            if ys[0]:\n                return 1\n"),
    )
    .unwrap();

    let again = lint(&dir, &["--baseline", "base.json"]);
    let text = out(&again);

    assert_eq!(again.status.code(), Some(1));
    assert!(
        text.contains("nested-if") && !text.contains("a.py:4: return-in-loop"),
        "{text}"
    );
}

#[test]
fn a_copy_of_an_accepted_finding_still_shows() {
    let dir = folder("copy");
    fs::write(dir.join("a.py"), LOOP).unwrap();
    lint(&dir, &["--write-baseline", "base.json"]);
    fs::write(
        dir.join("a.py"),
        format!("{LOOP}\n{}", LOOP.replace("def f", "def g")),
    )
    .unwrap();

    let again = lint(&dir, &["--baseline", "base.json"]);

    assert_eq!(again.status.code(), Some(1));
    assert_eq!(out(&again).matches("return-in-loop").count(), 1);
}

#[test]
fn the_baseline_can_come_from_the_config() {
    let dir = folder("config");
    fs::write(dir.join("a.py"), LOOP).unwrap();
    lint(&dir, &["--write-baseline", "base.json"]);
    fs::write(dir.join(".oml.yml"), "baseline: base.json\n").unwrap();

    assert_eq!(lint(&dir, &[]).status.code(), Some(0));
}

#[test]
fn a_missing_baseline_exits_with_two() {
    let dir = folder("missing");
    fs::write(dir.join("a.py"), LOOP).unwrap();

    assert_eq!(
        lint(&dir, &["--baseline", "nope.json"]).status.code(),
        Some(2)
    );
}

#[test]
fn the_summary_counts_per_check_and_folder() {
    let dir = folder("summary");
    fs::create_dir_all(dir.join("lib")).unwrap();
    fs::write(dir.join("a.py"), LOOP).unwrap();
    fs::write(dir.join("lib/b.py"), LOOP).unwrap();

    let text = out(&lint(&dir, &["--summary"]));
    let json = out(&lint(&dir, &["--summary", "--format", "json"]));

    assert!(text.contains("2 findings in 2 files"), "{text}");
    assert!(
        text.contains("return-in-loop") && text.contains("lib"),
        "{text}"
    );
    assert!(
        json.contains("\"by_check\"") && json.contains("\"by_folder\""),
        "{json}"
    );
}

const COPY_BODY: &str = "    a = items.filter(odd)\n    b = a.map(inc)\n    c = b.sort()\n    d = c.take(5)\n    e = d.join(x)\n    f = e.strip()\n    g = f.upper()\n    return g\n";

#[test]
fn the_baseline_holds_when_the_path_is_written_another_way() {
    let dir = folder("spelling");
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("src/m.py"),
        format!("def one(items, x):\n{COPY_BODY}\n\ndef two(items, x):\n{COPY_BODY}"),
    )
    .unwrap();
    lint(&dir, &["--write-baseline", "base.json"]);

    let again = oml(&dir, &["--baseline", "base.json", "src"]);

    assert_eq!(again.status.code(), Some(0), "{}", out(&again));
}

fn branching(branches: usize) -> String {
    let arms: String = (1..=branches)
        .map(|i| format!("    if a == {i}:\n        a += 1\n"))
        .collect();

    format!("def f(a):\n{arms}    return a\n")
}

#[test]
fn a_function_that_got_simpler_does_not_come_back() {
    let dir = folder("simpler");
    fs::write(dir.join("a.py"), branching(12)).unwrap();
    fs::write(dir.join(".oml.yml"), "checks:\n  max-complexity: 5\n").unwrap();
    lint(&dir, &["--write-baseline", "base.json"]);
    fs::write(dir.join("a.py"), branching(10)).unwrap();

    let again = lint(&dir, &["--baseline", "base.json"]);

    assert_eq!(again.status.code(), Some(0), "{}", out(&again));
}

#[test]
fn recorded_findings_that_are_gone_are_reported() {
    let dir = folder("stale");
    fs::write(dir.join("a.py"), LOOP).unwrap();
    lint(&dir, &["--write-baseline", "base.json"]);
    fs::write(dir.join("a.py"), "def f(xs):\n    return xs\n").unwrap();

    let again = lint(&dir, &["--baseline", "base.json"]);

    assert!(String::from_utf8_lossy(&again.stderr).contains("no longer exist"));
}
