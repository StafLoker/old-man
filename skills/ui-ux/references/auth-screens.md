# Sign-in and password screens

The screens before a person is in: sign in, and set or reset a password. How root and the first password are created is in `backend-conventions` (`references/auth.md`).

## The layout

One layout holds every screen of this kind; each page fills only its content.

```
┌──────────────────────────┬──────────────────────────┐
│ logo (name)              │  ┌────────────────────┐  │
│                          │  │   decorative       │  │
│     title                │  │   image, rounded   │  │
│     subtitle             │  │                    │  │
│     [ form, narrow ]     │  │   short slogan     │  │
│ © year name              │  └────────────────────┘  │
└──────────────────────────┴──────────────────────────┘
```

- **Two equal columns:** form left, image right.
- **Left:** the logo on top, the form centred in the free space and narrow (about 24 rem), the footer `© year name` centred at the bottom.
- **Right:** a rounded image with a margin, a tint of the primary colour so the text reads, and a two-line slogan (one light, one bold) at the bottom left.
- **The image is decoration:** hidden from assistive technology, and nothing needed to use the screen.
- **Small screens:** hide the image, the form takes the full width; on a phone the picture only pushes the form down.
- **Name, logo and colours come from one place** (brand config or theme), not from each page.

## The sign-in form

```
Title            "Sign in"
Subtitle         "Enter your details"
Username         label above, autocomplete: username
Password         label above, autocomplete: current password, show/hide
[ error message ]            only when there is an error
[ Sign in ]                  full width
Forgot your password?        small link, centred, under the button
```

1. **The heading and the label-with-field are shared components,** not markup copied per page: every screen then has the same heading and every label is tied to its field.
2. **Labels above the fields,** not placeholders standing in for labels.
3. **The right autocomplete hint** (username, current password, new password) so the password manager works.
4. **A show/hide toggle** for the password; no strength meter on sign in.
5. **While it sends,** the button shows it is loading and the fields are disabled: it cannot be sent twice.
6. **The error sits above the button,** stays until the next try (not closable) and says what the server said, in the user's language.
7. **The first field has focus** when the screen opens.
8. **Forgot password is a link** to its own screen, not a button.

## The set-password screen

Reached from the link that root or an admin hands out (`auth.md`). It shows one step at a time: `checking` the token, `token` (ask for it when the link had none), `form`, `invalid`, `done`.

- **The token comes in the URL fragment** (`#token=...`), which the browser does not send to the server. The page reads it and removes it from the address at once, so it stays out of the history. On a surface with no fragment, a deep link carries it once and the app drops it after reading.
- **Check the token before the form shows.** A bad or expired token goes to `invalid`: the link does not work and why, ask the administrator for a new one, a link back to sign in. The form never opens.
- **Two fields:** the new password and its confirmation. The rules show under the first field as the person types. The client says "Passwords do not match" and checks the same rules as the server before asking it.
- **Done:** a heading "Done", a line that the password is set, a full-width button to sign in.

## Not decided yet

TODO: session expiry, sign out, a locked account; sign-in for a first-time visitor with no account; dark theme for the layout. Do not invent them: ask.
