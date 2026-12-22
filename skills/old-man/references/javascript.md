# JavaScript

Plain modern JavaScript (ES modules, no transpiler assumptions) in a browser app built with a bundler.

## Naming

Follow the standard JavaScript conventions and the project's formatter.

- `const` by default, `let` when the value changes, never `var`. Always `===`.

## Data first

- Constants live together in one frozen object per concern (`INTERVALS`, `ROUTES`, `API_ENDPOINTS`), not as numbers in the code. `Object.freeze` stops a stray assignment; freeze nested objects too if they matter.
- Data that crosses a boundary (an API response, a stored value) is checked once where it enters and turned into a class or plain object with known fields. Inside, nobody tests whether a field exists.
- A closed set of states is a frozen object of named values, not loose strings repeated in comparisons.
- Shared state is an instance (`new BackendStore()`) created once in the entry point and passed through the constructor.

## Control flow

- `?.` and `??` over a staircase of `&&`.
- A search uses the method that carries the condition: `find`, `findIndex`, `some`, `every`.
- `await` in a loop only when each step needs the previous one. Independent calls: `Promise.all`; one that may fail alone: `Promise.allSettled`.
- Every promise gets an `await` or `.catch`: an unread failure is lost.

```js
const found = nodes.find((node) => node.hostname === host)
```

## Errors

- A failure the caller must tell apart gets its own class extending `Error` (`class AuthRequiredError extends Error`), chosen with `instanceof`.
- Keep the original: `new ConfigError('invalid', { cause: error })`.
- Catch where something can be done (retry, show a message, fall back). A `catch` that only calls `console.error` hides the failure: log and rethrow, or handle.
- Throw `Error` objects, never strings. In a `catch`, `error` is `unknown`: check its type before reading `.message`.
- A function returns its result or throws. A result object with an `error` field is acceptable at one explicit boundary (a health probe), not by default.

## Resource management

Every timer, listener, observer and connection is released by the class that created it, in one method mirroring the one that started it.

- `setInterval` with `clearInterval` in `stop()`; `addEventListener` with `removeEventListener` (or an `AbortController` signal) in the teardown of the page or component.
- A custom element adds listeners in `connectedCallback` and removes them in `disconnectedCallback`.
- A page has `mount` and `unmount`: what one starts, the other stops.

```js
start() { this.timer = setInterval(() => this.check(), INTERVALS.backend.healthCheck) }
stop() { clearInterval(this.timer); this.timer = null }
```

## Classes and modules

- A class is for state with rules. Related pure functions are a module that exports them, not a class of statics.
- Assign fields at the top of the constructor. Private state is `#field`, not an underscore nothing enforces.
- A getter/setter that only copies to and from an attribute is the cost of a custom element; elsewhere a public field is enough.
- Composition over inheritance. A base class (`BasePage`) is fine for a real contract with several implementations; it throws if the abstract method is not overridden.

## Function shape

- Grouped parameters are an options object with defaults in the destructuring: `function load({ retries = 3, timeout })`.
- Arrow functions for short callbacks; a named `function` where a stack trace should show the name.

## Comments

A JSDoc `@typedef` names the shape of an object.

## Efficiency

- Read the DOM once and keep the reference; no query inside a loop.
- Batch DOM writes and take layout reads out of the write loop.
- Debounce or throttle a handler on scroll, resize or input.
