# Python

## Naming

Follow PEP 8 and the project's formatter.

- `_` prefix on every internal detail; no prefix means contract.
- States and modes in enums, not magic strings or ints (`ResolveMode.WRITE`).

## Function and method structure

- Small single-purpose private methods, one per pipeline step, called in order from one public orchestrating method (`_map_app`, `_map_settings`, `_map_variables` called from `map_2_flow`). The orchestrator reads like an index.
- Complete type hints everywhere, including private helpers and dataclass fields.
- Grouped parameters are a dataclass or small context object.

## Control flow

- `match`/`case` over a long `if/elif` chain when dispatching on a discriminated type.
- `next((x for x in seq if cond), None)` for "first or None": the stop condition is in the expression.
- Generator expressions when the result is traversed once: `sum(x.price for x in items)` builds no list.

## Errors

- Root your own hierarchy in one shared base (`class FlowError(AppError)`) that carries an error code; each subclass is a short one-liner mapping to its code, no logic duplicated per exception.
- Catch `Exception` broadly only at the outer boundaries (top-level run, cleanup) to guarantee reporting and cleanup. Internal code raises and catches specific types.
- `raise X(...) from e` keeps the original cause.
- Exceptions are for real failures. An expected "not found" returns `None` and the caller checks it with a guard.

## Class design

- Frozen dataclasses for immutable value and config objects (built once, no setters).
- A constant used by one class lives in it as `NAME: Final = value` (or `ClassVar[...]`) and is read as `Class.NAME`, as in Java. Module level is for constants several classes or functions share, not because Python allows it.
- Composition over inheritance to share behavior (a class receives a list of providers or strategies, not a subclass per variant).
- Natural equality or order: `__eq__` with `__hash__`, `__lt__` with `functools.total_ordering`, or `@dataclass(order=True)` for plain data.
- Inheritance only for a real "is a", typically `ABC` + `abstractmethod`, each abstract method one bounded capability.

## Module organization

- A class that is a conceptual piece of real size gets one `snake_case` file (`if_action.py` → `IfAction`). Several small cohesive classes (exceptions of one family, related value dataclasses) share one file.
- A package's `__init__.py` re-exports the public names as a flat facade via `__all__`.
- `from __future__ import annotations` with `TYPE_CHECKING` guards avoids runtime import cycles when a module needs a type only for annotations.
