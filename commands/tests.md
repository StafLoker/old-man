---
description: Create, review, update or delete tests, following the test rules of project-conventions
argument-hint: <create|review|update|delete> [what or where]
allowed-tools: Read, Glob, Grep, Write, Edit, Bash
---

Work on this project's tests with the test rules of `project-conventions` (`skills/project-conventions/references/tests.md`): read that file first and follow it. Where the project has its own test layout or runner, use it.

The first word of `$ARGUMENTS` picks the action; the rest is its target. No arguments: ask which action in one line and stop.

## create `<what>`

Read the code of `<what>` and its callers, then list the cases the rules ask for: own rules, security, handled errors. Write those and no others. A case that fails because the code is wrong is a bug: keep the test, report it, and leave the code as it is unless the user asks.

## review `[path]`

Report, changing nothing: missing cases the rules ask for, tests the rules leave out (they cost time on every run), tests that cannot fail, tests that depend on order or timing. One line each, with `path:line`.

## update `[git ref]`

Bring the tests in line with `git diff [ref]` (default: the uncommitted changes, or the last commit if there are none): add the cases of new behaviour, change those whose rule changed, delete those of removed code. A failing test of unchanged behaviour is a bug in the change: report it, do not edit the test to pass.

## delete `<what>`

Delete the tests of `<what>`, then grep for helpers and fixtures nothing else uses and delete them too. A test that is the only one of a rule or a security check still in the code: say so and ask before deleting it.

## Every action

Run the tests before and after, when the project can. Report what was added, changed and removed, what passed and failed, and what was not run.
