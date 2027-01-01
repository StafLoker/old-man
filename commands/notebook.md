---
description: Write or update a Jupyter notebook with the notebooks skill
argument-hint: <create|update> [topic or path]
disable-model-invocation: true
allowed-tools: Read, Glob, Grep, Write, Edit, Skill, Bash
---

Work on a notebook with the `notebooks` skill (`skills/notebooks/SKILL.md`): read it first and follow it.

The first word of `$ARGUMENTS` picks the action; the rest is its target. No arguments: ask which action in one line and stop.

## create `<topic or path>`

A question, a script or an experiment turned into a new notebook. When the question it answers is not clear from the request or the code, ask it in one line before writing.

## update `<path> [what changed]`

Read the whole notebook first. Change the cells the request reaches, and the text, plots and conclusion that depend on them; keep the other cells as the author wrote them. Edit it through the notebook library, not the JSON. An output that no longer matches its cell is stale: run the notebook again, or clear it and say so.

## Every action

Finish with the cells added, changed and removed, whether the notebook ran from a clean kernel, and what was not run.
