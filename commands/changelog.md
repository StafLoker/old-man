---
description: Add a CHANGELOG.md entry for a version, built from git changes since the last tag
argument-hint: <version> [since-ref]
allowed-tools: Bash(git tag:*), Bash(git log:*), Bash(git diff:*), Bash(git describe:*), Bash(git rev-list:*), Bash(date:*), Read, Edit, Write, Agent
---

Add the changelog entry for version `$1` to `CHANGELOG.md` at the repo root.

## 1. Find the range

- `$2` given: it is the start ref (tag or commit).
- Otherwise start = the latest tag of what is released: `git describe --tags --abbrev=0`, with `--match '<prefix>*'` when the repo tags several components apart (here `v[0-9]*` for the plugin, `lint-v*` for the linter, each with its own changelog).
- No tags, or `CHANGELOG.md` has no version section: this is the first version. Start = `git rev-list --max-parents=0 HEAD`; list the features that exist, not every commit.
- End = `HEAD`. If `$1` is already a tag, end = that tag and start = the tag before it.

Read `git log <start>..<end>` (subjects and bodies) and `git diff --stat <start>..<end>`. Open a file's diff only when a commit message is too vague.

Over about 100 commits, if your agent can delegate, a smaller faster subagent can read the log and return commits grouped by theme, each with hash and one-line effect: the raw log stays out of this conversation. Without delegation, read it in chunks. Write the bullets yourself either way.

## 2. Write the entry

Read `skills/project-conventions/references/changelog.md` first: the format, the order of the sections, and what a bullet says are there. Version `$1`, date `date +%F`. If `CHANGELOG.md` does not exist, create it with this header, then the entry:

```markdown
# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
```

Unsure about a commit: ask.

## 3. Finish

Insert the entry, leave older entries alone, do not commit. Show the final entry and the range used (`<start>..<end>`).
