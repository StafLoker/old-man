# README skeletons

Use the title block that fits. Replace everything in `<…>`; delete a line with nothing to put in it.

## Title block with logo, links and badges

```html
<div align="center">
   <img width="150" height="150" src="<logo.png>" alt="Logo">
   <h1><b><Name></b></h1>
   <p><i>~ <one-line tagline> ~</i></p>
   <p align="center">
      <a href="<releases url>">Releases</a> ·
      <a href="<license url>">License</a>
   </p>
</div>

<div align="center">
   <a href="<url>"><img src="<badge url>" alt="<badge name>"/></a>
</div>
```

No logo file: drop the `<img>` line, keep the block. Links and badges only when the target exists (no release page, no Releases link). A library may skip the block and start with `# <Name>` (see Library).

## Description and screenshot

```html
<div align="center">
   <p><What it is, for whom, what it does.></p>
   <img src="<screenshot.png>" height="500" alt="Screenshot">
</div>
```

A constraint needing a second paragraph goes as plain text after the block: platform, interface language, "works offline", what it does not do.

## App or CLI

````markdown
# Features
- <capability or limit, concrete>

# Installation
<numbered steps or one fenced block; the result of the last step>

# Usage
<commands; options table; exit codes table>

# Development
Requirements: <tools and versions>.

```bash
make build   # <what it does>
make test    # <what it does>
make lint    # <what it does>
```

# Dependencies
| Dependency | Link | License | What it is for |
| --- | --- | --- | --- |

Versions: [`<manifest>`](<manifest>).

# License
<Name> — see [LICENSE](LICENSE).
````

## Library

```markdown
# <name>

<One sentence: what it does and on top of what.>

**Version:** <x.y.z>

## Features
- <capability>

## Dependencies
- **<lib>** (<constraint>)

## Integration
<How to add it to a project: copy, package manager, include line.>

## Quickstart
<The smallest example that does something visible, in the library's language.>

## Development
| Command | Description |
| --- | --- |
| `<make test>` | <what it does> |

## License
<One line.>
```

## Monorepo

```markdown
<One paragraph: what the parts are, how they talk and what they share.>

# Quick start
<The commands that bring all parts up, the first login or first result.>
```

Each part keeps its own README in the same shape; the root does not repeat them or list them as folders.

## Configuration, secrets

```markdown
# Configuration
Copy `<config.example.ini>` to `<config.ini>`. One key is required:

| Variable | Description |
| --- | --- |
| `<NAME>` | <meaning, how to generate it> |
```

Only the keys without which the project does not start; the rest is in the sample file. A secret table adds where to set it (repository settings, `.env`) and what breaks when it is missing.

## Tool an agent installs or runs

Use this install section instead of the one above when a coding agent uses the tool. Agent prompt first, manual steps after.

````markdown
# Installation

Copy this into your coding agent:

```text
Install <name> by running `<one install command>`. Show me the command for approval, then check the installation with `<name> --version`.
```

By hand, the same command and what you see at the end:

```bash
<one install command>
<name> --version   # <expected output>
```
````
