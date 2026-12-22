# Java

Modern Java (17+): records, sealed types, switch expressions and the standard library already solve most of what older code did by hand.

## Naming

Follow the standard Java conventions and the project's formatter; do not restate them.

- No `I` prefix on interfaces, no `Impl` suffix.

## Resource management

- Anything holding a file, socket, connection or lock implements `AutoCloseable` and opens in a `try (...)` header. No hand-written `close()` in `finally`, no resource in a field with the release left to "someone".
- A lock is released in `finally` right after `lock()`; keep the critical section short.
- Never rely on `finalize()` or the GC for anything but memory.

```java
String firstLine(Path path) throws IOException {
    try (BufferedReader in = Files.newBufferedReader(path)) {
        return in.readLine();
    }
}
```

## Errors

- Your own exception types (`ConfigNotFoundException`, `ConfigInvalidException`). Never `throw new Exception(...)` or `new RuntimeException(...)`.
- Checked for failures the caller can recover from (missing file, refused connection); unchecked for programming errors (a violated precondition). No `throws Exception` to avoid thinking.
- Catch the specific type, as late as the code that knows what to do. `catch (Exception e)` only at the top of a thread or request handler.
- Never swallow: no empty `catch`, none that only prints. Handle it, rethrow it, or wrap it with the cause: `throw new ConfigInvalidException(path, e)`.
- `Optional<T>` only as a return value that may be absent: not a field, not a parameter, never `get()` unchecked. For an expected failure with several kinds, a sealed result type beats `null` or an exception.
- `null` is not a result: return `Optional`, an empty collection, or throw.

## Control flow

- `switch` as an expression, assigned once, not an `if`/`else if` ladder with a `return` per branch. Over an enum or sealed type, omit `default` so the compiler flags a new case.
- A search uses the stream that carries the condition: `findFirst`, `anyMatch`, `allMatch`, `noneMatch`.

```java
Optional<Provider> found = providers.stream().filter(p -> p.matches(selector)).findFirst();
```

## Data first

- Plain data is a `record` (immutable, `equals`/`hashCode`/`toString` right). A closed set of states is an `enum`; a closed set of kinds with different payloads is a `sealed interface` with records.
- Fields `private final` unless something must change.
- No getter/setter pair per field. A bag of fields is a record.
- No mutable `static` field or singleton: pass the instance through the constructor.

## Classes

- A class exists for invariants: data that must change together or satisfy a rule. Private fields, rule kept by its methods.
- Composition over inheritance. Inherit for a real "is a" with a polymorphic interface, not to reuse two methods.
- `final` unless designed for extension.
- No class of only `static` methods standing in for a namespace unless the JDK does it (`Files`, `Collections`): a method belongs to the type whose data it reads.

## Function shape

- Grouped parameters are a record naming the concept.
- A method returning a boolean flag set by another parameter is two methods.

## Comments

Javadoc on public API says when the method throws.

## Testing

- One test class per class under test, named `XTest`.
- A test name says the case: `rejectsEmptyEmail`, not `test1`.

## Efficiency

- `StringBuilder` for a string built in a loop; `String.join` or `Collectors.joining` when the parts are already in a collection.
- Give an `ArrayList` or `HashMap` its capacity when the size is known.
- No boxing in a hot path: `int`/`long` over `Integer`/`Long`, and `IntStream` when summing.
