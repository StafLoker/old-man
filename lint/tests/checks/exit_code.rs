use crate::common::temp;
use std::fs;
use std::process::Command;

fn exit_code_on(name: &str, source: &str) -> i32 {
    let dir = temp("exit", name);

    fs::write(dir.join("a.py"), source).unwrap();
    Command::new(env!("CARGO_BIN_EXE_oml"))
        .arg(dir.join("a.py"))
        .current_dir(&dir)
        .status()
        .unwrap()
        .code()
        .unwrap()
}

#[test]
fn clean_code_exits_with_zero() {
    assert_eq!(
        exit_code_on(
            "clean",
            "def f(xs):\n    total = 0\n    for x in xs:\n        total += x\n    return total\n",
        ),
        0
    );
}

#[test]
fn findings_exit_with_one() {
    assert_eq!(
        exit_code_on(
            "findings",
            "def f(xs):\n    for x in xs:\n        return x\n"
        ),
        1
    );
}

#[test]
fn a_path_that_cannot_be_read_exits_with_two() {
    let status = Command::new(env!("CARGO_BIN_EXE_oml"))
        .arg("/no/such/path/a.py")
        .status()
        .unwrap();

    assert_eq!(status.code(), Some(2));
}

#[test]
fn a_file_that_is_not_utf8_is_still_checked() {
    let dir = temp("exit", "latin1");
    let source = b"/* \xf1 */\nint f(int a) {\n    for (;;) { return a; }\n}\n";

    fs::write(dir.join("a.c"), source).unwrap();
    let code = Command::new(env!("CARGO_BIN_EXE_oml"))
        .arg(".")
        .current_dir(&dir)
        .status()
        .unwrap()
        .code();

    assert_eq!(code, Some(1));
}
