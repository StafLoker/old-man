---
name: ui-ux
description: >
  Look and behaviour of the screens of an application, and the words on them:
  the layout of the pages a user sees, how they work, and the text of titles,
  buttons, hints, errors, empty states and the What's New notes. Use it when the
  task is to build or change a screen, starting with the sign-in and password
  screens ("login page", "pantalla de acceso", "AuthLayout", "reset password
  page"); the menu and navigation of the application (sidebar or top menu,
  tabs, what the URL holds); to write the text of the interface or an entry of
  WHATS_NEW.md ("texto de la interfaz", "mensaje de error", "что нового"); or to
  add languages and keep the text in a catalog (i18n). Not for how the code is
  shaped, which is old-man, not for conventions such as the API response
  format, which are backend-conventions, and not for the text of a user manual,
  which is user-manual.
---

# UI and UX

How the screens of an application look and behave, on any surface (web, mobile, desktop) and in any stack. One file per topic in `references/`: read the one matching the screen before writing it. A rule is about the design; a name from a framework in an example is only an example.

| Topic | File | Decides |
| --- | --- | --- |
| Sign-in and password screens | `references/auth-screens.md` | The split layout, the sign-in form, the set-password screen |
| Interface text and What's New | `references/interface-text.md` | Two styles, C-style (classic) and Y-style (Yandex): the shape of each kind of text, confirmations, errors and the notes for users |
| i18n | `references/i18n.md` | When to add it (also with one language, if other countries will use it) and how to keep all text in one catalog and name its keys |
| Navigation and page layout | `references/navigation.md` | Vertical menu by default and horizontal when the pages are wide; the page header; the address (URL or deep link) holds the state of the page, tabs included |
