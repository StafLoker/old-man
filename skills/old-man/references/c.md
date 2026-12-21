# C

## Naming

- A module's public symbols carry its prefix as a stand-in for a namespace (`cfgparser_load_kv`, `http_client_send`): it avoids link collisions and shows where each symbol comes from, also inside an application.
- One casing per category: types are typedef'd structs/enums in `PascalCase` (`HttpRequest`); functions and variables `snake_case`; macros and constants `SCREAMING_SNAKE`, prefixed too (`HTTP_SERVER_MAX_PORT`).

## Function shape

- A function that can fail returns an `int` code and gives its output through pointer parameters (`int cron_parse(const char *expr, CronExpr *out)`). Pointer-returning functions are for "produces a heap object or returns NULL".
- Internal helpers are `static`: C's "private", keeps the visible surface small.

```c
/* bad: NULL mixes "empty" with "failed", no detail */
CronExpr *cron_parse(const char *expr);

/* good: explicit code, output by pointer */
int cron_parse(const char *expr, CronExpr *out) {
    if (!expr || !*expr) return CRON_ERR_EMPTY;
    /* ... */
    return CRON_OK;
}
```

## Memory management

- Zero heap allocations for anything bounded: fixed `char[N]` fields for keys, names and headers with a known maximum, not `char*` plus `malloc`.
- Where growth is unavoidable (response bodies, header arrays), a dynamic array that doubles its capacity (`count`/`capacity` pair), never a realloc per item.
- Every function returning a heap value has a paired, named free function that accepts `NULL` (`http_client_free_response(NULL)` is a no-op). If `_start`/`_send`/`_get` allocates, a matching `_free`/`_stop` exists, so ownership is never unclear.

```c
/* bad: realloc per header, no paired free */
headers = realloc(headers, sizeof(char *) * (n + 1));

/* good: doubling growth, paired free */
typedef struct { char **items; int count; int capacity; } HeaderList;

void header_list_add(HeaderList *list, const char *h) {
    if (list->count == list->capacity) {
        list->capacity = list->capacity ? list->capacity * 2 : 4;
        list->items = realloc(list->items, sizeof(char *) * list->capacity);
    }
    list->items[list->count++] = strdup(h);
}

void header_list_free(HeaderList *list) {
    if (!list) return;
    for (int i = 0; i < list->count; i++) free(list->items[i]);
    free(list->items);
}
```

## Errors

- One flat set of int error codes per module, `#define PROJECT_ERR_FOO`, success always `0`: usable in preprocessor checks and stable across a versioned header/ABI.
- The sign is your choice, consistent per module, unless the function returns a useful positive value (a count, bytes read, an index): then errors are negative, or they collide with real values.
- Propagate through the return value, checked at the call site. `errno` only when wrapping a syscall that uses it.

## Header vs source

- Headers hold: version macros, error codes, size and limit constants, public typedefs, small inline validation macros, prototypes of public functions.
- The rest (parsing internals, helpers, callbacks) lives in the `.c` as `static`.
- A struct that several translation units of the module need, but outsiders do not, still goes in the module's one header, not a private one.

## Comments

A public header's Doxygen covers types and macro groups too, not only functions. Section banners in `.c` files are fine.

## Efficiency

- A fixed-size bitset over a set/hashmap when the domain is small and known (day-of-week or hour fields): O(1) test, no allocation, cache friendly.
- A buffer's growth factor is a named constant, not a bare `2`.

## Testing

A `tests/` directory with a lightweight framework (vendored Unity, for example): one `test_<module>.c` per module, fixtures in `tests/fixtures/`, built as a separate binary.

## Project organization

- `include/<domain>/*.h` mirrored by `src/<domain>/*.c`.
- Optional third-party integrations behind compile-time `-D` flags, so the core has no dependencies by default.
