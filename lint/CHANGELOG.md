# Changelog

All notable changes to old-man-lint are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Its releases are tagged `lint-v<version>`, apart from the plugin's.

## [Unreleased]

### Changed

- `file-order` asks every language for the constants first, then the global variables, and both above the types and functions of the file. A declaration that uses a type or function of the file stays below it; in Go, only the constants of a type (an `iota` enum) and `var _` do. JavaScript and TypeScript are now ordered at the top of a file too.

## [0.2.0] - 2026-12-25

### Added

- `file-order` (all nine languages): the order the old-man rules ask for inside a file. It flags, once per file or class and at the first:
  - a constant after a function;
  - an attribute after a method, in a class;
  - a public function after a private one.
- `declare-at-top` now runs on Java.

### Fixed

- `oml-ignore` comments one under the other all reach the line below them. Before, only the last one did, so two findings on one line needed a single comment naming both.

### Changed

- The limits of the checks (`max-complexity`, `dup-threshold`, `min-dup-lines`, `max-params`, `max-locals`) go under a `checks:` key of `.oml.yml`. The old top-level keys are an unknown-field error now, so an old config says what to move. `oml config` prints them the same way.
- The `help` command is gone: `-h` and `--help` stay, and `oml help` now reads `help` as a path.

## [0.1.0] - 2026-12-20

First release.

### Added

**Checks**

- Style checks for Python, Go, JavaScript, TypeScript, Kotlin, Rust, Java, C and C++: `break-in-loop`, `return-in-loop`, `nested-if`, `too-many-params`, `one-line-function`, `global-state` and `generic-error`. A check has the same id in every language.
  - `too-many-params` flags 5 or more parameters by default (`max-params`). It does not count a trailing comma, and it counts a generic or an arrow type as one parameter.
  - `one-line-function` does not flag Go `New*` constructors or the methods of Rust and Go types, and it does not depend on a return type.
  - `global-state` does not flag Go sentinel errors, `var _`, or C++ `constexpr`, and it counts `export let` in JavaScript and TypeScript.
- Shape checks: `declare-at-top` (C, C++, Go, Rust, Kotlin) and `single-use-variable`, a variable written once and only handed on in the next statement (`return x`, `y = x`). It is not flagged inside a call or an operator, where the name can help the reader.
- `complexity` (cyclomatic, default limit 10).
- `duplication` (structural, default threshold 0.95, functions of 8 lines or more). It counts how often each shape repeats, so a long function and a short one of the same statement are not copies. One finding per group of copies, at the first one, naming the others.

**For people and for agents**

- One output line per finding, `path:line: check: message`. Files are scanned on all cores, and the output is the same on every run.
- Exit code `0` when there are no findings, `1` when there are, `2` on bad arguments, a value out of range, or a file that cannot be read. A file that is not UTF-8 is read anyway.
- `--format json`: each finding has `path`, `line`, `check`, `rule` (the id an `oml-ignore` comment accepts in the file's own language, such as `py-return-in-loop`), `symbol` (the function or variable it is about), `language` and `message`.
- Commands: `lint` (the default, so `oml src/` works), `explain [id]`, `config` and `init`. Each takes only its own options: `init --format json` is an error. `--` ends the options, `--help` and `--version` work everywhere. `lint` takes `--format json`, `--changed-since <ref>` and `--config <file>`.
- `explain` without an id lists every check; with one, it says why it exists with a bad and a good example. `config` prints the settings in force. `init` writes an example config and never overwrites one.
- `oml-ignore: <check> -- <reason>`, a comment on the finding's line or the line above, silences it. It works for every check, with the id printed in the output or with a language prefix (`go-return-in-loop`); several checks are separated by commas. Only comments count: a string that holds the text names nothing.
- `unused-ignore`: an `oml-ignore` comment that names no check, or finds nothing on its line or the next. A comment for a check turned off in the config is not reported.
- `--summary`: findings counted per check and per folder, as text or JSON.
- `--write-baseline FILE` and `--baseline FILE` (or `baseline:` in the config) record the findings a project has accepted and show only new ones. A finding is identified by path, check and the function or variable it is about, not by line, so it does not come back when the code moves or the function gets simpler. A recorded finding that no longer exists is reported.

**Configuration**

- `.oml.yml`: `ignore`, `disable`, `overrides` (another `disable` for some paths), `baseline`, `max-complexity`, `dup-threshold`, `min-dup-lines`, `max-params` and `max-locals`. An unknown key, an unknown check id or a value out of range is an error. `disable: [complexity]` or `[duplication]` also skips the work.
- `oml.schema.json`, a JSON Schema of the config file, and `.oml.example.yml`, which `init` writes and which changes nothing until it is edited.
- Respects every `.gitignore`.
- `install.sh`, with SHA-256 verification, for macOS, Linux and Windows through Git Bash.
