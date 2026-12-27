# Users and roles

The multiuser pattern for an app with accounts, and how its first user is created. The authentication layer (sessions, tokens in requests) is not written yet.

## The hierarchy

```
root (one) → many admins → many users
```

- **root:** the single owner of the system, usually who administers the server.
- **admins:** handed out by root; manage the users below them.
- **users:** work with the data; manage nothing.

Each role manages only the roles under it: root manages everyone but itself, an admin manages plain users, only root changes roles, and nobody creates, demotes or deletes root through the app.

## Creating root: from the CLI, once

No setup page or API call creates root: a setup flow that runs once in the life of the app is a door to defend until used. Whoever sets up the system already has access to the server, and that access is the credential.

The command takes and prints no password. It creates root and prints a **one-time link or token to set the password**; the person opens it on the site and chooses their own.

```
server root create <username>    # creates root, prints /reset-password#token=...
server root reset-password       # prints a new link for root
```

- `root create` fails if a root exists and points at `root reset-password`; `root reset-password` fails if there is none and points at `root create`. Each failure has its own message and exit code.
- The token expires in 30 to 60 minutes and is stored hashed.
- The link goes to **stdout**, the explanation to **stderr**: the link can be piped. The token is in the URL fragment (`#token=...`), which the browser does not send to the server.
- Command naming: `references/cli.md`.

## Recovering root: also from the CLI

Resetting root's password over HTTP is the easiest way in for an attacker, so no endpoint does it. If root loses access, whoever has the server runs `root reset-password`. Other roles reset through the normal flow: an admin or root issues a reset token for the users they manage.

## Variant: seed at first start

The server can skip `create`: at start it seeds root with a fixed username and a random password nobody knows, and `reset-root-password` prints a token and its expiry to set a real one. Same security (only the server's CLI produces the token); it saves a command, at the cost of a username fixed in the code.

## Rules

1. One root, created only from the CLI. No endpoint creates it, lists it as assignable, or lets another role manage it.
2. The CLI hands out a token to set a password, never a password.
3. Root's password is recovered only from the CLI, never over HTTP.
4. Tokens expire, are single-use and stored hashed.
5. Roles are a closed set (`root`, `admin`, `user`); what each can manage is written in one place, not per handler.
