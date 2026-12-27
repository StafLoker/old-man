---
name: project-conventions
description: >
  Conventions every project shares, which old-man does not decide: logging
  format, minimal tests, commit messages, the changelog, efficiency, parsing and
  mapping. Use it whenever you are about to write a commit message or run
  `git commit`, add a log line, write a test, add a changelog entry, grow a
  buffer or wait on an event, or parse or map data, even for a one-line change.
  Not for how the code itself is shaped (old-man), the server's responses and
  users (backend-conventions), the screens and their text (ui-ux), nor
  documentation pages (tech-docs).
---

# Project conventions

One file per topic in `references/`: read the one matching the work before writing it (logging for code that logs, efficiency for code that allocates, waits or searches). Nothing here is always on.

| Topic | File | Decides |
| --- | --- | --- |
| Efficiency | `references/efficiency.md` | Buffers that grow geometrically, no busy waiting, no scan inside a scan of the same list |
| Logging | `references/logging.md` | Line format, correlation, levels by cost, what never goes in a log, level by configuration, rotation |
| Tests | `references/tests.md` | The minimum tests for a non-critical project: own rules, security, handled errors; what not to test; `unit/`, `integration/` and `e2e/` under `tests/` |
| Commits | `references/commits.md` | Conventional Commits; one change per commit; no LLM or `Co-Authored-By` lines |
| Parsing and mapping | `references/parsing-mapping.md` | Parsing reads input and checks its format; mapping builds the code's own types; one step each |
| Changelog | `references/changelog.md` | The format of `CHANGELOG.md`, and that a bullet says the net effect of the release |
