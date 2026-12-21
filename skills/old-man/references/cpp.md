# C++

## Naming

- `PascalCase`: classes, structs, enum types (`HttpClient`, `HttpMethod`).
- `snake_case`: methods, variables, parameters, namespaces (`send_request()`, `httpclientpp`).
- Members `snake_case_` (`base_url_`): told from a local without finding the declaration.
- `SCREAMING_SNAKE`: `constexpr` constants (`MAX_URL_LENGTH`); enum values prefixed with the enum type (`HTTP_METHOD_GET`); macros prefixed with the module (`HTTP_CLIENTPP_VERSION`).
- One namespace per module; symbols inside take no module prefix: `httpclientpp::HttpClient`, not `httpclientpp_send()`.
- `constexpr` over macros (typed, scoped, debuggable); a macro only for the preprocessor (version, conditional compilation).

## Resource management: RAII

- No loose `new`/`delete` in application code. A resource lives in a type that releases it: `std::vector`, `std::string`, `std::fstream`, `std::unique_ptr`, `std::lock_guard`.
- `std::unique_ptr` by default. `std::shared_ptr` only when ownership is truly shared and nobody can tell who dies last, never to avoid deciding who the owner is.
- An API that gives a raw handle and its release function is used as it comes. Wrapping it "to make it more C++" is a layer that adds nothing.

```cpp
void dump_config(const char* path) {
    FILE* f = fopen(path, "r");
    if (!f) return;
    print_contents(f);
    fclose(f);
}
```

## Errors

The default is to return the failure and check it on the spot. Exceptions are for the exceptional.

- A function that can fail in expected ways (parsing, a lookup that may miss, opening a file) returns the result or the error: `std::expected<T, Error>` (C++23), `std::optional<T>` when the only failure is "not there", or your own error enum.
- The error is an `enum class`, not a loose `int`.
- Throw for failures the surrounding code cannot handle and that should travel up to a handler, or from a constructor that cannot leave the object valid (no return value).
- Thrown types derive from `std::exception`. Catch by `const&`, never by value.
- Not control flow: a "failure" in half the cases is a result, not an exception.

```cpp
// bad: exception for an expected case
if (text.empty()) throw std::runtime_error("empty");

// good: the failure is in the return type
enum class ParseError { PARSE_ERROR_EMPTY, PARSE_ERROR_NOT_A_NUMBER, PARSE_ERROR_OUT_OF_RANGE };
std::expected<uint16_t, ParseError> parse_port(std::string_view text) {
    if (text.empty()) return std::unexpected(ParseError::PARSE_ERROR_EMPTY);
    // ...
}
```

## Control flow

- `if` with initializer scopes a temporary to its `if`: `if (auto it = map.find(key); it != map.end())`.
- Before a hand-written loop, check `<algorithm>` (`std::find_if`, `std::any_of`, `std::count_if`): the name states the intent and the stop condition sits in the call.

```cpp
auto it = std::find_if(providers.begin(), providers.end(),
                       [&](const Provider& p) { return p.matches(selector); });
```

## Const and parameters

`const` goes where it tells the reader something: real constants and parameters. On every local it is noise.

- Pass by `const&` what is expensive to copy (`std::string`, containers: the most common performance mistake); by value what is cheap (primitives, `std::string_view`, `std::span`); by value plus `std::move` when the function keeps a copy.
- `std::string_view` and `std::span` take read-only data without owning it or leaving raw pointers in the signature.
- Non-mutating methods end in `const`.

## Classes

- A class exists for invariants: data that must change together or satisfy a rule. A group of fields with no rules is a `struct` with public members.
- No trivial getters and setters. A field read and written freely from outside is public.
- Composition over inheritance. Inherit for a real "is a" with a polymorphic interface, with a virtual destructor in the base. Not to reuse two methods: that is a free function or a member.

## Templates

If the template expects something of the type, say it with a concept (`template <std::integral T>`), not a twenty-line instantiation error.

## Efficiency

- `reserve()` before filling a `std::vector` of known size.
- `emplace_back` to build in place instead of `push_back` with a temporary.

## Testing

A lightweight framework (Catch2, doctest, GoogleTest), one test file per module.
