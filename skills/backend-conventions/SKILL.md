---
name: backend-conventions
description: >
  Conventions for the server side of an application that old-man does not
  decide: the fixed envelope of every REST response, the root, admins and
  users hierarchy with creating root from the CLI, and how the commands of a
  program are named and grouped. Use it whenever the task is to write or change
  an endpoint, an HTTP handler, a response or error body, the users and roles of
  a server, or its command line, even for a single function. Not for how the
  code itself is shaped (old-man), the screens and their text (ui-ux), nor the
  conventions every project shares (project-conventions).
---

# Backend conventions

One file per topic in `references/`: read the one matching the work before writing it.

| Topic | File | Decides |
| --- | --- | --- |
| API responses | `references/api-responses.md` | The fixed envelope of every REST response: `status`, `message`, `data`, `metadata` |
| Auth and users | `references/auth.md` | The root → admins → users hierarchy and creating root from the CLI. The auth layer itself is TODO |
| Command line | `references/cli.md` | `<program> <group> <action>`, not `group-action`; the same verbs in every group; help at every level; stdout, stderr and exit codes |
