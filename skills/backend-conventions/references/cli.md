# Command line interface

How the commands of a program are named and grouped: the program that runs a server, and any CLI with more than a couple of commands.

## A group, then an action

A command is `<program> <group> <action> [arguments] [flags]`: the group is the thing (a noun), the action what is done to it (a verb). Never join them in one word.

```
server root create <username>        not   server root-create
server root reset-password           not   server root-reset-password
server user list                     not   server list-users
server user delete <username>        not   server delete-user
```

- **Why:** groups can be listed (`server root --help` shows everything about root), a person finds an action by knowing the thing, and a new action costs one word under an existing group. A flat list of `thing-verb` commands grows into an unsorted wall of names to learn one by one.
- **A hyphen joins the two words of one action** (`reset-password`), never the group and the action.
- **Two levels are normal;** a third only for a large group (`server db migrate up`). A command that needs four levels is two programs.
- **A program with one job** takes the action directly (`convert <file>`); groups start when there are two things to act on.

## Names

- **The same verbs in every group:** `create`, `list`, `show`, `update`, `delete`; a domain verb only when none fits (`enable`, `disable`, `reset-password`). If `user` has `delete`, `token` does not have `remove`.
- **The group is a singular noun** (`user`, not `users`), lowercase, one word where possible.
- **The domain's words,** those of the docs and the interface, not the code's.
- **One canonical name per command.** An alias (`ls` for `list`) is allowed and not documented as a second command.

## Behaviour

- **Help at every level;** a group run without an action shows its own help and lists its actions, not a bare error.
- **The same flag means the same everywhere:** a long name (`--output`), a short one only for the common ones; program-wide flags (`--config`, `--verbose`) accepted at any level.
- **Everything works without a prompt,** with flags and arguments, so a script can run it; a prompt only helps when a flag is missing.
- **A destructive action asks to confirm** and takes `--yes` to skip the question.
- **Result to stdout, explanation to stderr,** so the output can be piped (`auth.md`: the link is the only thing on stdout).
- **Differentiated exit codes:** 0 success, a separate code for a usage error, one per kind of failure the caller must tell apart (not found, already exists, not allowed). A failure names what to run instead, as `root create` does when root exists.
