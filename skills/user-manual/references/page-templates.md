# Page templates: user manual

Skeletons, not forms. Drop a section with no content; never fill it with filler. Keep the order. The shapes repeat across the user docs of OpenCloud, GitBook, Claude Code, Claude Platform, ChatGPT and Perplexity; none of them is specific to one product.

## Start here

```
# <Product>
One sentence: what it does and for whom.

## Before you begin        (only what is not obvious)

## What do you want to do?
| You want to | Go to |
| --- | --- |
| Try it for the first time | Quick start |
| <A goal> | <Its area> |
| Upgrade | Upgrade |
| Fix a problem | Troubleshooting |
```

Under 150 words. Rows are the reader's goals in their words, one per line. A product used on several surfaces (terminal, desktop, web, mobile) opens with a "Where do you use it?" table first.

## Quick start

```
# Quick start
By the end you will <result>. About <time>.

## Before you begin        (three bullets at most)
## Steps                   (numbered, happy path only)
## Result                  (what you should see)
## Next steps              (three links at most)
```

- The first sentence promises the result. A one-line note under "Before you begin" sends other readers elsewhere ("Never used a terminal: start with the terminal guide").
- Variants (OS, surface, language) are declared before step 1, one labelled block with its own numbered list each; the default is marked "(Recommended)".
- After a command, one line with the expected output ("It prints a version number").
- No settings, theory, troubleshooting or branches. A failing install is one link, in the step.

## Section index

One per area of the product.

```
# <Area>
One or two sentences: what this area is for.

## In this section
- [<Page>](page.md): what you achieve there

## Which one?              (only when the area has several ways to do the same thing)
| You need | Use | <What differs between the ways> |
| --- | --- | --- |
```

The first column is what the reader needs; the other columns are only what differs between the options (who can, limits, cost). A column equal for all options is left out.

## Concepts

```
# Concepts
One sentence: what you need to know before you start.

## <Group>
**<Term>**: what it is for, in two or three sentences, in the user's words.
```

The few terms the reader must understand before the tasks, grouped and in the order they meet them, each linking the page that uses it. The glossary lists every term in one line; concepts explains only these.

## Task page

```
# <Verb> <object>          e.g. "Create a flow"
One sentence: what you achieve and who needs it.

## Before you begin
- Requirements, each linking how to meet it

## Steps
1. Imperative, one action.
   Result line (unnumbered) when something observable happens.
2. ...

## If it does not work
- Symptom → cheapest fix → link to Troubleshooting
```

- An action and its undo are two sections of one page ("Create a share", "Remove a share").
- Over 7 steps: split into sub-procedures with headings.
- Links to related pages go inside the text where they apply; a "Next steps" list only when a real next task follows.
- A concept that needs explaining gets its own short page, linked, not embedded.

## Install / upgrade / uninstall

One page each, the task skeleton plus:

- **Install:** supported platforms and versions. One bold-labelled block per platform, the recommended one first, each with its commands. A check at the end: "Run `x --version`; it prints …". One link to the install troubleshooting.
- **Upgrade:** what is kept, what changes, how to back up first, how to roll back.
- **Uninstall:** what is removed, what stays (data, config) and how to remove it.

## Reference

Tables, alphabetical or in screen order:

```
| Setting | What it does | Values | Default |
```

Also roles and permissions, shortcuts, limits (sizes, counts, rates), file formats, messages, and for a CLI its commands, options and exit codes, as one table each. No procedures: link the task that uses each item. An item only one task uses sits in that task.

## Troubleshooting

Headings are symptoms in the user's words ("The robot does not start"), not causes.

```
# Troubleshooting
| Symptom | Go to |          (when there are more than about 8)
| --- | --- |

## <Theme>                  (when it is long: install, sign-in, performance)
### <Symptom>
Cause (one line, if the user can recognise it).
1. Cheapest fix first.
2. Next fix.
3. Drastic fix: say what is lost ("deletes local drafts").

## Get more help
What to run, what to send, where.
```

A fix that exposes data (a log, a dump, a key) carries a warning before the step.

## FAQ

Headings are the questions as users ask them, grouped by theme (billing, limits, errors, privacy). Each answer is one to three sentences and ends with what to do or a link. Only questions that really recur; the rest belongs in a task page.

## Glossary

```
**Term**: one-sentence definition in plain words. Not: synonyms, internals.
```

Alphabetical. List the banned variants once ("not: step, stage") so authors and reviewers can search for them.

## Security and legal

A separate page, never mixed into steps: data handling, permissions the software needs, what is stored and where, ordered by severity. Contact, licence and regulatory text last.
