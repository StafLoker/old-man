---
description: Run oml on the code and fix what it reports, until it reports nothing
argument-hint: [path | git ref]
allowed-tools: Read, Edit, Glob, Grep, Bash(oml:*), Bash(git diff:*), Bash(git status:*), Bash(git ls-files:*)
---

Fix the style findings of `oml` in the target, following the `old-man` skill. `review` only reports; this changes the code.

## 1. Pick the target

- `$ARGUMENTS` is a path: those files.
- A git ref: the files changed since it (`git diff --name-only <ref>`).
- Empty: the uncommitted changes (`oml --changed-since HEAD`, or `git diff --name-only HEAD` plus the untracked files from `git status --short`).

No files: say so and stop. Fix only the target; findings in code the user did not point at are not yours to touch.

## 2. Run the linter

If `oml` is not on the PATH, say it must be installed (steps in `lint/README.md`) and stop: there is nothing to fix against.

```bash
oml <target paths>
```

Each line is `path:line: check: message`. No lines: say `No findings` and stop. `oml explain <check>` says why a check exists, with a bad and a good example.

## 3. Fix

Read `skills/old-man/SKILL.md`, `skills/old-man/references/rules.md` and the file language's reference. Fix each finding at its cause the way the rules describe: restructure the loop instead of leaving a `break` in it, merge the nested `if`, group the parameters into a type, move the global into the scope that owns it.

- **Behaviour does not change.** A fix needing a decision (a signature used by other callers, two functions that look alike but should differ) is not applied: report it with the reason.
- A fix must not trade one finding for another. The shortest rewrite (a comprehension, `next(...)`, a ternary chain) often leaves a `one-line-function` or a new `return`; keep the shape the rules ask for instead: the exit condition in the loop header and one result variable, so the body is more than one line.
- Complexity and duplication findings are fixed only when the fix is local and clear; otherwise report and leave them.
- A `file-order` finding is fixed by moving the function, constant or attribute as it is, with its comments and decorators, to where the rule puts it: constants first, then the attributes of a class, then the public members, then the private ones in the order they are used. Moving changes no behaviour, but move a constant only if the code above it does not need it first.
- An `unused-ignore` finding is fixed by removing that comment.
- Never add `oml-ignore` to make a finding go away: an exception is the user's decision. Report it.
- No comments explaining the fix; do not touch lines the finding does not involve.

## 4. Repeat, with a limit

Run the linter again on the same files. A fix can create a finding, so repeat steps 2 and 3 until it reports nothing, up to 5 rounds; after the fifth, stop and list what remains.

If the repo has a test command (README or build file), run it once at the end and report the result; with none, say the fixes are untested.

## 5. Report

One line per change, `path:line: <check> - <what changed>`; one line per finding left, with the reason; a final line `N fixed, M left`.
