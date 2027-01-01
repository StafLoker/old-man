---
description: Write, review, fix or update developer and operator docs with the tech-docs skill
argument-hint: <create|review|fix|update> [what or where]
disable-model-invocation: true
allowed-tools: Read, Glob, Grep, Write, Edit, Agent, Skill, Bash(git log:*), Bash(git diff:*), Bash(git tag:*), Bash(git status:*), Bash(git ls-files:*)
---

Work on this project's documentation with the `tech-docs` skill (`skills/tech-docs/SKILL.md`): read it first and follow it.

The first word of `$ARGUMENTS` picks the action; the rest is its target. No arguments: ask which action in one line and stop.

## create `<what>`

Skill mode **Write**. `<what>` is one of:

- `architecture`: the architecture overview.
- `component <name>`: one component page.
- `quickstart`: the integrator's first working result.
- `howto <task>`: one how-to (setup, build, run, test, debug, deploy, release, ...).
- `design <mechanism>`: how one part works inside: a flow, an algorithm, a protocol.
- `reference <area>`: configuration, CLI, API (with its overview page), errors, ports, environment variables.
- `troubleshooting`: symptoms of integrators and operators, each with its fix.
- `decision <title>`: a decision record.
- `glossary`: the glossary.
- `filesystem`: the paths the application manages.
- `logging`: the log format and levels.
- `section <area>`: the index page of an area (docs site).
- `all` or empty: the whole doc set the scope needs.

Say first whether the target is repo docs or a docs site. Read the code before writing. If the page exists, say so and switch to `update`.

## review `[path]`

Skill mode **Fix**, steps 1 and 4 only: run the skill's `references/checks.md` on `[path]` (default: all docs) and report. Change nothing.

## fix `[path]`

Skill mode **Fix**: report the findings, then repair them. Keep the facts as they are, because the author knows them and you may not; leave `TODO(author): ...` where knowledge is missing.

## update `[git ref]`

Skill mode **Update** over `[git ref]..HEAD`. Default: from the oldest page date (`verified:`, or the last-update date of a docs site). Run it per finished change or release, not per commit. Read a long range as in step 1 of `commands/changelog.md`.

## Every action

- End-user docs are another skill: say that it is the playbook `commands/manual.md` and stop. The README too: `commands/write-readme.md`.
- Mark what you could not confirm `TODO(author): <what to confirm>`. Date each page written or updated with today, as the skill says: `verified:` in repo docs, the last-update field in a docs site.
- Report the pages changed, added or removed, and every `TODO(author)` item.
