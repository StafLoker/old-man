# Logging

Format and rules for logs, for any project and language. Goal: readable without tools, light, easy to grep, safe (no PII or secrets), and no internal architecture exposed in production.

## Format

A hybrid logfmt: **a fixed human message, then `key=value` pairs**.

```
<timestamp> | <level> | [<correlation> |] <origin> - <message> | key1=value1 | key2=value2
```

- **Timestamp:** local time with milliseconds, always (`YYYY-MM-DD HH:MM:SS.mmm`, zero-padded). With whole seconds, events of one step tie and nothing under a second can be ordered or measured.
- **Origin:** the location the platform's logger gives (module, function, line). Off in production.
- **Correlation is optional:** it exists only when there is a unit of work whose lines you want grouped (an HTTP request, a job, a session, one run of a command). A process with one stream of events and no units has none: a constant column correlates nothing (rule 3).
- The project fixes the origin and the correlation field (its name, the id format) in one place (rule 7) and writes its choices in its own logging page (`tech-docs`).

```
2026-09-22 23:07:34.582 | INFO     | request_id=a1b2c3d4 | orders:create_order:88 - Order created | order_id=1234 | duration_ms=41
```

```
grep 'request_id=a1b2c3d4'    # everything of that unit of work
```

When a unit has nested parts worth grouping by, the same field becomes a path (`request_id=a1b2c3d4/payment`), and a prefix filter then groups the unit or one part. One field, not two.

## Rules

1. **The message says what happened, in words.** Keys are context, not a replacement: `"Order created | order_id=..."`, not `"order | status=ok"`.
2. **Same key names across modules:** if one module uses `order_id`, all do. Inconsistency breaks grep and dashboards.
3. **With correlation, it is on every line of the file sink,** generated once when the unit starts and injected through the logger's context mechanism, not repeated by hand per call; everything logged inside inherits it, from other modules too. No units to group: none.
   A unit with parts can open and close each with a `... start` and `... end` line (status and duration); the close is emitted on failure too, through the language's guaranteed-cleanup mechanism.
   Do not add values that **do not change inside the operation** (a path loaded once, a config flag): noise, not correlation. Log them once, where decided.
4. **Levels follow the cost of producing the event, not taste:**
   - `TRACE`: small, high-frequency event inside one function or layer (a comparison, an internal attempt). Off in production.
   - `DEBUG`: diagnosis crossing a boundary (an external call, one attempt among retries, binding a resource). What you switch on when something fails and you do not know why.
   - `INFO`: a milestone of the flow: something started, finished or changed state.
   - `WARNING`: recovered by itself, but should not happen often.
   - `ERROR`: the operation failed; carries the full context to reproduce it.

   Test: if after a failure you must rerun with more verbosity to understand it, the level was wrong: raise it.
5. **At the point of failure, log everything that saves reproducing it:** the full identifier of the resource looked up, not its short id; all N attempts and why each failed, not just "not found".
6. **Never log raw user data** (field contents, passwords, tokens, PII), except at `TRACE`, documented and switchable off by external configuration. When in doubt, log the *shape* (length, type, a short hash), not the value.
7. **One place configures the format;** never format inline where a sink is added.
8. **The level is configuration, not code:** set from outside (the project's config file, an environment variable or a flag) and changed with no rebuild or redeploy. There are two: one for the console and one for the file, the console quieter than the file by default. With several sources, the usual precedence: flag, environment variable, config file, default.
9. **Rotation and retention from day one** (maximum size, retention, compression): a log without rotation is a disk incident waiting. For example 10 MB and 30 days, in the location the project's filesystem convention sets.

## Avoid

- Repeating a constant value on every line "because it may be useful": it correlates nothing and only weighs.
- Mixed formats between modules of one project.
- A silent `try`/`catch` that swallows the exception without an `ERROR` log with enough context to act.
- "I am here" logs with nothing actionable (no ids, no result).
