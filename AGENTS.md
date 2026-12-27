# AGENTS.md

Guidance for AI agents working in this repo: how old-man is built and how to change it. What it is for: `README.md`.

## Project

Skills for disciplined software work (plain Markdown, usable by any coding agent), playbooks in `commands/`, hooks for Claude Code, and `oml`, a style linter in Rust that checks the mechanical rules of the `old-man` skill in nine languages.

## Before writing code

Read `skills/old-man/SKILL.md` and follow it for every source file you write or edit. Its rules are in `skills/old-man/references/rules.md`, the habits of each language in `skills/old-man/references/<language>.md`. If `oml` is installed, run `oml <path>` on what you wrote and fix what it reports.

## Skills

Read a skill's `SKILL.md` when the task matches; open its `references/` files only when `SKILL.md` points to them.

| Task | Skill |
| --- | --- |
| Write or edit code | `skills/old-man` |
| Logging, tests, commits, changelog, parsing, efficiency | `skills/project-conventions` |
| API responses, auth and users of a server, and its command line | `skills/backend-conventions` |
| Screens and interface (sign-in, navigation), the text on them, i18n and What's New | `skills/ui-ux` |
| Plan a project or write a specification (then set up its repository with `commands/init.md`) | `skills/project-init-plan` |
| README | `skills/readme` |
| Documentation for developers and operators | `skills/tech-docs` |
| Documentation for end users | `skills/user-manual` |
| Jupyter notebooks for models and experiments | `skills/notebooks` |

## Playbooks

The files in `commands/` are step-by-step tasks: read the file and follow it, with the user's request in place of `$ARGUMENTS` (`$1` and `$2` are its first and second words). Ignore the header between the `---` lines; it only configures Claude Code. Where a step says to delegate to a subagent, do it only if your agent can; otherwise do it yourself.

| Task | File |
| --- | --- |
| Review code against the rules, numbered findings with a verdict | `commands/review.md` |
| Fix what the linter reports, until it reports nothing | `commands/fix.md` |
| Commit the staged changes with a Conventional Commits message | `commands/commit.md` |
| Add a CHANGELOG entry from the git changes | `commands/changelog.md` |
| Add release notes for the people who use the software | `commands/whats-new.md` |
| Rewrite a rough prompt into a clear one | `commands/prompt.md` |
| Set up a repository with the base-repository kit, or update it | `commands/init.md` |
| Write or update the README | `commands/readme.md` |
| Write or update the technical docs | `commands/tech-docs.md` |
| Write or update the user manual | `commands/user-manual.md` |

## Commands

```sh
cargo test --release --manifest-path lint/Cargo.toml                                 # tests of the Rust checks
ast-grep test --config lint/tests/config/sgconfig.yml --skip-snapshot-tests         # tests of the style rules
oml .                                                                                # the repository against its own rules
pre-commit run --all-files                                                           # fmt, clippy, tests, rules, self-lint
MODEL=haiku evals/cases.sh [case ...]                                                # what a model does with each skill and command; spends tokens
```

## Before you finish

- `oml .` reports nothing, and `pre-commit run --all-files` passes when `lint/` changed.
- A skill or command you changed still follows the rules of the Conventions section; a path you renamed is renamed everywhere (`grep` the old name).
- `CHANGELOG.md` has the change if users of the plugin notice it; `lint/CHANGELOG.md` for the linter.
- A new check in `lint/` has its test and its entry in `lint/README.md`.

## Code map

| Folder | What lives there |
| --- | --- |
| `skills/` | One folder per skill: `SKILL.md` and its `references/`. A skill may name another skill, never depend on its files being installed |
| `commands/` | Playbooks, one file each. They refer to skills by path |
| `hooks/` | `hooks.json` and `docs-rules.js`, for Claude Code only |
| `lint/` | The `oml` crate with its own `CHANGELOG.md`, tests and releases |
| `evals/` | Cases that run a model; `evals/out/` is not committed |
| `refs/` | Other projects kept for reading; ignored by git, do not edit |

## Non-obvious decisions

- **Skills must work in any agent, not only Claude Code.** A thing specific to Claude Code (a slash command, a tool name) appears only in parentheses after its portable name. `AGENTS.md` is the portable entry.
- **`hooks/hooks.json` is settled:** do not edit it unless asked. Hooks must run on macOS, Linux and Windows, so scripts are Node, not shell.
- **Descriptions carry the triggers, in English only.** An agent decides from the description whether to open a skill; the body is read after.
- **An exception to a lint rule goes in `.oml.yml`,** never hard-coded in the linter: a justified finding is fine, the linter is triage.
- **The body of `skills/tech-docs/SKILL.md` (without its frontmatter) stays under about 9.8 KB:** a hook injects it whole, and hook output is capped.
- **No `Co-Authored-By` or other agent line in a commit,** even if the tool would add one.

## Conventions

- Skill rules are sentences with their reason, no capitalised MUST or NEVER. `SKILL.md` under 500 lines, references one level deep, rules generic across languages and frameworks.
- Anything unconfirmed is `TODO(author): <what to confirm>`, the one marker.
- Commits: Conventional Commits, signed, one change each. Rules: `skills/project-conventions/references/commits.md`.

## Releases and versions

- The plugin is tagged by date, `v<year>.<month>.<day>`; the tag must equal `version` in `.claude-plugin/plugin.json`, or the release workflow fails.
- The linter is tagged `lint-v<version>`; the tag must equal `version` in `lint/Cargo.toml`.
- Each release has its section in the matching `CHANGELOG.md`. Rules: `skills/project-conventions/references/changelog.md`.
