# Rust

## Naming

Follow the standard Rust conventions and the project's formatter.

- `pub` only for the module's contract; the rest private, `pub(crate)` for what the crate shares.
- A folder's `mod.rs` only declares and re-exports.
- Constants that belong together live in a small named module (`exit_code::SUCCESS`, `exit_code::USER_CANCELLED`), not as loose magic numbers.

## Control flow

- `?` right after every call that can fail, as Go's `if err != nil`.
- A search uses an iterator adapter (`position`, `find`, `any`, `all`, `take_while`).
- `match` with one arm per case replaces an `if`/`else if` chain; values meaning the same go in one arm (`SUCCESS | EXECUTION_ERROR => Ok(())`).
- `if let` / `let ... else` for the one case that matters; never nested.

```rust
let found = items.iter().find(|item| item.is_target());
```

## Errors

- One `enum` per layer, a variant per kind of failure the caller can tell apart, data in the variant (`ExecutableNotFound { path }`, `ProcessFailed { exit_code }`). No `String` errors or `Box<dyn Error>` where the caller switches on the kind.
- Convert foreign errors once, at the boundary, with `impl From<E> for YourError`, so `?` does it.
- No `unwrap()` or `expect()` in request or business logic: a definitive failure returns `Err`. `expect` is for startup (building the app, loading what must exist) and a condition the code just proved.
- Ignore a result with `let _ =` only when failing changes nothing (a UI event nobody listens to).
- Hold files, locks, handles and guards in a variable so `Drop` releases them. A guard that must outlive the call goes to the owner, not a global.

```rust
// bad
fn read_port(raw: &str) -> u16 { raw.parse().unwrap() }

// good
fn read_port(raw: &str) -> Result<u16, ConfigError> {
    raw.parse().map_err(|_| ConfigError::InvalidPort(raw.to_string()))
}
```

## Data first

- Model states as an `enum` with each state's data inside, so an invalid combination cannot be written (`RecordingTarget::Window { app }` / `RecordingTarget::Web { browser, url }`, not a struct with every field optional).
- A function that validates and returns the checked value (`existing_executable(path) -> Result<PathBuf, _>`) beats a `bool` check the caller can forget.
- No `static mut`, and no `lazy_static`/`OnceLock` holding mutable state any function can reach. A struct owns the state and passes it (`&mut`, or `Arc<Mutex<_>>` when threads share it). Constants and fixed tables are fine as `const`/`static`.

## Function shape

- Take the cheapest borrowed type: `&str` not `&String`, `&[T]` not `&Vec<T>`, `&Path` not `&PathBuf`. Own only when the function keeps it.
- A platform split is `#[cfg(...)]` on a whole module with a mock for other platforms (`init::executor` / `init::mock`), not `cfg` lines through the logic.
- `unsafe` stays in the smallest function that needs it, behind a safe signature, with the line before saying why it is sound.

## Comments

Docs use `///`.

## Testing

- Tests go in `tests/` and use the public API. One test per behavior, named for the case (`rejects_zero_port`).
- A test that needs the OS, the network or a clock takes it as a parameter.

## Efficiency

- Do not `clone()` to silence the borrow checker: borrow, or restructure ownership. A clone is fine when the value crosses a thread or outlives the caller.
- `Vec::with_capacity(n)` when the size is known; iterators over collect-then-loop.
- Build a string once with `format!` or `push_str`, not repeated `+` in a loop.
- Do not wrap the same error at every level; add context once, where it is new.
