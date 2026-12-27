# Efficiency

Keeps a program cheap to run. Applies when code allocates memory, waits for an event or searches a collection.

- **Memory:** ask the system only for what you need. A known maximum size (an HTTP header name, a config line) takes a fixed-size stack buffer, not the heap. A buffer that must grow doubles its capacity each time it fills; growing by one copies the whole contents on every `append`.
- **Waiting:** never spin: `while (!ready) {}` burns a core for no work. Use the primitive that blocks until the event; if you must poll, sleep between attempts and lengthen the wait while it is not ready.
- **Searching:** a scan inside a scan of the same list is quadratic (100 elements: 10,000 comparisons; 1,000: a million). For many lookups in one collection, build a map or index first. A few dozen elements: the plain scan is clearer and the cost irrelevant.
