# Common patterns to propose

Design patterns for a phase that needs a concrete proposal. How the code is shaped is `old-man`; the response envelope is `backend-conventions` and the other shared conventions are `project-conventions`.

### EAV for dynamic fields
For user-defined field collections: a `records` table (one row per record) plus a `record_values` table (one row per field value).

### File cleanup by TTL
Store a creation timestamp on generated files; a background task deletes those older than the configured TTL.

### Background queues with resume and retry
For anything too slow to run inline (generation, processing, sending), a queue instead of blocking the request:
- Status as an explicit enum (`pending`, `processing`, `done`, `failed`), not a boolean: the UI and retry logic must tell failure kinds apart.
- Progress resumable at the smallest sensible unit (chunk, page, record), not "restart the job", so a mid-way crash keeps completed work.
- Retries bounded by a counter with increasing backoff; once exhausted, a terminal `failed` state visible to the user. Never silent infinite retry.

### Caching
No cache by default; add one only when a specific read is both expensive and repeated. Then:
- Start in-memory behind a small interface (`get`/`set`/`invalidate`), not a hard Redis dependency, leaving room for a shared cache later without touching callers.
- State the invalidation trigger (TTL, explicit-on-write, or both); without it caches go stale silently.

### Error/retry UX
For anything user-facing and fallible (upload, generation, external API):
- A specific message per failure category, not one generic "something went wrong".
- A retry action when the failure is plausibly transient, without redoing the whole flow.
- A visible "in progress" state so the user is not left guessing.

### Payments/subscriptions
*(only if the product charges money)*
- Choose the provider partly by merchant-of-record and tax handling (Stripe vs Paddle vs LemonSqueezy), not just price: it decides whether you or the provider files sales tax.
- Bind trials to something harder to reset than an account (device ID, fingerprint) if trial abuse is realistic; if not, say so.
- Keep the paywall boundary as one source of truth (an entitlement check), not `if user.is_premium` scattered through the code.

### Users and roles
*(only if the product has accounts)*
A closed hierarchy `root` (one), admins, users, each managing only the roles under it. Root is created once from the server's CLI, which prints a one-time link to set the password; no endpoint creates or recovers it. Rules: `backend-conventions` (`references/auth.md`). The plan states the roles and what each can manage in one place.

### i18n, logging and tests
Decide each at the start and write it in the plan.
- **i18n:** none for a product that stays in one territory; one language behind a catalog from day one when other countries are expected. Rules: `ui-ux` (`references/i18n.md`).
- **Logging:** the format and levels once, and whether there is a correlation field and for which unit of work (a run, a job, a request). Rules: `project-conventions` (`references/logging.md`); the project keeps its choices in its own logging page.
- **Tests:** the minimum for a non-critical project is its own rules, security and each handled error, with few integration tests; a critical product (money, health, safety) states its own bar. Rules: `project-conventions` (`references/tests.md`).
