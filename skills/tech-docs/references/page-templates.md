# Page templates: technical docs

Skeletons, not forms. Skip a section with no content for this system, and say so in one line if the absence is not obvious. Keep the order. The `verified:` line is for repo docs: a docs site dates the page in its generator's field instead.

## Architecture overview

arc42 in short form. One page, or one per section if large. In a docs site it covers the whole system: the building blocks are its components, each linking to its page.

```
# Architecture
One paragraph: what the system does and its main shape.

## Context and scope        who/what it talks to; diagram (C4 level 1: system + neighbours)
## Building blocks          components and their responsibilities; diagram (C4 level 2 or 3)
## Runtime flow             1-3 key scenarios end to end; sequence diagram
## Deployment               where each block runs, networks, storage
## Cross-cutting concerns   auth, logging, errors, config, i18n, security limits
## Decisions                links to decision records
## Risks and limits         known weak points, scale limits, tech debt
## Glossary                 link
```

## Component page

Same section order for every component, so a reader finds the same thing in the same place. Project templates win.

```
# <Component>
(optional notice: detailed docs live in <repo>; this page may lag)

## Owner           the team or person who answers for it
## Role            what it does in the system, which problem it solves
## Language / version / platform
## Architecture    pattern + diagram of its internal structure
## Layout          layers/domains only; no file names
## Configuration   mechanism (file, env, flags) + link to reference
## Dependencies    table: name, version, why
## Interfaces      what it exposes and what it consumes
## Contents        one line per sub-page
verified: <date>
```

## Component page in a docs site

A summary, not a copy. The detail lives in the component's repo.

```
# <Component>
Detailed docs live in <repo link>; this page is the summary.

## Role            what it does in the system, which problem it solves
## Interfaces      what it exposes and what it consumes, linking its reference
## Runs where      host, ports, storage: what an operator needs to place it
## Depends on      the components it calls and those that call it
## More            links into its repo docs
```

## Section index (docs site)

```
# <Area>
One sentence: what this area covers and who reads it.

- [Page](link): one line saying what the reader gets
- ...
```

Pages in the reader's order: overview, set up, tasks, reference.

## Quickstart

```
# Quickstart
By the end you will <result>. About <time>.

## Before you begin     three bullets at most
## Steps                numbered; one block per language or platform
## Result               the expected output
## Next steps           three links at most
```

The first working result only: no options, no theory. A failing step links to Troubleshooting.

## How-to

```
# <Verb> <object>
One sentence: the task, and who does it.

## Before you begin     requirements, versions, rights
## Steps                numbered, one action, copy-pasteable
## Check                expected output or observable state
## If it fails          symptom → cause → fix → cost of the fix
## See also
verified: <date>
```

## Tutorial

```
# <Learn X by building Y>
What you will build and know afterwards. Time.

## Prerequisites
## Step-by-step     (each step: do, then show the output)
## What you built
## Where next
```

One path. No options or digressions; link them.

## Design page

How one part works inside: a flow, an algorithm, a protocol, a storage scheme. The reader wants the mechanism, not the steps to run it.

```
# <Mechanism>
One sentence: what it does and which component owns it.

<diagram: the flow or the sequence, one question>

## <Step, case or rule>   what happens, as pseudocode, then a paragraph on what the pseudocode hides
## Variants               per platform or mode, same pseudocode shape
## Limits and trade-offs  what it does not cover, what it costs
verified: <date>
```

- Pseudocode follows the real order and conditions of the code: read the code first, an invented flow is a Level 1 finding. One line per decision, a comment naming each rule ("filter 1: state"), keywords in the docs' language.
- The line under the heading names the function the pseudocode mirrors, so the reader can open it.
- The paragraph after a block says what the lines hide: an edge case, an exact format (does the query string include the `?`), a unit.
- Real code blocks only for contracts: a constant, a path, a schema, and the output a script generates from its input (show both).
- When several variants exist (Linux, Windows), one block each, same shape, so the difference is visible.

## Reference entry

Every entry has the same shape so readers can scan.

```
### `name`
One sentence: what it is.
- Type / unit:
- Default:
- Required: yes/no
- Allowed values / constraints:
- Since: version
- Errors: what happens when violated
Example (minimal, realistic) with output.
```

A data format or table is a data dictionary: every field with meaning, type, unit and allowed values. APIs add: method and path, auth, request, response, error codes; generate the entries from the specification when a tool exists. CLIs: synopsis, options, exit codes, examples. Libraries: signature, parameters, returns, raises, complexity if relevant.

## API overview

The page a reader opens before any entry.

```
# API
One sentence: what the API does and for whom.

## Base URL and versions
## Authentication            how to get a credential, how to send it
## Errors                    table: code, meaning, what to do
## Limits                    table: size, rate, pagination
## Entries                   one line per group, linking its reference
```

## Troubleshooting

For integrators and operators. Headings are symptoms as they appear (the error text, the behaviour), not causes.

```
# Troubleshooting
| Symptom | Go to |           when there are more than about 8

## <Symptom>
Cause, in one line, if it can be recognised.
1. Cheapest fix first.
2. Next fix; say what a drastic one costs.

## Get more help           what to run, what to send, where
```

A fix that exposes data (a log, a dump, a key) carries a warning before the step.

## Runbook

For the person on call. One per alert or failure that pages someone. It may live inside Troubleshooting.

```
# <Alert or failure>
Impact: who or what is affected, and how badly.

## Diagnose     the first command or dashboard, and what a bad result looks like
## Mitigate     the fastest way to stop the damage, with its cost
## Fix          the lasting repair, or the link to it
## Escalate     who to call when mitigation fails, and after how long
```

## Decision record (ADR / MADR)

One file per decision, numbered, immutable once accepted. Supersede with a new record.

```
# NNNN. <Decision as a short phrase>
Status: proposed | accepted | superseded by NNNN | deprecated
Date:

## Context       forces at play, constraints, what must be decided
## Options       2-4, each with pros and cons
## Decision      what was chosen and the main reason
## Consequences  good, bad, follow-ups
```

## Glossary

In every repository; a repo links to the site's glossary when there is one. One meaning per term: code, docs and conversation use these words and nothing else for the same thing.

```
**Term** (`CodeName`) — one-sentence definition. Not: banned variants.
```

- The code identifier goes in parentheses, so a reader can search for it.
- `Not:` lists words not used because they name something else or nothing definite; where a banned word means something else, say what: "Not: link (a link is an address in the browser)".
- Easily confused terms point at each other: "Not to be confused with **report** (the table setting)".
- Names match what the user sees in the interface.
- Alphabetical, or grouped by area (data, operations, roles) when long. The system's roles belong here.
- Ends with `verified:` like any page of repo docs.

## Filesystem

In an application that stores data outside its own folder: the paths it reads, writes or creates, as a tree and nothing else. Files it only uses are left out. Readers install, operate or integrate it.

A section per platform when the paths differ, one tree per root (program files, configuration, data, logs, temp). One line per path, with a note in parentheses:

````
# Directory structure

## Linux

```
/etc/<vendor>/<app>/
└── config.cfg                      (read at start: main configuration)

/var/log/<vendor>/<app>/
└── app.log                         (write: application log)

/tmp/
└── upload_XXXXXX                   (temporary: HTTP upload, deleted after processing)
```

## Windows

```
C:\Program Files\<Vendor>\<App>\
└── app.exe                         (main binary)

%PROGRAMDATA%\<Vendor>\<App>\
├── config.cfg                      (read at start: main configuration)
└── app.log                         (write: application log)
```
````

- The note says what the path is for, whether it is read or written, when it is read or written, whether it is temporary and when it is deleted, and what an uninstall does with it.
- Every path has one owner, the component that decides it; the others receive the path.
- Where a config key or constant sets a root, say its name in the note, so changing it is a search away. When config sets a name, say the name shown is an example.
- Paths holding secrets say who may read them; the values stay out, since docs are read far wider than the secret.

## Logging

In a project that writes logs. It records this project's choices inside the general rules of `project-conventions` (`references/logging.md`) without repeating them. A docs site holds it when all components share one format.

```
# Logging

## Format           the line, with a real example; the origin and its pattern
## Correlation      field name, id format, what a unit of work is here;
                    nested units and their path, if any
## Levels           what each level means for this system, one example event each
## Configuration    the variables setting console and file levels, and defaults
## Files            where logs go (link the filesystem page), rotation, retention
## Useful searches  the grep commands that answer real questions (one run, one phase)
```

- Fields used in more than one module are listed once, with meaning and unit, so every module uses the same name.
- Say by name what is never logged in this project (secrets, personal data).

## Operations (deployment, upgrade, backup, recovery)

How-to pages, plus:
- A table of ports, volumes, users and secrets (names only, never values).
- Upgrade: order of steps, migration notes, rollback.
- Backup/restore: what is saved, how to verify a restore.
- Health: how to tell it works (command and expected output), where the logs are.
