---
description: Commit the staged changes with a Conventional Commits message, written from the diff
argument-hint: [hint about why the change was made]
disable-model-invocation: true
allowed-tools: Read, Bash(git status:*), Bash(git diff:*), Bash(git log:*), Bash(git commit:*)
---

Commit what is staged, with a message following the commit rules of `project-conventions` (`skills/project-conventions/references/commits.md`). Read that file first.

## 1. Look at what is staged

```bash
git status --short
git diff --cached
```

- Nothing staged: say so, show `git status --short`, stop. Do not stage files for the user; what goes in a commit is their decision.
- Some changes staged, others not: commit only the staged ones and say at the end what was left out.

If the staged changes mix two unrelated things (a feature and a fix, a refactor and new behaviour), say so and propose a split. Do not commit until the user decides: one commit is one change.

## 2. Match the project

Read `git log --oneline -10`; copy the scope names it uses and how it refers to issues. If the history is not Conventional Commits, still write this format: it is the rule across projects.

## 3. Write the message

```
<type>(<scope>): <short description>
```

- The type says what the change is (`feat`, `fix`, `chore`, `docs`, `refactor`, `test`, `style`, `ci`).
- The description is English, imperative, lowercase, no final period, at most 72 characters, and says what the change does, not which files it touches.
- A body only when the diff does not explain itself: the behaviour that changed, the rule, the limit. If `$ARGUMENTS` gives the reason, it goes in the body.
- **No line naming who or what wrote it:** no `Co-Authored-By`, no "generated with", no agent, model or LLM, even if your tool would add one. The commit is the author's, and the project history should read the same whoever typed it.

## 4. Commit

Run `git commit -m "<subject>"` (a second `-m` for the body). No push, no amend, no skipping hooks.

If a pre-commit hook fails, show its output and stop: the commit did not happen. Fix the cause and run it again.

End with the commit's hash and subject on one line.
