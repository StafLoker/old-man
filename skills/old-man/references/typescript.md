# TypeScript

The JavaScript reference applies here too (control flow, errors, resource release). This file adds what the type system gives and asks. Turn `strict` on and keep it on.

## Data first

Write the types of the data before the functions that use them.

- An object shape is an `interface` or `type` in a `types/` module, named for what it is (`Flow`, `RetrySettings`); functions take and return those names.
- A closed set of states is a union of literals; a closed set of kinds with different fields is a discriminated union on one literal field, so an invalid combination cannot be written:

```ts
type FlowApp = { type: 'window'; path: string } | { type: 'web'; browser: Browser; url: string }
```

- A closed set of states is a union of literals (`type State = "idle" | "busy"`), not an `enum`: it is only a type, so it generates no code.
- Mark what must not change `readonly`; a function that does not modify its argument takes `readonly T[]` or `Readonly<T>`.
- No `any`. Data from outside (JSON, a message, a caught error) is `unknown` until checked.

## Boundaries

- Where data comes in (HTTP body, file, IPC message), check it once: a type guard (`function isCmdError(e: unknown): e is CmdError`) or a schema validator. After that the types are trusted.
- `as T` is a promise the compiler cannot check: only right after a real check, never to silence an error. `as unknown as T` and `!` on a value that can be null are the same promise, louder.
- Write out the result type of what a module exports; inside a function, let inference work.
- DTOs (the shape on the wire) stay apart from domain types; one function maps between them.

## Errors

- One function turns any caught value into a message (`extractMessage(error: unknown): string`) and everything that reports an error goes through it.
- Where failure is a normal result (a lookup, a parse), return a union instead of throwing: `{ ok: true; value: T } | { ok: false; error: ParseError }`.
- A `switch` over a union ends with a branch assigning the value to a `never` variable, so a new case stops the build.

## Control flow

- Narrow with checks the compiler understands (`typeof`, `in`, `instanceof`, the discriminant field), not casts after the fact.
- `??` for a default, not `||`, when `0` or `''` are valid.

## Resource management

A composable or store that opens a timer, listener or subscription releases it in `onScopeDispose` or `onUnmounted`; an `AbortController` cancels a request the user no longer needs.

## Naming

Follow the standard TypeScript conventions. No `I` prefix on interfaces.

## Function shape

- Grouped parameters are one typed options object.
- No overload where a union or default does the same.
- Generics only when the result type depends on the input type.

## Efficiency

- In a computed value or render function, no work that does not depend on what changed: derive once and reuse.
- Import only what is used (`import type` for types); load a heavy module lazily where first needed.
