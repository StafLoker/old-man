# Rules

The concrete rules of `SKILL.md`. Apply them to every line you write.

## Control flow

### Few exit points

Keep a function's exit points to the minimum. An early `return` is fine as an initial guard (validating parameters or resources at the start), not scattered through the main logic.

Checks on the *same* value go into one condition, written either as a guard that returns or as an `if` holding the body: both are one exit. Wrong: a `return` per check, or an `if` inside an `if`. With one or two conditions, keep the body inside the `if`; when that would build a pyramid, use the combined guard and keep the body flat.

Why: "if x is valid, do the thing" reads as one sentence, and fewer lines means less to review and less to drift out of sync.

```
// bad: nested
if (x != null) { if (x.isValid()) { /* logic, two levels deep */ } }

// bad: a return per check
if (x == null) return
if (!x.isValid()) return

// good: one condition, as a body or as a single guard
if (x != null && x.isValid()) { /* logic */ }
if (x == null || !x.isValid()) return
```

Separate operations that fail for their own reasons are not the same value: check each where it happens (`if err != nil { return nil, err }` after each call in Go). Merging them hides which one failed.

### Explicit loop conditions

The condition that ends a loop is in its header. `return` or `break` inside a loop to exit it is prohibited.

- `for`/for-each only to iterate the full range.
- `while` for a conditional exit (stop at X, or while Y holds). Where `for` takes a condition (C, C++, Java), it can express this too.

Why: "when does this loop stop?" is answered on one line, not by scanning the body.

```
// bad: exit hidden in the body
for (i = 0; i < items.length; i++) { if (items[i].isTarget()) break; process(items[i]) }

// good
i = 0
while (i < items.length && !items[i].isTarget()) { process(items[i]); i++ }
```

## Errors and failure

### Differentiated errors

A function that returns errors tells the *kind* of failure: specific codes or types (`ERR_NOT_FOUND`, `ERR_INVALID_INPUT`, exception classes), not one generic error. The caller reacts per case and cannot do it by parsing a message.

```
// bad
throw new Error("something went wrong")
// good
throw new NotFoundError(`user ${id} not found`)
```

### Recovery before failure

Try to recover the state after an error, not die. Handle and report it (log, screen); do not leave it to kill the process. An operation that can fail transiently (starting a service, opening a connection) is retried a bounded number of times. A hard failure is the last resort, not the outcome of the first error.

### Resource management

Every acquired resource (memory, connection, file, lock) has one deterministic release point, tied to the owner's lifecycle where possible: `defer` right after acquiring in Go, RAII in C++, a context manager or `try/finally` in Python, a paired `_free` in C.

## Shape of the code

### File and function length

As long as the work needs. Do not split a cohesive function for crossing a line count, and do not pad one.

### No one-line functions

If the body is one line, put that line where it is used. A wrapper hides the expression behind a name and sends the reader elsewhere to find a multiplication. It also costs at runtime when not inlined (stack frame, arguments, jump, return, paid on every iteration of a hot loop), and inlining depends on the optimizer, the level, module boundaries and virtual calls.

```
// bad
const final = applyDiscount(total, user.discountRate)   // applyDiscount(a, r) { return a * (1 - r) }
// good
const final = total * (1 - user.discountRate)
```

Extract when there is a real reason: it is called from several places, the name explains a calculation that is not clear without it, or the body is a conceptual step of its own. "It looks tidier" is not one.

### Function parameters

3-4 at most; 5-6 as a justified exception, never more. Beyond that, group them in a struct/object: a long list hides a concept (a request, a config, a context) that deserves a name.

### Variable declaration

Declare variables and attributes at the top of the class, struct, function or scope (`{...}`), grouped by type, so the shape of the scope reads before the logic.

Why: the variables are the data the scope works on (*Data first*). The reader learns what it holds and what states it can be in before reading the logic, instead of finding data scattered between statements. Same philosophy as grouping parameters in a struct, banning globals and keeping class state private.

Exception: a short function with 1-3 variables may declare them near their use.

### Global variables

Prohibited, except a resource shared between threads and protected by a mutex. Module-level state belongs to a class or an explicit context struct. If two parts share state, the relationship shows in a constructor or a signature.

```
// bad: hidden dependency
let currentUser = null; function loadDashboard() { return renderFor(currentUser) }
// good: in the signature
function loadDashboard(user) { return renderFor(user) }
```

### Classes are sealed boxes

Design a class around how it is used from outside, like an integrated circuit used through its pins. If using it requires reading its body, it is badly designed.

- **One responsibility.** If describing it gives two unrelated things, they are two classes.
- **Minimal public surface.** Every public method is a promise. Details go private.
- **The interior can be rewritten** without touching the callers.
- **It cannot be used wrong.** Public methods always leave the object valid: no half-initialized state, no required call order. If "first this, then that" is needed, that sequence lives inside.

### Order inside a file

Constants first, then the public type with its attributes (public or private, always at the top of the class), then its public members, then its private members in the order they are used. A reader going top to bottom meets the surface first and the details after.

### Don't fragment into many small files

If the content fits in one or a few cohesive files, do not make a file per function, handler or component by habit. Split for size or responsibility.

## Comments

Document only what the code cannot say. Names, parameter names and types should already say what a function does; a comment then adds nothing and goes stale.

Write one when:

- the *why* is not visible: a workaround, a non-obvious constraint, a business rule the types do not express, a deliberate shortcut (`shortcut: <the limit>, <when to upgrade>`); or
- the function is part of a **public library interface** whose header or signature is the only contract the caller sees. Use the language's standard doc (Doxygen for C/C++, docstrings for Python, JSDoc/TSDoc for frontend).

A function doc has: what it does, in one line; each parameter's purpose, only when there are more than three; what it returns, only when the name does not say. When the head says it all, no doc, and before writing one, try renaming. A parameter line is about purpose, not type: the signature has the type.

```python
def next_retry(attempt: int) -> float:       # no doc: the head says it all

def merge(base, overlay, strategy, depth, on_conflict) -> dict:
    """Merge two settings trees into a new one.

    strategy: how a key present in both is resolved ("replace" or "join").
    depth: levels to merge; deeper levels are taken from overlay.
    on_conflict: called with the key when strategy cannot decide.
    Returns the merged tree; neither input changes.
    """
```

No story in a doc: no history, no "used when", no repeat of what the code below does. Inside a body, comment only a decision the reader would have to reconstruct; never restate the next line. A doc and its code change together: one that no longer matches is fixed or removed in the same commit.

## Beyond the written rules

Patterns visible in code written this way; they follow from "every line has to earn its place".

### No premature abstraction

No interface for one implementation, generic wrapper for one caller, or config knob for a value that never varies. Add the abstraction when a second real use appears.

```
// bad: one implementation, ever
interface PaymentGateway { charge(amount) }  class StripeGateway implements PaymentGateway { ... }
// good
class StripeGateway { charge(amount) { ... } }
```

### No single-use variables

A variable written once and read once on the next line is not needed: use the expression. Readability comes first: keep the variable when inlining nests a call inside another (`use(read(c))`) or packs a long line. Drop it when it only hands a value on (`return x`).

```
// bad
const subtotal = order.items.sum(); return subtotal
// good
return order.items.sum()
```

Exception: the name explains what the expression does not. The variable is then the comment.

```
const isEligibleForRefund = order.age < 30 && order.status == "delivered"
if (isEligibleForRefund) { ... }
```

### No alias variables

Do not copy a member into a local only to type less. `alias = obj.attr` plus several uses makes the reader keep two names for one value and check that neither changed.

```
# bad
count = order.items.count
if count > limit: ...
total = price * count
# good
if order.items.count > limit: ...
total = price * order.items.count
```

A local is right when its name says what the expression does not, when the value must be a snapshot because the member changes later, or when it is costly and read in a loop.

### Operators for natural comparisons

Where the language allows it, define `==`, `!=`, `<`, `<=`, `>`, `>=` (and `+`, `-` for values that add and subtract) for a type with natural equality, order or arithmetic, so callers write `a == b` and `a < b`, not `a.equals(b)`. Define the family whole (equality with its hash, order with every comparison). Without operator overloading (Java), use the standard methods: `equals`, `hashCode`, `compareTo`.

An operator keeps its usual meaning. A `<<` that logs or a `+` that appends an unrelated item is a trick: name the operation.

### Efficiency by default

Use the minimum number of branches the logic needs: fewer branches, fewer paths to test.
