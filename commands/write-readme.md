---
description: Write or update the project README with the readme skill
argument-hint: [update] [directory]
disable-model-invocation: true
allowed-tools: Read, Glob, Grep, Write, Edit, Skill, Bash(git log:*), Bash(git remote:*), Bash(git ls-files:*)
---

Make the README of the project in the directory in `$ARGUMENTS` (default: the current one). Use the `readme` skill (`skills/readme/SKILL.md`): read it first and follow it.

- First word `update`, or a README already exists: **Update** mode (keep what is still true, change what is stale, add what is missing).
- No README and no `update`: **Write** mode.

Documentation pages are other skills: developer and operator docs are the `tech-docs` skill, end-user manuals the `user-manual` skill. Do not write them here, and do not list them in the README.

Finish with what you wrote or changed and every `TODO(author)` item.
