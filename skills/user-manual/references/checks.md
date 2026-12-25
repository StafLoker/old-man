# Checks: user manual

A check finds a problem a reader would actually hit; it is not a style score. Report a finding only when you can say what the reader suffers ("stops at step 3: the file it asks for is never explained"). No harm nameable, no finding. Numbers are hints of where to look, never pass/fail lines.

Work through the levels in order. Level 1 is reported and fixed first; a page with a level 1 problem is not finished however well it reads. Report grouped by level:

```
| Where (file:line) | Problem | What the reader suffers | Fix |
```

## Level 1: Wrong or harmful

The reader does the wrong thing, loses data, or cannot continue.

1. **Doc does not match the product** (labels, menus, options, defaults, states, messages). *Find:* compare every quoted label and value with the source strings, the running app or the user's screenshots. *Fix:* correct it; unconfirmed, `TODO(author)`.
2. **Dead end:** the reader is told to use something nobody explains ("download the agent", "ask your administrator", "resolve it with the editor options"). *Find:* for each noun the reader must obtain or choose, ask "where from? which one?". *Fix:* name the source, person or option; unknown, `TODO(author)`.
3. **Procedure cannot be followed literally:** a path never created, a step depending on something on another page, a command that fails when pasted. *Find:* walk the steps in order as someone who has read nothing else. *Fix:* add the missing step or prerequisite.
4. **Destructive action without warning** (delete, overwrite, reset, revoke, anything irreversible). *Find:* look for these verbs in steps. *Fix:* a warning before the step: what is lost, how to avoid or back up.
5. **Unsafe instruction:** passwords on the command line, security disabled to make something work, permissions wider than needed. *Fix:* a safe alternative, or state the risk plainly.
6. **Contradiction** between pages (or this manual and the technical docs) on names, counts, paths, behaviour. *Fix:* report both; correct only if the source settles it.
7. **Broken links and anchors.** *Find:* build the site with broken-link errors on if the generator supports it; otherwise follow each link. *Fix:* repair.

## Level 2: Cannot finish or cannot find

The information exists but the reader does not reach it or cannot act on it.

8. **Task told as prose** ("First you open…, then in the window that appears you…"). *Fix:* numbered steps, one action each.
9. **Step hides several actions or a choice, or variants share one list** (OS, surface, language): the reader does one and misses the other. *Fix:* split; one labelled block per variant, or a table.
10. **Reader loses their place:** sub-goals, or scrolling back to check the step. Past roughly 7-10 steps this usually happens. *Fix:* split by sub-goal, each with a heading.
11. **"Did it work?":** nothing to check after a state-changing step. *Fix:* one result line naming what the reader sees.
12. **No way out:** a plausible failure (no connection, wrong rights, file in use) has no recovery. *Fix:* "If X happens, do Y" after the step, or a link to Troubleshooting.
13. **Missing prerequisite** that stops the reader halfway (software, account, rights, files, time); trivial procedures need none. *Fix:* list before step 1.
14. **Page mixes purposes:** concepts, full option lists, troubleshooting and tasks together (a quick start with settings or fixes in it); the reader wades through the rest for the steps. *Fix:* steps stay, the rest moves to its own page, linked.
15. **Cannot find it:** headings name features, not goals or symptoms; no start page routes readers; the answer sits in an unrelated page. *Fix:* rename headings to the reader's words, add routes from the start page.
16. **Information only in an image:** values, shortcuts or settings only in a screenshot, unsearchable, uncopyable, unreadable by a screen reader. *Fix:* add text or a table.
17. **Lifecycle gap:** no install, upgrade, uninstall, troubleshooting or version info where the product needs it. *Fix:* add the page, or report the absence.
18. **Reference of things nobody looks up:** a table of items one task uses, or internal names the user never meets. *Find:* for each reference page, ask "when does a reader open this?". *Fix:* move each item into the task that uses it; delete it if none does.
19. **Area without a way in:** several pages of one area and no index, or several ways to do the same thing with nothing to choose between them. *Fix:* an index with a line per page, and a "Which one?" table when there is a choice.

## Level 3: Hard to read

The reader gets there, slower or less sure than needed.

20. **One thing, several names** ("stage", "step", "action" for one concept). *Fix:* pick one, put it in the glossary, replace the rest.
21. **Mixed form of address** within or across pages. *Fix:* use the one the project uses most.
22. **Sentence read twice:** several ideas, nested clauses, an aside interrupting the instruction. Steps in the manuals studied average 8-12 words and rarely pass 25, so a step over 25 is where to look; but a long clear sentence is fine and a short ambiguous one is not. *Fix:* one idea per sentence; move asides out.
23. **Filler:** reassurance, marketing, "simply", "easily", obvious statements, in any language. *Fix:* delete; if nothing remains, it had nothing to say.
24. **Unexplained jargon:** internal names, acronyms or technical terms the user never sees in the product. *Fix:* the user's word, or define at first use.
25. **Warnings everywhere:** so many that readers stop reading them, or a harmless tip styled as danger. *Fix:* warnings for real consequences only; the rest plain text or deleted.
26. **Same content repeated** on several pages; when one copy changes the others go wrong. *Fix:* one place, linked or included.
27. **Useless alt text** ("Step 1", "image") or in another language. *Fix:* describe what the image shows, in the page language.
