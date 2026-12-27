# Navigation and page layout

How a person moves through the application and what its address says. For any surface: web, mobile, desktop.

## The menu: vertical by default, horizontal when the content is wide

- **Vertical (a sidebar or a drawer) by default:** it holds many entries, keeps the groups in view, and costs a width the content rarely needs.
- **Horizontal, at the top, when pages need the width:** tables with many columns, charts, anything read left to right. A sidebar takes 200 to 260 px from that content; a top bar leaves all of it.
- Decide once for the application, from its widest page, not page by page. One layout holds the menu and each page fills its slot.

A larger application groups its entries and opens each group as a submenu (Operations, Data, Administration). Mark the group and the entry that hold the current page. Do not draw what a role may not open.

```
┌────────────────────────────────────────────────────────────┐
│ logo  Group ▾  Group ▾  Group ▾                 user  exit │  menu
├────────────────────────────────────────────────────────────┤
│ Parent / Current page             [actions]  [primary]     │  page header
├────────────────────────────────────────────────────────────┤
│ Tab one   Tab two                                          │  tabs, if any
├────────────────────────────────────────────────────────────┤
│                  content, the full width                   │
└────────────────────────────────────────────────────────────┘
```

- **The page header is one strip,** the same on every page: the path on the left, the secondary actions then the one primary action on the right. Pages fill it; the layout draws it.
- **A path, not only a back button,** on a page inside another: "Collections / Invoices", the parent a link.

## The address says where the person is

The address is a URL on the web, a deep link on mobile, the route or argument that opens a window on desktop. Whatever changes what a page shows and that a person may return to or send goes in it, so that a reload, the back action and a pasted link land on the same screen.

- **The thing is in the path, its view in the query:** `/collections/12?tab=fields`. A link to a tab opens that tab.
- **Read on open, write on change:** the page reads the state from the address when it opens, and updates the address when the person changes it.
- **A change of view replaces the history entry,** it does not add one: Back leaves the page instead of stepping through every tab clicked.
- **Validate what the address says.** A value that is not a known tab, or a tab the role may not see, falls back to the first tab. An address is input from outside.
- **The same for the rest of a view's state:** a search text, filter, sort and page number, when people share the list or return to it. An open dialog or a row being edited does not go in.
- **A deep link opens the same screen as the menu,** whatever the app was doing: it reaches the screen after sign-in if the person was not in, and a link to something that does not exist or is not allowed opens the list or an error screen, not a blank page.
- **One scheme for the whole application:** the same parameter names and the same default (first tab written or omitted) on every page.
