# Document structure template

An initial skeleton, not a fixed form. *(conditional)* sections appear only if Phase 0 marked them relevant: a CLI or library has fewer sections than a multi-tenant web app, and that is not an incomplete document. `[bracketed]` text is an example: swap it for this project's stack. Add, rename, split or remove sections as needed.

Order follows the phases: context → what it does → with what → how it is built → contracts → how it is built out.

```markdown
# [Project Name]

[One-line description]

## Project Shape
[Type: web app / CLI / library / desktop / service / etc.]
[Applicability map: which sections apply, and a one-line reason per skip]

## Purpose
[What it does and what it replaces]

## Core Functionality
### [Module 1]
### [Module 2]

## Use Cases (conditional: multiple actors/roles)
### [Role/Module]
- [action]: [who]

## Technical Stack

## Dependency Management
[One subsection per real component: Frontend/Backend for a web app, a single list for a single-language CLI or library]

## Architecture
### Pattern
### File/Module Structure
### Startup Initialization
### Background & Async Work (conditional)
### Caching (conditional)

## Configuration
### Environment / config file / flags: whatever this project uses
### [Reverse proxy / web server, if deployment needs one: nginx, Caddy, Traefik]

## Data Model (conditional: persists state)
**PK/identity strategy:** [e.g. UUIDv7 across all tables: reason]

**Table/structure `name`**
| Field | Type | Example |
|-------|------|---------|

## Interface Surface (conditional: shape depends on Phase 0)
[Pick the sub-shape that applies:]

### If it's an API
#### Response/Error Contract
#### Endpoints
##### [Resource]

### If it's a CLI
#### Commands and Flags
#### Output Formats and Exit Codes

### If it's a library/package
#### Public API Surface
#### Versioning and Compatibility Promise

## UX & Interaction (conditional: has a user-facing UI)
### Overall layout (mobile-first or desktop-first, if applicable)
### Pages / Screens
### Tables / Lists
### Notifications
### Error and retry UX

## Monetization & Licensing (conditional: charges money or has a license to document)
### Pricing and paywall boundary
### Trial mechanics and anti-abuse
### Product license

## Distribution & Initialization
[Depends on how it reaches users: a running service, installed app or published package each need a different subset (first-run setup, migrations, packaging/signing, registry and release process). See `references/conditional-phases.md`, Phase 10.]

## Design Principles
### SOLID
### Abstractions & Interfaces
### Generics
### Inheritance
### Exceptions
### [Language notes: "Python specifics" for a Python backend, "Rust specifics" for a Rust core, whatever the stack is]

## Repository
[The answers the repository setup asks, so nobody is asked twice. See SKILL.md Phase 13. The file is saved as `INIT_PLAN.md` at the root of the new repository and deleted once implemented.]
- Profile: solo / shared / company / open. Forge: GitHub / Gitea. Languages, UI or not.
- Product: who the user is; what it makes possible that a neighbour could not truthfully copy; constraints that must hold.
- Commands: lint, format, test, build.
- Design: decided parts, `[to be resolved during implementation]` for the rest.
- State: setup playbook not run yet / run (then the `TODO(author)` that remain).

## Implementation Plan
[Stages ordered in this project's real layers; see SKILL.md Phase 12. Review + test gate between stages.]

## Decisions Log
### Closed
| Decision | Reason |
|----------|--------|
### Open
- [question that still needs the human's input]
```
