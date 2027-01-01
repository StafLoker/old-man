---
description: Review code against the old-man rules, numbered findings with a verdict. Does not change files
argument-hint: [path | git ref]
allowed-tools: Read, Glob, Grep, Bash(git diff:*), Bash(git status:*), Bash(git ls-files:*), Bash(oml:*)
---

Review code against the `old-man` skill and the other code skills the change touches: the style linter first, then the change itself and what a linter cannot see. Order of weight: correct, safe, tested, then the rules of the skills. Report only; change nothing.

## 1. Pick the target and read around it

- `$ARGUMENTS` is a path: those files. A git ref: `git diff <ref>`. Empty: the uncommitted changes (`git diff HEAD` plus untracked files from `git status --short`), or the last commit if there are none. Nothing to review: say so and stop.
- Read the diff, then the code it touches: the callers of every changed function, what it calls, its tests. A changed signature, return value or behaviour can break a file the diff does not show: grep every caller.

Load the other code skills the change touches and review against them too; `old-man` alone misses their rules. Documentation is out of scope: its skills have their own review (`commands/tech-docs.md`, `commands/user-manual.md`). Read the `SKILL.md`, then only the `references/` files that match the diff:

| The diff touches | Skill |
| --- | --- |
| Logging, tests, parsing or mapping, buffers, waits | `project-conventions` |
| Endpoints, response or error bodies, users and roles, command line | `backend-conventions` |
| Screens, navigation, interface text, i18n | `ui-ux` |

A skill that is not installed: say so under `Not checked`.

## 2. Run the linter

If `oml` is on the PATH, run it on the target files:

```bash
oml <target paths>
```

Each line is `path:line: check: message`; these findings are certain, report each as it is. `oml explain <check>` says why a check exists. If `oml` is missing, say so once (steps in `lint/README.md`) and cover its checks in step 3: `break`/`return` in a loop, an `if` holding only an `if`, 5+ parameters, mutable globals, one-line functions, generic errors, single-use variables, locals declared after code, complexity above 10, duplicated functions, a constant after a function or a public function after a private one, unused `oml-ignore`.

## 3. Look for

1. **Bug:** wrong result, crash, missed edge case (empty, zero, last item, rounding, time zones), a caller broken by the change, a fix in one caller while the shared function stays wrong. At a limit, try the values just below and above it.
2. **Risk:** injection, secrets, unchecked input from outside, errors swallowed, writes in the wrong order, data loss.
3. **Missing test:** new logic that decides something (a branch, a parser, money, security, a bug fix) with no test that fails when it breaks. One good test, not coverage.
4. **Old-man rules** (`skills/old-man/SKILL.md`, `references/rules.md`, the language's reference): data model allowing invalid states; a `return` per check on one value; one generic error where callers must tell kinds apart; a failure that kills the program instead of being handled; a retry with no end; a resource with no single release point; a public surface larger than its use; an interface with one implementation, a wrapper for one caller, a knob that never varies; a comment repeating the next line; a new dependency for a few lines; something the codebase or standard library already does (name it).

5. **Rules of the other skills you loaded:** a finding names the skill's rule it breaks.

## 4. Check before you report

- Every finding has a concrete case: this input or situation leads to this wrong result. No case, no finding.
- Before calling code unused, grep the whole tree, tests and config included: a caller you did not see makes the finding wrong.
- A `shortcut: <limit>, <trigger>` comment is a decision, not a finding, unless the case at hand already crosses its limit.
- Propose the smallest fix that `oml` would also accept (a `next(...)` one-liner replaces a `return` in a loop with a `one-line-function`); prefer one that deletes code. No taste, no "consider", no vague worries. Two equally reasonable shapes: say nothing.

## 5. Report

Findings numbered across groups, so the user can say "fix 2 and 5". Skip empty groups.

- **Must fix:** bug, security, data loss.
- **Should fix:** risky logic without a test, a skill rule broken, code that should not exist.
- **Nice to have:** shorter or cheaper forms.

```
N. path:line: <rule> - <what is wrong>: <the case>. <fix>.
```

Mark linter findings `[lint]`. End with:

- `Verdict: ship.` or `Verdict: fix 1 and 3 first.`
- `Not checked:` one line, only when something mattered and you could not check it.

Nothing found: `Looks good. Ship.` and one line on what you checked. No praise, no summary of the code.
