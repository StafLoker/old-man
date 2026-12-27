---
description: Set up a repository with the base-repository kit, or bring an existing one up to date with it
argument-hint: [kit url or local path]
allowed-tools: Read, Glob, Grep, Write, Edit, Skill, AskUserQuestion, Bash(git status:*), Bash(git init:*), Bash(git remote:*), Bash(git ls-files:*), Bash(git log:*), Bash(curl:*), Bash(chmod:*), Bash(pre-commit:*), Bash(ls:*)
---

Bring the repository in the current directory up to the kit in `$ARGUMENTS`. Default kit: `https://raw.githubusercontent.com/StafLoker/base-repository/main`. A local path works too, and a fork's URL gives a company its own kit.

The kit lists its files in `manifest.yml` (columns: id, source, destination, kind, applies, audience, profiles). Running the command again on a repository that already has some of them is the update: it adds what the kit learned since, and leaves what exists.

## 1. Audit

Change nothing yet. Read the manifest, then detect:

- Git repository or not, the default branch, the remote and so the forge (`gitea` or `github`): a `github.com` remote or a `.github/` folder is `github`; a `.gitea/` folder is `gitea`; ask when the signs conflict, or for any other host, since a company runs either on its own domain. The kit has no files for another forge (GitLab, say): install the rest and say so.
- Languages, from the files that name them (`Cargo.toml`, `go.mod`, `pyproject.toml`, `package.json`, `build.gradle*`, `*.c`, ...), and whether there is a user interface.
- The language of the existing documents for people (README, comments in the docs): the default for what you write.
- The profile of the project: `solo` (mine, or made once for someone), `shared` (with a colleague), `company` or `open` (open source). A public remote with a license points to `open`; ask when it is not clear, since it decides most of the plan.
- Which manifest destinations exist. Skip a row whose `applies` does not fit (`gitea` on a GitHub repository, `ui` without a UI, a language the project does not use) or whose `profiles` leaves out the project's profile.

Report a table: id, destination, state (`missing`, `present`).

## 2. Plan and interview

List what you will create and what you will merge into existing files, and wait for a yes.

A technical plan from `project-init-plan` is an `INIT_PLAN.md` at the root of the repository (or a file the author names) with a `## Repository` section holding the profile, forge, product, commands and design answers: read it first and take its answers as given. The plan is temporary: do not copy it elsewhere, and leave it for the author to delete once it is implemented.

Then ask only what the repository and the request do not answer with strong evidence, at most three focused questions per round and two rounds, so the author never repeats what the code already says. Treat what you found in the repository as a hypothesis and confirm it.

- **Product** (when `PRODUCT.md` is new): who the primary user is and what they are doing; what the product makes possible that a neighbour could not truthfully copy; the constraints that must hold. A new `PRODUCT.md` needs at least one real answer first.
- **Setup:** the profile when you could not tell, the name and year for the license (`open` only: the others get no `LICENSE`, since a company or a client sets its own terms), whether users read release notes (it decides `WHATS_NEW.md`), the contact for security reports, the language of the documents for people when it is not clear, and the platform when it is ambiguous.
- Do not ask for colors, fonts or style here: `DESIGN.md` gets those from the code (step 4).

No way to ask (a headless run, or the question tool fails): infer from the repository and the request, mark every inferred fact in the file, and say so in your first reply, not the last.

## 3. Apply

For each row, fetch its `source` from the kit and write it to `destination`, creating the folders.

| State | Do |
| --- | --- |
| `missing` | Write it. A `.sh` file gets `chmod +x`. |
| `present`, kind `copy` | Leave it. If it differs from the kit, say so in the report. |
| `present`, kind `adapt` | Merge, never overwrite: add the lines or sections the kit has and the file lacks, and keep every line of the file. |

A repository without git: run `git init` after the plan is approved. Do not commit: the author reviews and commits.

## 4. Fill the templates

A file of kind `adapt` that you wrote or extended still holds `<...>` holes and template comments. Fill them from what the repository shows (README, build files, scripts, CI, code layout) and delete the comments.

- Do not invent. A commit format, a command or a path you did not find in the repository becomes `TODO(author): <what to confirm>`. A command goes in only if you found it in a Makefile, a script or a package file, because an agent will run it.
- Documents with audience `people` are written in the language of the project's documents; `agents` and `both` in English. Translate the issue and pull request templates the same way.
- `AGENTS.md` follows its own comment: only what an agent cannot learn from the code, near 100 lines.
- `DESIGN.md` follows the DESIGN.md spec named in its comment. With UI code, take the tokens from it (CSS variables, the Tailwind or theme file, the component library) and ask the author only for what code cannot say: the character of the design and what it rejects. Without UI code, write a seed with the decided parts and `[to be resolved during implementation]` for the rest. Do not invent a token or a component that the code does not have.
- `Makefile`: a project that has one keeps its targets and gains the missing standard names (`lint`, `format`, `format-check`, `test`), each calling the command its CI and `AGENTS.md` already use. A project with two languages gets one target per name that runs both. Do not rename a target the project has.
- `release.yaml` is for every profile. Fill its publish step with what the project ships (packages, images, binaries, a store); a project that ships only source keeps just the release page with the notes.
- Workflows: set the branches (`main` in the template) to the ones the project really uses, from `CONTRIBUTING.md`, the existing `ci.yaml` or `git branch -r`. `security.yaml` is the same for every profile: the weekly run opens a pull request that updates the vulnerable dependencies. Only an ecosystem with no command that bumps one (Gradle) is the exception: delete the `update` job and drop the `if:` of `audit`, so the weekly run reports and fails instead of failing on an unfilled step.
- CI and security steps are not in the kit: write them from the project's toolchain. In `ci.yaml`, set the language up and run the same commands as the Makefile, the pre-commit hooks and `AGENTS.md`. In `security.yaml`, fill the `Update` step with the command that raises a vulnerable dependency to a fixed version (for example `pnpm update`, `uv lock --upgrade`, `cargo update`, `go get -u ./... && go mod tidy`) and `Check the update` with the checks of `ci.yaml`.
- The security workflow (`security.yaml`) holds the sentence that `scripts/security-report.py` adds to `WHATS_NEW.md` after a security update. Translate it to the language of `WHATS_NEW.md` and write it in the voice of that file's entries, as `skills/ui-ux/references/interface-text.md` says: one sentence about the benefit, with no names of libraries or advisories. A product with no voice yet gets the C-style sentence (in Russian: «Улучшили безопасность и стабильность приложения: работать с ним стало надёжнее и безопаснее»); one whose entries are Y-style keeps that voice and still says that security and stability improved. Without a `WHATS_NEW.md`, leave it: the script skips the file.
- `scripts/security-report.py` writes the pull request tables without an Ecosystem column. In a monorepo with more than one ecosystem (for example npm and PyPI), add that column after Dependency in both tables, using `r.ecosystem`: the same name can be two packages. A project with one ecosystem keeps it as it is.
- `.pre-commit-config.yaml`: turn its `local` example into the hooks of the project, using the commands of `AGENTS.md`.
- No `README.md`: use the `readme` skill (`skills/readme/SKILL.md`) and write it with that skill. Technical docs and the user manual are the `tech-docs` and `user-manual` skills; mention them in the report, do not write them here.
- Skills of `old-man` installed: the Conventions section of `AGENTS.md` links `skills/old-man/SKILL.md` instead of copying its rules.

## 5. Check

- `pre-commit` installed: run `pre-commit run --all-files` on a clean working tree and report the result. Ask before `pre-commit install`, since it changes the clone's git hooks.
- The hooks that fix files (whitespace, end of file) can rewrite many files of an old repository, often data or vendored assets. List what they rewrote and restore it with `git checkout`; then add an `exclude:` for those paths to the config instead. Do not fix other files the hooks flag (a private-key hit on a script that only prints a header is the author's to judge); list them.
- Workflows cannot run here: say so.

## 6. Report

Created, merged, left as they were, and every `TODO(author)` (search the repository for the marker). Say what you did not run. Finish with the commit the author can make, as one `chore:` line.
