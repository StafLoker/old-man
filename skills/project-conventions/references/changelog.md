# Changelog

`CHANGELOG.md` is the log for developers and for whoever upgrades: what changed between two releases. The words for the people who use the software are `WHATS_NEW.md`, in `ui-ux`; the two are not repeated.

## Format

Keep a Changelog with Semantic Versioning, newest release on top, directly under the header. If the file exists, copy its language, headings, section names, bullet style and tone; if not, write it in the README's language, English if unsure.

```markdown
## [1.2.0] - 2026-12-27

### Added
- ...
```

- The date is the day of the release.
- Only sections with content, in this order: Added, Changed, Deprecated, Removed, Fixed, Security. Translate the names if the file is not English.
- One line under the heading is allowed when the release has a single theme.

## What a bullet says

- **The effect, not the commit:** what changed and why it matters. Related commits are one bullet.
- **The net change since the previous release,** as its reader sees it. A feature added and reworked inside the release is one `Added` bullet in its final form, with no `Fixed` bullet; a change reverted inside the release does not appear.
- **No earlier versions or earlier behaviour by name** ("since 1.1.0", "previously X was added"). Say what is different now; state the old behaviour only when the reader needs it to see the change ("filenames now keep the original name instead of a UUID").
- **Endpoints, flags, config keys and commands in backticks.**
- **No noise:** version bumps, merges, typo or format-only commits, CI tweaks, README edits, the changelog itself. A CI or docs change stays only if users of the project notice it.
- **Only what the history shows.** An invented entry misleads every reader.
- **The first version** is one `### Added` list of what the project can do, not a replay of its commits.
