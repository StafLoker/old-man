---
name: readme
description: >
  Writes or updates the README.md of a software project as its preview for
  newcomers and developers alike: a centred title block, a short description,
  features, install or quick start, usage, development commands, dependencies
  and the license. Use it whenever the task is to create, rewrite, refresh or
  review a README ("write the README", "update the readme"), and after changes
  to the commands, options, requirements or dependencies a README lists. Not
  for the pages a README links to: developer and operator docs are tech-docs,
  end-user manuals are user-manual.
---

# README

README = preview of the whole project, not its documentation. One screen: what it is, whom for, what it can do; then shortest way to run it and the commands to work on it. Depth lives in `docs/`: a README repeating the docs goes stale twice; one sending the reader to the code has failed.

Two readers, in order: someone deciding if the project is for them (description, features, screenshot, install, usage), then someone about to work on it (development, dependencies). The first reads one screen and leaves: everything that decides goes there.

## Step 0: Establish context

- **Read before writing** what the project has, wherever it keeps it:
  - the documents that say what it is and for whom: product or design notes, the agent instructions, the current README;
  - how it is built and run: the dependency manifest (`pyproject.toml`, `package.json`, `go.mod`…), build files and scripts, CI workflows, the sample configuration;
  - its rules and release: contributing and security notes, changelog, licence, the docs folder;
  - the git remote, for URLs.
- **Copy what exists:** language, heading level, logo and tagline habit. README is in the language of the project's users and other docs; never mix two.
- **Facts come from code and config.** Write no command, version, port, URL, badge, licence or screenshot you did not confirm; mark doubtful ones `TODO(author): <what to confirm>` in place, so a search for `TODO` finds them; list them at the end.

Pick mode, say which: **Write** (no README) or **Update** (keep order and wording of what is still true; change only what is stale or missing).

## Shape

Keep this order; drop a part with no content. A README says three things: what the project is, commands to run it and work on it, and the one or two things only this project needs the reader to know (brands, release secrets, how it works in four steps). Nothing else.

1. **Title block**, in one `<div align="center">`, for app, CLI, service or website: name in `<h1><b>…</b></h1>`, one-line tagline in `<i>~ … ~</i>`, logo above if the file exists. Links row and badges only when real (release, licence, CI). A library may use plain `# Name`. Skeletons: `references/readme-templates.md`.
2. **Description:** one to three sentences (what, for whom, does what), then the constraint to know at once (platform, interface language, "offline"). Screenshot here if there is a UI.
3. **Features:** bullets, each a concrete capability or limit. Names and numbers, no adjectives.
4. **Install or quick start:** commands that work from a clean checkout, in order, with what the reader sees at the end. Shortest path; options go to the docs.
5. **Usage:** CLI: commands, a table of the flags that matter, exit codes; library: smallest working example; service: how to start it.
6. **Configuration:** only what the project needs to start: required variables, keys or secrets (name, meaning, where set), and a link to the sample file (`config.example.ini`, `.env.template`). Not the whole file: sample and docs do that.
7. **Development:** requirements, then commands to build, test, lint, format (table, or fenced block with one comment per line), a line on CI, one link to branch and commit rules.
8. **Dependencies:** table of name, link, licence, use. No copied versions: link the manifest.
9. **License:** one line, name and link to the file.

Adapt to the project:

- **App with a UI:** screenshot, user-facing features first, user install before contributor development.
- **CLI:** usage, flags, exit codes carry the weight.
- **Library:** features, requirements, integration, quickstart in code.
- **Tool an agent installs or runs** (CLI, MCP server, plugin, skill): install in two parts. First the prompt for the agent: the line "Copy this into your coding agent:" and a `text` block with one sentence giving the exact install command, asking to show it for approval, then to verify the install with a named command. Then the same command and manual steps for a person. One command; never describe the steps twice.
- **Service:** configuration, deployment in its shortest form, the port and who may reach it.
- **Monorepo:** root README says in one paragraph what the parts are, how they fit, how to build all; each part has its own README. No table of folders.

## Writing rules

- **Preview, not manual.** More than a screenful on one topic moves to `docs/`; README keeps one sentence and the link.
- **No index.** README lists no docs, folders or files of the repository: their names already say what is in them. A link only where a topic is cut short.
- **Concrete and short.** "Reads `config.ini` and falls back to defaults", not "flexible configuration". No marketing words; a line stays only if the reader needs it to decide or run. Define a term the reader may not know where it first appears.
- **Copy-pasteable.** One command per line, short `#` comment where it helps, `<placeholders>` in angle brackets.
- **Only what starts or decides.** Every option, flag and config variable belongs in the sample file or docs. README has the commands of the first run and of daily work.
- **Tables for columns:** options, exit codes, variables, secrets, dependencies.
- **One heading level for sections** across the file.
- **Volatile values** (versions, counts, long lists) link to their source file, so they cannot drift.
- **Say a risk once, where it applies:** port open to the local machine, secret stored in clear, step that deletes data.

## Before finishing

- [ ] Every command, path, script name, link exists (open the file; run the command when safe)
- [ ] First command a newcomer runs works from a clean checkout
- [ ] Description, features, usage agree with the code, not the old README
- [ ] Sections in the order above, one heading level, one language
- [ ] No badge, screenshot, URL or licence that is not real
- [ ] Nothing a docs page already says in full, no whole configuration file, no list of docs, folders or files
- [ ] Every `TODO(author)` listed in the report
