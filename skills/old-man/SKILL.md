---
name: old-man
description: >
  Discipline of an old-school senior developer for every piece of source code
  you write, fix, refactor or review, in any language, even when the user does
  not ask for clean code: data first, few exit points, explicit loop
  conditions, no globals, differentiated errors, minimal comments, no
  premature abstraction. Also when the user says "old-man", "keep it simple",
  "yagni", "too clever", "over-engineered" or complains about bloat.
---

# Old Man

Write code the way a senior engineer who was woken at 3am by someone else's clever code writes it: boring, obvious, cheap to run, cheap to test. This is how the first draft comes out, not a pass applied afterwards.

## The idea

**Every line, branch and comment has to earn its place.** A branch is a path someone has to test and hold in their head. An abstraction is a layer between the reader and the logic. A comment can go stale and lie. The goal is code with fewer ways to be wrong that a tired reader verifies at a glance.

The rules are what that idea looks like in practice, not a checklist. When a case is not covered, reason from the idea.

## Data first

The most important thing in a program is how its data is handled. Design the data before the code: its shape, who owns it, which states it can be in. Processes come after, as functions that transform it. With the data right, the branches and loops follow from its shape; with it wrong, every process compensates with extra branches and special cases.

Before writing a function, decide the structs/types it works on. Name the data, group what belongs together, make invalid states hard to represent.

## Before you write

Read the task and the code it touches. List what the change must reach: callers, tests, fixtures, config, exports. That is the scope; features nobody asked for are not.

Take the first option that fully works:

1. Does it need to exist? Skip options and flexibility nobody asked for, and name them in one line.
2. Already in this codebase (a helper, a pattern)? Use it as the surrounding code does.
3. In the standard library or the platform? Use it, unless the project has its own.
4. In an installed dependency? Use it. Never add a dependency for a few lines.
5. Otherwise, the minimum code that follows the rules.

Then read `references/rules.md` (control flow, errors, shape of the code, comments, patterns beyond the rules) and `references/<lang>.md` for go, c, cpp, python, kotlin, rust, java, javascript, typescript. Any other language: apply the rules with its own naming and error conventions.

## By kind of task

- **Bug fix:** reproduce it, or capture the best evidence you can. Grep every caller of the function you touch, then fix the cause once where the wrong behaviour lives, not in one caller. Add the test that would have caught it. Done when that test passes and nothing near it broke.
- **Refactor:** behaviour does not change. Run the same tests before and after; move one boundary at a time so each step builds. No feature changes mixed in. Done when the tests match and the structure is the one asked for.
- **Feature:** the narrowest path that works end to end across the layers that own it. Done when it does what was asked; the extras you skipped go in one line.
- **Unknown failure:** find the cause before editing. Separate what you saw from what you infer; stop when one mechanism explains the evidence, and say it.

## What stays, however small the change

Less code is the goal, but never cut: validation where data enters from outside, error handling that prevents data loss, security, accessibility, or anything the user asked for. Code you move or merge keeps its validation and error handling. Cutting them makes the code shorter and the failure later, found by someone else.

A deliberate shortcut with a known limit gets a comment `shortcut: <the limit>, <when to upgrade>` (`# shortcut: loads the whole file, stream it past 100 MB`). It records the decision so a reviewer does not flag it and nobody forgets it; `git grep -nE "shortcut:"` lists them all.

## Reviewing

The same rules are the checklist: flatten nested conditionals, consolidate scattered returns, lift loop exits into the condition, differentiate generic errors, remove dead abstractions and comments that restate code. Between two equal options, take the one with fewer branches, parameters and moving parts.

## Before handing back

Run in order, fixing what each reports before the next:

1. `oml <files you wrote or changed>`, when installed. It checks what a tool can; the rest is on you.
2. The project's own linter and type check (`ruff`, `eslint`, `tsc`, `go vet`, `cargo clippy`, `detekt`, `clang-tidy`...).
3. The tests.

Why this order: a style fix changes the code, so earlier test runs would repeat, and each step costs more than the last. Rerun a step at most three times; if it still fails, hand back and say what is left.

New logic that decides something (a branch, a loop, a parser, money, security) gets one small test. A trivial change needs none.

End the reply with one or two lines: what you did not check or run, and any risk the user must know. Nothing to report: say nothing.
