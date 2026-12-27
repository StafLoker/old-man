# API responses

Every REST response has the same body, success or failure: the client learns one shape.

```json
{ "status": "success", "message": "Successfully flow added", "data": {}, "metadata": {} }
{ "status": "error", "message": "Failed to write flow file", "data": {}, "metadata": {} }
```

| Field | Holds |
| --- | --- |
| `status` | `"success"` or `"error"`, nothing else |
| `message` | What happened, in a sentence |
| `data` | The payload |
| `metadata` | Facts about the response, apart from the payload |

## Rules

1. **Four fields, always, in this order.** None left out, no fifth at the top level. Nothing to send in `data` or `metadata`: `{}`, never `null` or missing.
2. **`status` has two values:** a client decides on it, so no `"warning"` or `"partial"`.
3. **`message` says what happened, in words,** like a log line ("Failed to write flow file", not "error"). A client may show it as it comes.
4. **The payload is an object under `data`, and a collection has a name:** `"data": { "flows": [ ... ] }`, not `"data": [ ... ]`. A named key lets the response grow without breaking clients.
5. **The HTTP status code still counts:** `status` repeats the result, it does not replace the code (2xx success, 4xx or 5xx error).
6. **One function builds the envelope:** a handler calls `ok(message, data, metadata)` or `error(message, data, metadata)`, never writes the JSON by hand.
7. **An error message hides the inside:** no stack trace, path, query or library name. The detail goes to the log with context.
8. **A client reads `status` and `message`.** On error it shows `message`, and falls back to the HTTP status text when the body is not the envelope (a proxy error, a timeout).
