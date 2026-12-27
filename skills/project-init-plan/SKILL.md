---
name: project-init-plan
description: >
  Plans software that does not exist yet: a technical specification,
  architecture document, system design or project plan for software of any
  shape (web app, mobile app, CLI, library, desktop app, backend service, API,
  extension, firmware). Works as a co-author: the human decides, the agent
  asks focused questions, proposes options and writes the document
  iteratively, and ends with what the repository setup needs. Use it
  whenever someone has a software idea to turn into a structured plan or asks
  to plan a project, design a system, write a technical spec or design doc, or
  choose an architecture and stack ("let's plan a project", "create a technical
  spec", "I have an idea for an app", "how should I structure this"), even if
  they do not say "spec". Not for documenting software that already exists
  (tech-docs, readme, user-manual).
---

# Technical Planning

Build a technical spec iteratively with a human expert. The human is the architect and owns the result; you ask, propose options with their tradeoffs, and document. The plan is the first file of a new repository: it exists to be implemented, and it is deleted once it is.

## How to work

- **One focused question per turn,** the most important first: several at once get partial answers. A bounded choice (2-4 options) is a multiple-choice question when the agent has a tool for it, otherwise a short list of options in the message. Phase 0 is the exception, below.
- **Document each decision at once** and show the updated section. The document grows; rewrite it from scratch only when asked, so earlier decisions are not lost.
- **Recommend concretely** when asked: one answer with a short reason, not a list with no preference. If the human overrides a decision, update without arguing; flag a tradeoff only if it is significant and not obvious.
- **Skipping cleanly beats asking too much.** A CLI has no API pagination, a library no page layout. Phase 0 decides what applies; a skipped phase is absent on purpose. Never ask a question because the phase list mentions it.
- **Decisions log, live from the first question:** decisions made (one line of reason each) and decisions still open. Show both with the document; it is the changelog and the to-do list for what needs the human.
- **The document is in English** unless the human asks for another language.
- **"Full document"** is the whole up-to-date spec in one clean Markdown block, with only the sections the Phase 0 map keeps.

## Phase 0: project shape (always first)

The first message usually answers several of these: take them as given and say so. Ask the rest together, in at most two rounds of up to four short questions, since eight turns before any planning wear the human out.

- **What kind of thing is it?** Web app, mobile app, CLI, library, desktop, service or API, extension, embedded, or a mix.
- **A user-facing UI,** and on what surface (web, mobile, desktop, terminal)? Gates Phase 7.
- **An interface other programs call** (REST, GraphQL, gRPC, CLI args, library functions, SDK, protocol)? Gates Phase 6.
- **State across runs** (database, files, remote store)? No: skip Phase 5.
- **Several actors or roles?** Gates Phase 8; a CLI run by one dev usually has none.
- **How it reaches users** (running service, installed app, published package, binary)? Gates Phase 10.
- **Charges money or ships under a specific license?** Neither: skip Phase 9, no placeholders.
- **Profile and forge:** `solo`, `shared`, `company` or `open`; GitHub or Gitea. They decide which files the repository gets (Phase 13): asked once, here.

Example of a turn after Phase 0, in the shape to follow:

> **Persistence.** The notes keep a small state between runs. A JSON file in the user's config folder is enough for one user and needs no setup; SQLite helps only if you will query it. I recommend the JSON file. Which one?
>
> *(the human answers; you add to the document, under Technical Stack: "State: JSON file in the config folder, because one user and no queries", and ask the next question)*

Record the answers as an **applicability map** at the top of the document: what applies and what is skipped, with the reason, one line each.

## Phases 1 to 4

1. **Overview:** what it is and who uses it; what it replaces (a named tool sharpens the brief: "replaces X"); interface language, if any.
2. **Core functionality,** per module: entities (for a library, the public types), actions and who may do them, business rules, outputs.
3. **Stack,** only what the shape needs: languages and why; frameworks; persistence chosen by the real access pattern; authentication if there is identity; package manager and key libraries, each against its alternative; file storage and its backup tradeoff; caching, said explicitly as needed or not.
4. **Architecture:** the pattern that fits the shape (layers for a service, a pipeline for a CLI, plugins for a library), not a default web three-tier; the structure of the source; versioning; configuration as it suits how the program is invoked; background jobs (`references/common-patterns.md`). The root of the repository (CI, security, release, templates, `AGENTS.md`) comes from the kit: do not design it.

## Phases 5 to 10: only what Phase 0 marked

Read `references/conditional-phases.md` for the phases that apply: 5 data model, 6 interface surface, 7 UX and interaction, 8 actors and permissions, 9 monetization and licensing, 10 initialization and distribution.

## Phases 11 and 12

11. **Design principles,** in the project's language and per layer: SOLID where it pays, the abstraction strategy (interfaces, base and generic types), the error hierarchy (a base and a subtype per failure kind), inheritance only for a real "is a". How the code is written is `old-man`.
12. **Implementation plan:** build order in this project's real layers from Phases 3 and 4, with a review and tests before each next step. A CLI: core logic, arguments, output, packaging. A library: core types, public API, docs, publishing. A service: models, data access, services, routers. A frontend, data first: configuration (HTTP client, error localization), state (a store per module), shared hooks, layout and navigation, screens in dependency order, components extracted as repetition appears.

## Phase 13: hand over to the repository setup

Every repository starts from the kit `https://github.com/StafLoker/base-repository` (`AGENTS.md`, `PRODUCT.md`, `DESIGN.md`, `SECURITY.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, CI, security and release workflows, templates, a Makefile per language): the plan decides what the project is, the kit how it is worked on.

When the plan is approved, write its answers to what the setup asks in a `## Repository` section, so nobody is asked twice:

- **Profile, forge, languages, whether there is a UI:** Phase 0 and Phase 3.
- **For `PRODUCT.md`:** who the user is, what the product makes possible that a neighbour could not truthfully copy, the constraints that must hold: Phases 1 and 2.
- **Commands for the Makefile, CI and `AGENTS.md`:** the toolchain of Phase 3 and the layout of Phase 4.
- **For `DESIGN.md`:** the decisions of Phase 7, with `[to be resolved during implementation]` for what is not decided.

Save the document as `INIT_PLAN.md` at the root of the new repository (or where the human says) and end by telling them to run the setup playbook in that repository: `commands/init.md` of this plugin (in Claude Code, `/old-man:init`), which reads `INIT_PLAN.md` instead of asking again. Do not create the repository files yourself: a chat has no checkout, and the playbook knows the kit.

## Conventions

- **Names:** code in English in the language's convention; UI labels in the UI's language; error codes `MODULE_NNN` (`AUTH_001`).
- **The plan is temporary.** `INIT_PLAN.md` holds what to build until it is built; once implemented (the first release, normally 1.0.0), delete it. What stays is the technical docs, written from the code (`tech-docs`).
- **i18n,** when there is user text, is two questions: the UI language (which, switchable per user?) and the content language (one, or a translation per record?). They can differ; record the decision and its reason.

## Done when

The checks that apply hold:

- The applicability map is present, each skip with its reason, and the decisions log is current.
- Phase 5 tables have PK, FK and timestamps; Phase 6 operations have a response and error contract with examples; Phase 8 has the complete matrix.
- Configuration shows required against optional, with defaults; distribution and first run are clear.
- The implementation order is in the real layers, with the gate between stages.
- File storage, caching, background jobs and monetization have an explicit decision, even "none needed".
- Profile and forge are recorded, the `## Repository` section is written, and the human was told to run the setup playbook *(Phase 13)*.

## References

- `references/document-template.md`: the skeleton of the document. Read it when starting a plan and when producing the full document.
- `references/conditional-phases.md`: Phases 5 to 10.
- `references/common-patterns.md`: patterns to propose (dynamic fields, file cleanup, queues, caching, error and retry UX, payments, users, i18n, logging, tests).
