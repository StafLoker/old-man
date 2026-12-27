---
description: Add a WHATS_NEW.md section for a version, written for the people who use the software, from the git changes since the last tag
argument-hint: <version> [since-ref]
allowed-tools: Bash(git tag:*), Bash(git log:*), Bash(git diff:*), Bash(git describe:*), Bash(git rev-list:*), Read, Edit, Write, Agent
---

Add the release notes for version `$1` to `WHATS_NEW.md` at the repo root. Their readers are the people who use the software (for example pasted into a store's "What's new" field), not developers: `CHANGELOG.md` is for those.

## 1. Find what changed

- `CHANGELOG.md` has a section for `$1`: it holds the net change. Start from it and open git history only where a line is too vague to say what the user notices.
- Otherwise find the range and read the log as step 1 of `commands/changelog.md` does.

## 2. Match the existing file

If `WHATS_NEW.md` exists, copy its language, heading format, bullet style, tone and any limit it or the repo docs state (for example a maximum length for the store field), and keep its short intro. Otherwise create it with a one-line intro saying who the file is for and where the developer log lives, in the README's language.

Section, newest first, directly under the intro:

```markdown
## $1

- ...
```

The heading is the bare version: no brackets, no date.

## 3. Write the notes

Read `skills/ui-ux/references/interface-text.md`, the style of the file (C-style or Y-style) and "What's New, for both": the voice, the shape of a line and what stays out are there.

- Keep only what a user notices. Nothing visible in the range: say so and write no section.
- Write only what the history or changelog shows. Unsure whether users see a change: ask.

## 4. Finish

Insert the section, leave older sections alone, do not commit. Show the section and its source (the changelog entry, or `<start>..<end>`). If the file states a length limit, say how many characters the section has.
