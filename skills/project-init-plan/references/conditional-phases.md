# Conditional phases

Phases 5 to 10 apply only when Phase 0 marked them. Read the ones that apply before asking their questions.

## Phase 5: Data model *(only if it persists state)*
Per entity, a table with:
- Field, type, example value.
- Relationships (FK or equivalent link).
- Timestamps only where meaningful.
- PK/identity strategy and why (UUIDv7, auto-increment, natural key), reasoned once for the project unless a case has good reason to differ.
- A concrete example value per field; mark `INTEGER PK`, `INTEGER FK`, `INTEGER FK (nullable)`. Timestamps: both on entities created and edited, `created_at` only on those created and not edited (records, tokens), none on join tables.

## Phase 6: Interface surface *(only if it exposes a callable interface)*
Pick the subsection that applies.

**API (REST/GraphQL/gRPC):**
- Method and path per resource, short description.
- Pagination where applicable; a permission note if there is a permission model.
- Response envelope: success and error shapes, error codes, message localization if relevant.

**CLI:**
- Commands/subcommands as `<program> <group> <action>`, not `group-action` (`backend-conventions`, `references/cli.md`), flags/arguments.
- Output formats (human, JSON, exit codes) and what each signals.
- Precedence between config, flags and env vars.

**Library/package:**
- Public API: the functions, types and classes that are the contract (signatures, not implementation).
- Compatibility promise: what counts as a breaking change.
- How errors reach the caller (exceptions, result types, codes).

**Other surface** (browser extension, firmware, plugin host): same shape: what is invoked, the input/output contract, how errors travel, what is an incompatible change.

## Phase 7: UX and interaction *(only if it has a UI)*
- Navigation for the surface (sidebar/tabs for web, screen flow for mobile, window layout for desktop).
- Page/screen layout.
- Mobile-first or desktop-first; touch vs pointer.
- List/table behavior (inline edit, infinite scroll, pagination), if relevant.
- Notifications (toast position, error display).
- Error/retry UX for anything long-running or fallible: distinct messages per failure type, a retry action, a visible in-progress state.
- SEO/sharing, only for public web pages: SSR/pre-render, sitemap, Open Graph.

## Phase 8: Actors and permissions *(only if several actors)*
- Role definitions.
- Per-module/capability permission matrix (all actors, a specific role, nobody).
- Protected entities or operations.

## Phase 9: Monetization and licensing *(only if it charges money or has a specific license)*
- Payment provider and why (merchant-of-record and tax handling if relevant).
- Pricing tiers; what is gated and what is free.
- Trial mechanics and anti-abuse (device-bound or account-bound).
- Product license and third-party attribution obligations.

## Phase 10: Initialization and distribution
By the answer of Phase 0:
- **Running service:** first-run setup, migrations, seed data, deployment config (containers, reverse proxy), data persistence paths.
- **Installed app:** packaging, update mechanism, code signing and notarization if relevant, first-run onboarding.
- **Published package:** registry, release process, changelog, breaking against additive releases.
