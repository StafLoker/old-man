<div align="center">
   <img width="200" src="logo.png" alt="Old Man logo">
   <h1><b>Old Man</b></h1>
   <p><i>~ Write code like a senior who's been woken at 3am by someone else's clever code ~</i></p>
   <p align="center">
      <a href="https://github.com/StafLoker/old-man/releases?q=v20&expanded=true">Plugin releases</a>
      ·
      <a href="https://github.com/StafLoker/old-man/releases?q=lint-v&expanded=true">Linter releases</a>
   </p>
</div>

<div align="center">
   <a href="https://github.com/StafLoker/old-man/blob/main/LICENSE"><img src="https://img.shields.io/github/license/StafLoker/old-man.svg?style=flat" alt="license"/></a>
   <a href="https://github.com/StafLoker/old-man/releases?q=v20&expanded=true"><img src="https://img.shields.io/github/v/release/StafLoker/old-man?filter=v*&label=plugin&style=flat" alt="latest plugin release"/></a>
   <a href="https://github.com/StafLoker/old-man/releases?q=lint-v&expanded=true"><img src="https://img.shields.io/github/v/release/StafLoker/old-man?filter=lint-v*&label=oml&style=flat" alt="latest linter release"/></a>

   <p>A collection of agent skills for disciplined, no-nonsense software engineering.</p>
</div>

# What Old Man does

Agents write code that works and is hard to read: clever one-liners, early returns scattered through a function, hidden global state, errors nobody can tell apart. Old Man makes the agent write it the plain way from the first draft, and checks the result.

It gives your agent skills for writing code, plans and documentation, commands for reviews and release notes, and old-man-lint, a style linter in one binary for nine languages. In Claude Code, hooks put the rules in front of the agent on every session, so nothing depends on a skill being picked up.

# Skills

Each skill is a folder with a `SKILL.md` and a `references/` folder the agent opens when the task needs it. A skill that needs another names it.

- **[old-man](skills/old-man/SKILL.md)**: the discipline of an old-school senior developer, applied while writing code in any language: data first, few exit points, explicit loop conditions, no global state, differentiated errors, minimal comments.
- **[project-conventions](skills/project-conventions/SKILL.md)**: what every project shares, one page per topic: logging, tests, commits, changelog, parsing and mapping, efficiency.
- **[backend-conventions](skills/backend-conventions/SKILL.md)**: the server side: the API response format, auth and users, and the command line (`<program> <group> <action>`).
- **[ui-ux](skills/ui-ux/SKILL.md)**: screens and interface: sign-in and set-password screens, navigation and the URL, the text of the interface and of What's New, and i18n.
- **[project-init-plan](skills/project-init-plan/SKILL.md)**: a technical plan written with you before the code exists. You decide, the agent asks one question at a time and writes the plan; it ends with the answers that `init` needs to set the repository up from the [base-repository](https://github.com/StafLoker/base-repository) kit.
- **[readme](skills/readme/SKILL.md)**: writes and updates the README as a preview of the project.
- **[tech-docs](skills/tech-docs/SKILL.md)**: developer and operator documentation, one reader need per page, checked against the code.
- **[user-manual](skills/user-manual/SKILL.md)**: end-user documentation: task-first pages, numbered steps with a visible result, troubleshooting.
- **[notebooks](skills/notebooks/SKILL.md)**: Jupyter notebooks for models and experiments that explain themselves, from the question to a conclusion that answers it.

In Claude Code the plugin also ships hooks (`hooks/hooks.json`): the rules of `old-man` are injected at session start, every prompt gets a short reminder, and a prompt or an edit about documentation injects the rules of the matching docs skill once per session.

# Commands

Step-by-step playbooks in [`commands/`](commands/). Claude Code runs them as slash commands; any other agent reads the file and follows it, as [`AGENTS.md`](AGENTS.md) says.

| Command | What it does |
| --- | --- |
| `/old-man:review [path \| git ref]` | Reviews code against the `old-man` rules: runs `oml`, then looks for what a linter cannot see. One line per finding, nothing is changed |
| `/old-man:fix [path \| git ref]` | Runs `oml` and fixes what it reports, until it reports nothing. Behaviour does not change |
| `/old-man:commit [reason]` | Commits what is staged with a Conventional Commits message written from the diff, with no mention of an agent |
| `/old-man:prompt <rough prompt>` | Rewrites a rough prompt into a clear one, using the repository's `AGENTS.md`, `CONTRIBUTING.md` and `README.md`. Does not run it |
| `/old-man:init [kit]` | Sets up the repository with the base-repository kit (git and editor config, pre-commit, CI, issue templates, agent and project documents), or updates one that already has some of it |
| `/old-man:readme [update] [dir]` | Writes or updates the project README with the `readme` skill |
| `/old-man:tech-docs <create\|review\|fix\|update> [target]` | Developer and operator docs with the `tech-docs` skill |
| `/old-man:user-manual <create\|review\|fix\|update> [target]` | End-user documentation with the `user-manual` skill |
| `/old-man:changelog <version> [since-ref]` | Writes the `CHANGELOG.md` entry for a version from the git history since the last tag |
| `/old-man:whats-new <version> [since-ref]` | Writes the `WHATS_NEW.md` section for the people who use the software, from the changelog or the git history |

# Style linter

[`lint/`](lint/README.md) is old-man-lint, one Rust binary that checks the mechanical rules of `old-man` in C, C++, Go, Rust, JavaScript, TypeScript, Python, Kotlin and Java: `break` or `return` inside a loop, mutable global state, nested `if`, long parameter lists, generic errors, locals declared after code, cyclomatic complexity and duplicated functions.

```bash
oml path/to/code        # one line per finding, with the fix
```

Settings and the paths to ignore go in an optional `.oml.yml`; the `.gitignore` files are always respected. The skill asks the agent to run it, then the project's own linter, then the tests, before handing code back (see _Before handing back_ in the skill). The full list of checks, options and exit codes is in [`lint/README.md`](lint/README.md).

# Installation

Copy this into your coding agent:

```text
Set up old-man in this project. Install old-man-lint by running `curl -fsSL https://raw.githubusercontent.com/StafLoker/old-man/main/lint/install.sh | bash`. Then install the skills: in Claude Code, give me the two commands `/plugin marketplace add StafLoker/claude-plugins` and `/plugin install old-man@stafloker` to run myself; in another agent, clone https://github.com/StafLoker/old-man and copy the folders of `skills/` to where you read skills. Show me the plan for approval, then check the installation with `oml --help`.
```

By hand:

## Style linter

```bash
curl -fsSL https://raw.githubusercontent.com/StafLoker/old-man/main/lint/install.sh | bash
oml --help
```

The script picks the archive for your platform (macOS, Linux, Windows through Git Bash), checks its SHA-256 and puts `oml` on your `PATH`. Other ways to install it are in [`lint/README.md`](lint/README.md#installation).

## Claude Code

Installs and updates through `/plugin`, from the [StafLoker/claude-plugins](https://github.com/StafLoker/claude-plugins) marketplace:

```
/plugin marketplace add StafLoker/claude-plugins
/plugin install old-man@stafloker
```

Update later with `/plugin marketplace update stafloker`, or check for updates from the `/plugin` menu.

## Other agents

Clone the repository and copy or symlink the folders of `skills/` to where your agent reads skills or rules. Each `SKILL.md` is plain Markdown with a YAML frontmatter (`name`, `description`): read it directly, or paste it into the agent's rules file if it has no skills mechanism.

[`AGENTS.md`](AGENTS.md), at the root, is the entry point for agents that read that file (Codex, Kimi and others): it says which skill to read for each task and how to follow the playbooks in `commands/`. Only the hooks, the plugin manifest and the `/old-man:` command names are specific to Claude Code.

```bash
git clone git@github.com:StafLoker/old-man.git
```

Update later with `git pull`.

# Development

```bash
cd lint && cargo test --release     # tests of the linter's checks
MODEL=haiku evals/cases.sh [case ...]   # what a model does with each skill and command
```

`evals/` runs each case in a throwaway directory and keeps the answer, the tools called, the files left and a PASS or FAIL with the reason, under `evals/out/<model>/<case>/` (not committed). `PLUGIN=off` runs a case without the plugin, to compare; it is only meaningful for the `old-man-*` cases that write code. The runs spend tokens.

# License

Apache-2.0 — see [LICENSE](LICENSE).
