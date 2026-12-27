---
name: user-manual
description: >
  Writes, reviews, fixes and updates documentation for the end users of a
  software product (an app, a CLI or a service with a console): user manual,
  quick start, how-to pages, concepts, troubleshooting, FAQ, install, upgrade
  and uninstall ("user docs", "user manual", "quick start guide").
  Use it when asked to write or update user docs, and after code changes that
  alter what users see. Software only; developer and operator docs are
  tech-docs, the README is readme.
---

# User Manual

Write, fix and update documentation for people who want to **use** a product, not understand it.

The reader is busy doing, not reading. A manual is the shortest path from "I want X" to "X is done", plus a way out when it fails. Everything else is optional and must not be in the way.

## Step 0: Establish context (always first)

From the repo and existing docs, before asking anything:

- **Product shape:** GUI app, web app, mobile app, CLI, service with a console. It decides whether steps are clicks, taps or commands.
- **Reader:** who they are, what they know, what they want done. Two readers (operator and admin) are two doc sections, not one blend.
- **Language and address form:** copy the existing docs; if none, ask once. One form of address everywhere.
- **Project conventions:** glossary, terminology notes, component syntax (image components, admonitions), `memory/` or the agent instruction files (`CLAUDE.md`, `AGENTS.md`, rule files). They override this skill on syntax and vocabulary.
- **What you can see:** a UI cannot be seen from code. A wrong label sends the reader to a screen that does not exist, so take labels, menus and defaults from the source strings, the running app or screenshots. Mark anything unconfirmed with `TODO(author): <what to confirm>` in the draft, so a search for `TODO` finds it, and list it in the report.

Pick the mode: **Write** (nothing exists), **Fix** (docs exist, quality issues), **Update** (docs exist, the product changed). Say which.

## Mode: Write

1. **List user goals**, not features: "Create a flow", "Restore a backup", not "The Flow menu". Each goal is one task page.
2. **Group the goals by area of the product or stage of the work** (create, share, publish), in the user's words. The manual is organised like this, not by type of page: there is no "Tasks" section and no "Reference" section holding every area.
3. **Lay out the set** in this order, skipping what the product does not need:
   1. *Start here:* what it is, who it is for, a table "you want to → go to".
   2. *Quick start:* happy path only, first success in minutes.
   3. *Install / upgrade / uninstall / versions.*
   4. *Concepts:* one page with the few terms the user must understand first, in the order they meet them. Only when the reader must understand them before the tasks.
   5. *One section per area:* an index page, then one page per goal. Where the area has reference tables, they sit in it.
   6. *Troubleshooting* and *FAQ.*
   7. *Glossary.*
   8. *Security, legal, support contact,* kept apart from the steps.
4. **Write each page** from `references/page-templates.md`.
5. **Check** against `references/checks.md` and fix the level 1 findings. Follow the quick start and the install on a clean setup when you can.
6. **Report** what you wrote, every `TODO(author)`, and what you did not run or confirm.

## Mode: Fix

1. Run `references/checks.md` on every page. Report findings first, grouped by level, each with what the reader suffers.
2. Fix: split pages that mix purposes, turn prose procedures into numbered steps, add missing prerequisites, results and recovery, unify terms, cut filler.
3. Keep the facts as they are: the author knows them and you may not. Where a fix needs information you lack (where a download comes from, what an option does), leave `TODO(author): …` and list it.
4. Keep the existing terminology, tone and component syntax. Report contradictions between pages even when you cannot tell which side is right.

## Mode: Update

1. Take the change set the docs must catch up with: the ref or branch the user gives, else the latest tag to `HEAD` (`git log`, `git diff --stat`). Run it once per finished change or release, not per commit: most commits change nothing the user sees.
2. Turn code changes into **user-visible** changes (a new option, a renamed label, a removed feature, a changed default, a new requirement). Pure internals change no page.
3. Find affected pages by searching the docs for the old labels, names and settings; edit only those.
4. Add pages for new goals; delete or redirect pages for removed ones.
5. Update version statements.
6. Report: pages changed, added or removed, user-visible changes with no page yet, every `TODO(author)`.

## Rules for every mode

### Procedures
- Numbered list, one action per step, imperative verb first ("Click **Start**."), short. A step with its own code block and result may be a heading ("Step 2: Sign in") instead of a list item, as in CLI quick starts.
- Split into sub-procedures by sub-goal, each with a heading, when the reader could lose their place.
- Before step 1: what the reader needs (software, rights, files, time) when not obvious, and which branch applies ("Already signed in? Skip to step 4.").
- After a step that changes something, one unnumbered result line naming something observable: "The status shows **Connected**." "The list shows 3 rows."
- Name UI elements exactly as on screen, in **bold**, spelled as the screen spells them, so the reader can find them. A menu path uses arrows: **Settings** → **Members**. Text the reader types, and names of options and variables, go in `code`.
- Branches ("if A… if B…") become separate short procedures or a table, not one paragraph.
- Where failure is plausible, say what it looks like, quoting the error text exactly as the reader sees it, and the cheapest fix: "If nothing happens, check your network connection. If it still fails, see *Troubleshooting*."
- Variants (OS, surface, language) are labelled blocks declared before step 1, each with its own numbered list, the recommended one first. Mixed in one list, the reader follows the wrong branch.

### Warnings
Three tiers by consequence, used rarely:
- **Danger / Warning:** data loss, security exposure, irreversible action. Says what happens and how to avoid it.
- **Caution:** may damage or break the task.
- **Note / Tip:** helpful, harmless.

Use the project's callout syntax. A prohibition carries its reason ("Do not X; it deletes Y."). A warning sits right before the step it affects, and holds no steps or commands, which the reader would skip. A step that handles a key, token or log says not to print or share it.

### Language
- Present tense, active voice, you-form, one form of address. The opening of a quick start may promise the result in the future ("By the end you will…").
- One idea per sentence; split one the reader must read twice.
- **One term per concept:** pick it, put it in the glossary, use it everywhere (UI labels and other doc sets included). No synonyms for variety.
- Define a term at first use or link the glossary. No jargon, internal names or acronyms the user never sees.
- No reassurance or marketing ("easy", "powerful", "don't worry"): every sentence carries an action or a fact.
- Units with a space and one notation ("15 s", "Ctrl+S").
- Say what to do, not what the product "allows" or "lets you".

### What a reference holds
Only what the reader looks up to decide or to act in the product: settings, roles and permissions, shortcuts, limits, formats, messages, and for a CLI its commands, options and exit codes. An item that only one task uses sits in that task; a table is for items many tasks or readers look up. Internals the user never meets are not documented (field names, debug output). A reference never holds steps; it links the task that uses each item.

### Structure and navigation
- One page, one purpose. A page mixing concepts, reference and steps is split: steps stay, the rest is linked.
- Every page opens with one sentence: what you will achieve, and who needs it.
- Headings are the reader's goals or symptoms, not feature names.
- Each area has an index page: one or two sentences, then a line per page. When the area offers several ways to do the same thing, the index has a "Which one?" table so the reader chooses before opening a page.
- Related links of a short task go inside the text where they apply; a "Related" list is for pages with real next steps.
- Link to the exact section; no "see above".
- Say each fact once; repeated notes live in one shared place, included or linked.

### Images
- An image supports the text, never replaces it: values and settings also exist as text. A CLI needs none.
- One image per step group, cropped, callouts numbered in step order, no version numbers or personal data (screenshots go stale).
- Alt text describes what the image shows, in the page language.

### Cover the long tail
For each task ask: what is needed first, what if it fails, how is it undone, what does it cost (time, data, licence)? A missing answer becomes a section or a `TODO(author)`.

## References

- `references/page-templates.md`: skeletons for start-here, quick start, section index, concepts, task, install/upgrade/uninstall, reference, troubleshooting, FAQ, glossary. Read when writing or restructuring a page.
- `references/checks.md`: checks by severity (wrong or harmful, cannot finish, hard to read). Read in Fix mode and before finalising any mode.

## Done when

No level 1 finding is open, every unknown is a `TODO(author)`, and the report says what was not run.
