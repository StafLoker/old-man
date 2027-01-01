# Commits

Conventional Commits in every project, a personal one too: one style everywhere means nobody remembers which project writes what.

```
<type>(<scope>): <description>
```

The description is English, imperative, lowercase, no final period, at most 72 characters. The scope is the issue number when there is an issue; otherwise an area, omitted when the change has no single one.

## Rules

1. **One commit, one change.** The type says what it is; if two types fit, it is two commits.
2. **The first line says what changed, as the changelog would read it:** what the change does, not which files it touches.
3. **The body is optional.** When there is one, it explains what the diff does not: the behaviour that changed, the rule, the limit. A body that repeats the diff is left out.
4. **No trailer about who or what wrote it:** no `Co-Authored-By` naming an agent or model, no "generated with", no LLM mention, in subject or body, even if the tool would add one. The commit is the author's.
5. **Commit on the branch that is checked out,** the default one included. Create or switch a branch only when the user asks: they chose where the work goes.
6. **A commit for an issue carries its number as the scope** (`feat(#2): docs hooks`), so `git log --oneline` shows it; the body is not enough. When the commit resolves the issue, the body also says `Closes #2`.
