---
description: Write, review, fix or update end-user documentation with the user-manual skill
argument-hint: <create|review|fix|update> [what or where]
disable-model-invocation: true
allowed-tools: Read, Glob, Grep, Write, Edit, Agent, Skill, Bash(git log:*), Bash(git diff:*), Bash(git tag:*), Bash(git status:*), Bash(git ls-files:*)
---

Work on this software's end-user documentation with the `user-manual` skill (`skills/user-manual/SKILL.md`): read it first and follow it.

The first word of `$ARGUMENTS` picks the action; the rest is its target. No arguments: ask which action in one line and stop.

## create `<what>`

Skill mode **Write**. `<what>` is one of:

- `start-here`: what it is, who it is for, what you need, the paths.
- `quick-start`: the happy path to a first success.
- `install`: install, upgrade and uninstall.
- `section <area>`: the index page of one area of the product, with a "Which one?" table when the area offers several ways to do the same thing.
- `concepts`: the few terms the user must understand first, in the order they meet them.
- `task <goal>`: one task page for one user goal ("restore a backup", not "the Backup menu").
- `reference <area>`: what the reader looks up in the product (settings, roles and permissions, shortcuts, limits), as tables. Exit codes and other things only scripts need are not user reference.
- `troubleshooting` or `faq`.
- `glossary`.
- `security`: security, legal and support contact, apart from the steps.
- `all` or empty: the whole set the product needs, in the skill's order.

List the user goals first and group them by area of the product. Read the code and the interface text before writing. If the page exists, say so and switch to `update`.

## review `[path]`

Skill mode **Fix**, steps 1 and 4 only: run the skill's `references/checks.md` on `[path]` (default: all user docs) and report. Change nothing.

## fix `[path]`

Skill mode **Fix**: report the findings, then repair them. Keep the facts as they are, since the author knows them; where information is missing, say what.

## update `[git ref]`

Skill mode **Update** over `[git ref]..HEAD`. Default: from the latest tag. Run it per finished change or release, not per commit. Read a long range as in step 1 of `commands/changelog.md`. Only user-visible changes reach the docs.

## Every action

- A UI cannot be seen from code, and a wrong label sends the reader to a screen that does not exist: take labels from the source, the app or screenshots. Mark what you could not confirm `TODO(author): <what to confirm>`.
- Developer and operator docs are another skill: say that it is the playbook `commands/docs.md` and stop. The README too: `commands/write-readme.md`.
- Report the pages changed, added or removed, the user-visible changes with no page yet, and every `TODO(author)` item.
