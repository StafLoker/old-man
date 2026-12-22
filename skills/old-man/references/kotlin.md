# Kotlin

## Naming and layout

Follow the official Kotlin conventions and the project's formatter.

- A file may hold top-level `private const val` constants and stateless pure functions (a regex, a grammar table): idiomatic, not a global. Not mutable state (it belongs to a class) nor logic that builds or reads a type (it belongs to that type: `Measure.parseAll`, not a free `parseMeasures`).
- Data is a `data class`; a closed set of states an `enum class`; a closed set of kinds with different payloads a `sealed` type.

## Control flow

- `if`, `when` and `try` are expressions: assign the result and `return` once, not from each branch.
- An elvis `?: return` mid-logic is a hidden exit. No `return@label` to leave a loop body.
- A loop that only searches uses the function that carries the condition: `firstOrNull { it.name == x }`, `takeWhile`, `indexOfFirst`.
- No `!!` to silence the compiler on a value that can be null: use `?.`, `?:` or a non-null type.

## Errors

- One `sealed` type per family of failures, one subtype per kind the caller treats differently: `data object` when it carries nothing, a `class` with a payload otherwise.
- When the caller branches on the failure, return it as a value: `fun load(): ConfigError?` gives `null` or the kind.
- Catch the specific type, not a bare `Exception` or `Throwable`. A coroutine that catches `Exception` rethrows `CancellationException` first, or cancellation is swallowed.
- `require` and `check` for broken preconditions and programmer errors, not for input that may be bad.
- Keep the cause in the error and log it where the failure is handled; do not wrap it again further up.
- Release: `use {}` for `Closeable`, `try/finally` otherwise.

```kotlin
// bad: the caller cannot tell what failed
fun load(): Boolean = try { init(); true } catch (e: Exception) { false }

// good
sealed class ConfigError(val cause: Throwable) {
    class NotFound(cause: Throwable) : ConfigError(cause)
    class Invalid(cause: Throwable) : ConfigError(cause)
}

fun load(): ConfigError? =
    try { init(); null } catch (e: IOException) { ConfigError.NotFound(e) }
```

## Data first

- Mutable state is private and exposed read-only: `private val _state = MutableStateFlow(...)`, `val state: StateFlow<T> = _state.asStateFlow()`.
- No mutable `object` singleton: the owner creates the instance and passes it down.

## Function shape

- Grouped parameters are a `data class`.
- Interface overrides and `get()` accessors may be one line.

## Comments

KDoc (`/** ... */`) on an interface says what its implementation must do.

## Testing

- Name the test as a behavior sentence: `rejectsEmptyEmail`.

## Efficiency

- On big collections, `map`/`filter`/`drop` chains allocate a list per step: `asSequence()` or one loop. For a few dozen elements, the plain chain reads better.
- Build strings in a loop with `StringBuilder` or `buildString`, not `+=`.
