<div align="center">
   <h1><b>old-man-lint</b></h1>
   <p><i>~ Style linter for the old-man rules ~</i></p>
</div>

`oml` finds, in 9 languages and with one binary, the code shapes the [old-man](../skills/old-man/SKILL.md) skill forbids: `return` or `break` inside a loop, mutable global state, nested `if`, long parameter lists, generic errors and a few more. It checks style and design, not correctness: no types, no bugs, no formatting. Run it before the project's own linter and before the tests.

# Features

- Nine languages: Python, Go, JavaScript, TypeScript, Kotlin, Rust, Java, C and C++
- Shape checks no rule can express: locals declared after code, a variable written and returned at once
- Cyclomatic complexity and structural duplication per function
- Made to be run by an agent: JSON output, exit code `1` when there are findings, `--changed-since <ref>`
- Scans files on all cores, and prints the same output on every run
- Respects every `.gitignore`; the rest goes in an optional `.oml.yml`

# Installation

For macOS, Linux and Windows (Git Bash):

```bash
curl -fsSL https://raw.githubusercontent.com/StafLoker/old-man/main/lint/install.sh | bash
```

Copy this into your coding agent:

```text
Install old-man-lint by running `curl -fsSL https://raw.githubusercontent.com/StafLoker/old-man/main/lint/install.sh | bash`. Show me the command for approval, then check the installation with `oml --help`.
```

The archives are also in the [releases](https://github.com/StafLoker/old-man/releases).

# Usage

```bash
oml src/                 # a folder or files
oml --format json src/   # as JSON, for a program or an agent
```

Each finding is one line, `path:line: check: what is wrong and how to fix it`:

```
bad.py:6: return-in-loop: return inside a loop. Put the exit condition in the loop header and return once, after it.
```

| Command          | Does                                                                 |
| ---------------- | -------------------------------------------------------------------- |
| `lint <path>...` | Check files or folders. The default: the word can be left out        |
| `explain [ID]`   | List the checks, or say why one exists with a bad and a good example |
| `config`         | The settings in force and the file they came from                    |
| `init`           | Write an example `.oml.yml` here, and never overwrite one            |

| Option of `lint`        | Meaning                                                         |
| ----------------------- | --------------------------------------------------------------- |
| `--format text\|json`   | How findings are printed (default `text`)                       |
| `--changed-since REF`   | Only the files git says changed since `REF`, and the new ones   |
| `--summary`             | Count findings per check and per folder instead of listing them |
| `--write-baseline FILE` | Record the findings of this run in `FILE`                       |
| `--baseline FILE`       | Hide the findings recorded in `FILE`; only new ones are shown   |
| `--config FILE`         | Use this file instead of the nearest `.oml.yml`                 |

A folder named like a command is written `./init`. `--help` and `--version` work everywhere.

Exit code `0` means no findings, `1` findings, `2` bad arguments or a file that could not be read.

# Checks

| Check                             | Finds                                                                                                   |
| --------------------------------- | ------------------------------------------------------------------------------------------------------- |
| `break-in-loop`, `return-in-loop` | `break` or `return` inside a loop                                                                       |
| `global-state`                    | Mutable state at module or file scope; constants are fine                                               |
| `nested-if`                       | An `if` whose only content is another `if`, with no `else`                                              |
| `too-many-params`                 | 5 or more parameters                                                                                    |
| `one-line-function`               | A function whose body is one `return`                                                                   |
| `generic-error`                   | A generic error type: `raise Exception`, `throw new Error`, `Result<_, String>` and the like            |
| `declare-at-top`                  | More than 3 locals and one declared after the first statement of logic (C, C++, Go, Java, Rust, Kotlin) |
| `single-use-variable`             | A variable written once and only handed on in the next statement: `return x`, `y = x`                   |
| `file-order`                      | A constant or a global after a type or a function, a constant after a global, an attribute after a method, or a public function after a private one |
| `complexity`                      | A function with a cyclomatic complexity above 10                                                        |
| `duplication`                     | Functions that are almost the same; one finding per group                                               |
| `unused-ignore`                   | An `oml-ignore` comment that names no check, or finds nothing on its line or the code below it          |

The checks are heuristics on syntax, so a finding is a place to look, not a verdict. To accept one finding, start a comment with `oml-ignore: <check> -- <reason>` on its line or the line above (`#` in Python, `//` in the rest); comments one under the other speak of the line below all of them. It works for every check, and several are separated by commas. A comment that names no check, or finds nothing there, is reported as `unused-ignore`, so dead comments do not pile up. To accept many findings, record them with `--write-baseline`, or turn the check off in the config.

```python
def first_even(numbers):
    for n in numbers:
        if n % 2 == 0:
            # oml-ignore: return-in-loop -- the first match ends the search
            return n
    return None
```

The comment goes on the line the finding names (here the `return`), or at the end of that line. Several checks go in one comment, separated by commas: `oml-ignore: nested-if, too-many-params -- reason`.

# Configuration

Put a `.oml.yml` in the project root to ignore paths, turn checks off or change a limit. [`.oml.example.yml`](.oml.example.yml) has every key with its default.

```yaml
ignore: [vendor/]
disable: [one-line-function]
overrides:
  - paths: [tests/]
    disable: [declare-at-top, file-order]
checks:
  max-complexity: 15
```

# Development

Needs Rust 1.85 or newer and the [`ast-grep`](https://ast-grep.github.io/guide/quick-start.html) CLI.

```bash
cargo test --release                                                     # tests of the Rust checks
ast-grep test --config tests/config/sgconfig.yml --skip-snapshot-tests   # tests of the rules
oml src                                                                  # the tool lints its own source
```

# Dependencies

| Name | Licence | Used for |
| ---- | ------- | -------- |
| [ast-grep](https://github.com/ast-grep/ast-grep) | MIT | Parsing the nine languages and running the style rules |
| [clap](https://github.com/clap-rs/clap) | MIT or Apache-2.0 | The command line |
| [rayon](https://github.com/rayon-rs/rayon) | MIT or Apache-2.0 | Scanning files on all cores |
| [ignore](https://github.com/BurntSushi/ripgrep/tree/master/crates/ignore) | Unlicense or MIT | Walking folders and reading `.gitignore` |
| [serde](https://github.com/serde-rs/serde), [serde-saphyr](https://github.com/bourumir-wyngs/serde-saphyr), [serde_json](https://github.com/serde-rs/json) | MIT or Apache-2.0 | The config file and the JSON output |

The versions are in [`Cargo.toml`](Cargo.toml).

# License

Apache-2.0 — see [LICENSE](../LICENSE).
