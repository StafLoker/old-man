# Go

## Naming

Follow the standard Go conventions and the project's formatter.

- Export only the package's contract; the rest is lowercase.
- Do not repeat the package in the symbol: `http.Server`, not `http.HTTPServer`.
- `NewXxx(deps...)` constructors return the struct assembled from its dependencies: Go's dependency injection, no framework.
- Interfaces named after the noun (`NewsRepository`, not `INewsRepository`); single-method ones with `-er`.

## Control flow

No `while`: `for cond { ... }` is the conditional loop, `for range` the full traversal.

## Errors

- A small set of app error constructors (`errors.NotFound(...)`, `errors.InvalidCredentials(...)`, `errors.Internal(...)`) wraps a message and carries a code the caller switches on to pick the HTTP status or behavior. Not `errors.New(...)` everywhere.
- No bare `panic` in request or business logic; it is for startup or unrecoverable programmer errors. A definitive failure returns an error and the caller (the handler layer) decides the response.

## Function shape

Several locals needed together go in one `var (...)` block at the top.

## Comments

A godoc comment starts with the symbol's name: `// Parse reads ...`.

## Testing

Name tests `Test<Type>_<Method>_<Case>` (`TestAuthHandler_Login_InvalidCredentials`), one test per behavior or branch.

## Efficiency

Wrap an error once, at the boundary where context is added, not again at every level.
