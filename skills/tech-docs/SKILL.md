---
name: tech-docs
description: >
  Writes, reviews, fixes and updates documentation for developers and
  operators: architecture, components, decision records (ADR), setup, build
  and test guides, deployment and operations, API, CLI and config reference,
  glossary ("technical docs", "developer docs", "architecture docs"), both
  as docs inside a repository and as a standalone documentation site. Use it
  when asked to write or update technical docs, and after code changes that
  alter behaviour, interfaces, configuration or deployment. Not for the README
  (readme), end-user manuals (user-manual) or planning software that does not
  exist yet (tech-plan).
---

# Technical Docs

Docs that let another engineer understand, run, change and operate a system without asking its author.

**Reader arrives with one need:** learn the system, do a task, look up a fact, or understand why. One page, one need: a mixed page serves none.

## Step 0: Establish context

From repo and existing docs, before asking:

- **Scope:** repo docs or docs site (*Two scopes*). Say which.
- **System shape:** service, CLI, library, desktop/mobile app, monorepo. Decides pages: library has no deployment page, CLI no REST reference.
- **Readers:** see *Readers*. Each page names its reader in the first sentence. Write for what the reader knows, not what the author knows: these may be the project's first technical docs.
- **Language, tone, generator, syntax, templates, glossary:** copy what exists. Project templates and the project's agent instructions (`AGENTS.md`) override this skill on syntax and vocabulary.
- **Ground truth:** code, config, schemas, CI, existing docs. Read the code: guesses give docs wrong in ways the author cannot see. Mark unconfirmed facts `TODO(author): <what to confirm>` in place, so a search finds them.

Pick the mode (**Write**, **Fix**, **Update**), say which.

## Readers

| Reader | Already knows | Write for them |
| --- | --- | --- |
| New joiner | Language and tools, not this system | Define each system term at first use; say why; one path |
| Contributor | The stack | Layers, rules, pseudocode for mechanisms |
| Integrator | Own stack, HTTP, JSON; nothing inside | Task first; runnable examples with output; no internals |
| Operator | Linux, containers, networks; not the code | Exact commands, paths, expected output; cost of failure |
| Decider | The goals | Conclusion first, then options and costs; no code |

Test: someone with that profile, new to the system, follows the page alone. Nobody at hand: list what the page assumes; each must be defined, linked or a prerequisite.

## Page types (one per page)

| Type | Reader's need | Contains | Leave out |
| --- | --- | --- | --- |
| **Overview** | Understand | What, why, how parts relate, trade-offs, diagrams | Step lists, option tables |
| **Design** | Understand how one part works inside | Diagram, then mechanism in pseudocode, limits | Setup steps, option tables |
| **Tutorial** | Learn by doing | One safe path to a first result, output shown | Choices, theory |
| **How-to** | Get a task done | Prerequisites, numbered steps, result, failure modes | Background (link it) |
| **Reference** | Look up a fact | Every item, same shape, types, units, defaults, constraints | Instructions, rationale (link it) |
| **Decision record** | Know why it is so | Context, options, decision, consequences | Implementation detail |

A paragraph mixing doing and knowing goes on two pages: move the stray part, link.

## Two scopes

| | Repo docs | Docs site |
| --- | --- | --- |
| Lives | In the code repository | In its own repository |
| Documents | One application or component | A system of several components or repositories, for engineers, operators and new joiners |
| Changes with | The code, same pull request | A release, or a change across repositories |
| A component's detail | Written here: source of truth | Summary and link to the repo docs |
| Navigation | Flat folder: file names say what each page is | Sidebar by area, an index page per area |

A fact lives in the narrowest place that owns it. The site links to repo pages, never copies them: a copy goes stale first.

A repository with no application code is a site; otherwise repo docs. Ask when unclear.

## Choose the pages

A page for each item below the system has. Repo docs describe the component; a site the system, linking to the component page that owns the detail. Nothing to document, no page: say "missing by design" in one line.

- **Always:** a glossary, first: the words every other page uses, one term per concept; a repo links to the site's. And an architecture overview: what the system is, its parts, how they connect.
- **Each part a reader must tell apart:** component page.
- **Each mechanism worth understanding** (flow, algorithm, protocol): design page.
- **Each task with steps** (set up, build, test, deploy, upgrade, recover): how-to.
- **Each thing to look up** (configuration, command line, API, errors, formats): reference. An API starts with an overview page (base URL, authentication, errors, limits, versions); generate entries from the specification when a tool exists.
- **Each choice with alternatives and a lasting cost:** decision record, one file, immutable once accepted.
- **People outside the team install or call it:** quickstart.
- **Readers meet symptoms:** troubleshooting, each symptom pointing to what owns the fix.
- **Application stores data outside its own folder:** filesystem page: paths it manages (database, data files, config, logs, temp), who writes each, how long it lives, what an uninstall must clean.
- **Project writes logs:** logging page: format, levels, correlation. In a site, only when all components share one format.
- **A site:** landing page and an index per area. Repo docs have no index: file names guide the reader; the README is not an index.

## Mode: Write

1. Read the code: components, interfaces, configuration, flow, deployment.
2. Choose scope, then pages; one reader and one type each. Write to that reader.
3. Write from `references/page-templates.md`, then run `references/checks.md`.
4. Run the how-tos on a clean checkout or machine when you can: a guide never run is a guess. Say which were not run.

## Mode: Fix

1. Run the checks; report findings first, by level, each with what the reader suffers.
2. Repair them. Keep the facts: the author knows them. Leave `TODO(author): …` where knowledge is missing. When docs and code disagree, report both, say which you believe and why.
3. Report contradictions between pages (counts, names, paths, status codes).

## Mode: Update

1. Take the change set the docs must catch up with: ref or branch the user gives, else commits since the oldest `verified:` date (`git log --since`); for a site, commits of each repository it documents.
2. Keep **documentation-relevant** changes: new, removed or renamed component, interface, option, default, error, dependency, port, build step or deployment requirement. Pure refactors change no page.
3. Find affected pages: search the docs for old names, then by the components each page describes. Edit only those.
4. Add pages for new components; mark those of removed ones. A changed decision gets a *new* record superseding the old: an accepted decision is history.
5. Update `verified`. Report pages changed, added, removed, changes with no page home, `TODO(author)` items.

## Writing rules

- Present tense, active voice, one idea per sentence. "You/we" only in tutorials; reference is impersonal.
- First sentence of every page and section says what the thing is or does, and its scope.
- One term per concept, from the glossary. Prose in the docs' language; English only for code, identifiers, protocols, product names, established terms.
- Plain, direct, a colleague explaining. Define a term at first use, spell an acronym out once.
- Cut filler, hedging, marketing words ("simply", "just", "easily"). Brevity: keep a sentence only if the reader needs it to act or understand.
- Nobody reads docs whole: readers scan, find a section, leave. Each section stands alone, answer first, one idea per paragraph.
- Constraints inline where an item is described. Examples minimal, realistic, runnable, with output. A mechanism is pseudocode in the docs' language: a source copy goes stale; real code only where its exact text is the contract (path, constant, schema, generated output).
- State limits and security properties, including what is *not* protected: silence is no documentation.
- Rationale lives in a labelled section or decision record, linked from where it matters.
- State prerequisites (versions, rights, earlier steps); never skip a step because it is obvious to the author. Say what the reader has at the end. Give the reason before a rule that looks arbitrary: unexplained rules get broken.
- Procedures: numbered, one action per step, every command copy-pasteable (paths created before use, versions pinned, no secrets on the command line), expected output after a state-changing step.
- Diagrams as code, one question each, first on the page, named in the caption. They do not replace the sentence stating the point.
- Navigation: one line per link in an index; sidebar follows the reader's journey; headings are what a reader would search.

### Staleness resistance

Docs rot when they name things that change:

- Describe behaviour and responsibilities; name a function or constant only where a design page mirrors it.
- Link the source of truth for volatile values (schema, config sample, OpenAPI file), don't copy; pin versions, since "latest" changes under the reader; several supported versions, docs per version.
- Say each fact once; link elsewhere.
- End each page with `verified:` and the date only (`verified: 2026-12-15`): a commit hash is stale next day. Update mode starts from the oldest date.
- A site page for a component says at the top that the detail lives in its repo.

## References

- `references/page-templates.md`: skeletons per page type (architecture, component in repo and site, section index, quickstart, how-to, design, reference entry, API overview, troubleshooting, decision record, glossary, filesystem, logging). Read when writing a page.
- `references/checks.md`: checks by severity. Read in Fix mode and before finishing.

## Done when

No level 1 finding open, every unknown a `TODO(author)`, report says which how-tos were not run.
