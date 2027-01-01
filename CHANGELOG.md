# Changelog

All notable changes to the plugin are documented here. The style linter has its own, in [`lint/CHANGELOG.md`](lint/CHANGELOG.md).

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the plugin's releases are tagged by date, `v<year>.<month>.<day>`.

## [Unreleased]

### Added

- **`/old-man:tests`** creates, reviews, updates or deletes tests with the test rules of `project-conventions` (#14).
- **`/old-man:notebook`** writes or updates a Jupyter notebook (#9).
- **Convention skills on the first draft:** in Claude Code, a prompt or an edit about code puts `project-conventions`, `backend-conventions` or `ui-ux` in front of the agent once per session, as the documentation skills already were (#8).

### Changed

- The commands `/old-man:tech-docs`, `/old-man:user-manual` and `/old-man:readme` are now `/old-man:docs`, `/old-man:manual` and `/old-man:write-readme`, and only you can run them: under the name of their skill they hid it from the agent.
- `notebooks` writes notebooks that stand on their own: no reference to the application's code, no import of local modules, and shared code stays in each notebook.
- The commit rules and `/old-man:commit` give a commit for an issue its number as the scope.
- `/old-man:review` also reviews against the other code skills the change touches, not only `old-man` (#7).
- `tech-docs` dates the pages of a docs site in the generator's last-update field and turns its display on, instead of a `verified:` line; repo docs keep `verified:` (#15).

### Fixed

- `/old-man:commit` and the commit rules commit on the branch that is checked out, `main` included, and create a branch only when asked (#16).

## [2026.12.27] - 2026-12-27

### Added

- **`project-conventions` skill**, one page per topic and read when the task touches it: logging, tests, commits, the changelog, parsing and mapping, and efficiency.
- **`backend-conventions` skill**, for the server side: the API response format, auth and users, and the command line as `<program> <group> <action>`.
- **`ui-ux` skill**, with the sign-in and set-password screens, navigation and the URL as the state of the page, the text of the interface and of What's New, and i18n.
- **`notebooks` skill**: Jupyter notebooks for developing a model that explain themselves, with the question first, imports and configuration at the top, Mermaid diagrams for structure and plots for data.
- **`readme` skill**: the README as a preview of the project, with no index of the repository.
- **Commands** in `commands/`, step-by-step playbooks that Claude Code runs as slash commands and any other agent follows by reading the file: `/old-man:review`, `/old-man:fix`, `/old-man:commit`, `/old-man:prompt`, `/old-man:init`, `/old-man:readme`, `/old-man:tech-docs`, `/old-man:user-manual` and `/old-man:whats-new`.
- **`/old-man:init`** sets up a repository from the base-repository kit, or brings one that has part of it up to date, reading the plan when there is one.
- **`old-man` references** for Java, JavaScript, Kotlin, Rust and TypeScript, and `rules.md` with the rules shared by every language.
- **old-man-lint**, a style linter for nine languages with its own releases (`lint-v*`).
- **`AGENTS.md`**, the entry point for agents other than Claude Code.
- **Hooks for documentation:** a prompt or an edit about documentation puts the rules of the matching skill (`readme`, `user-manual` or `tech-docs`) in front of the agent once per session (#2). They run on macOS, Linux and Windows, and do not fire for `CHANGELOG.md`, `WHATS_NEW.md`, `INIT_PLAN.md` or `SKILL.md`.
- **Separate releases** for the plugin and for the linter.

### Changed

- **`tech-plan` is now `project-init-plan`:** the plan is saved as `INIT_PLAN.md`, asks one question at a time, keeps its optional phases in references, ends by handing over to `/old-man:init`, and is deleted once the first release is out.
- `old-man` keeps its rules in `rules.md` and gains the file order, the rules for alias variables, overloaded operators and class constants in Python, and a shape for function documentation.
- `tech-docs` is written for the reader and adds design pages, a filesystem tree, the glossary and logging pages.
- `user-manual` is organised by area of the product, with templates written from real product manuals.
- Skills and commands no longer depend on Claude Code: they refer to each other by path or by skill name, a multiple-choice question is used only when the agent has a tool for it, and delegating to a subagent is optional.
- The plugin manifest describes every skill and command, and adds the homepage, repository, licence and keywords.

## [2026.12.2] - 2026-12-02

### Changed

- Installation is documented through the `stafloker` marketplace.
- The plugin no longer ships its own marketplace.

## [2026.10.9] - 2026-10-09

### Added

- `tech-docs` and `user-manual` skills (#2).
- `/old-man:changelog` command (#1).

## [2026.9.29] - 2026-09-29

### Added

- Hooks that put the `old-man` rules in front of the agent.
- The "data first" philosophy in the `old-man` skill.

## [2026.9.20] - 2026-09-20

First release.

### Added

- `old-man` skill: old-school senior-developer code discipline.
- `tech-plan` skill: a collaborative technical specification.
- Claude Code plugin manifest and marketplace.
- README.
