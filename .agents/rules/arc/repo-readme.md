# README Rules

These rules govern project README files.

## Trigger

Recognize any of these trigger flags in a user prompt (`/arc`-prefixed forms
are canonical; the bare alias is best-effort):

- `/arc:repo-readme`
- `/arc-repo-readme`
- `/arc/repo-readme`
- `/repo-readme`

Treat the flag as an instruction to follow these rules for the accompanying
task, not as literal task text. Any remaining text in the prompt is the task
these rules apply to. For example, `/arc-repo-readme generate a readme for this
repo` means to follow `.agents/rules/arc/repo-readme.md` when generating a
README for this repository. When the flag is present, cross-check the resulting
README against these rules before finishing.

## Ignore Flag

Use the following ignore flag for this rule:

- `/noarc/repo-readme`

Equivalent separator variants (`/noarc:repo-readme`, `/noarc-repo-readme`) are
documented in `arc.md`. Treat the flag as an instruction to skip this rule
file, not as literal task text. The `/noarc` prefix is required.

## Scope

**Applies to:** project README files (for example, `README.md`) when creating
or updating them, or when the project structure or tech stack changes.

## Required Content

- Include a concise project overview explaining what the project is, its
  purpose, and its current status.
- Include a **Project Structure** or **Layout** section with a concise directory
  tree of the actual repository. Show relevant directories and files, and omit
  generated, cached, or otherwise irrelevant files.
- Include a **Tech Stack** section listing languages, frameworks, libraries,
  and configured tooling based on existing project files or the confirmed
  project profile.
- Do not invent or imply tooling that is not configured. When tooling is
  intentionally absent, state that clearly.
- Keep setup and usage instructions consistent with the repository's actual
  configuration.

## Visual Presentation

- Use emojis and images strategically to improve the README's UI,
  scannability, and visual hierarchy.
- Avoid excessive use of emojis or images that would clutter the README or
  distract from its content.
- Keep emoji choices relevant and consistent. Do not rely on emojis to convey
  essential meaning, and avoid emojis in commands, paths, identifiers, and code
  blocks.
- Images may be used to illustrate the project or improve the UI; provide
  descriptive alt text for every image.

## Verification

- Review the README after editing to confirm its structure, links, commands,
  project layout, and tech stack match the repository.
- Manually verify README files using the markdownlint VS Code extension
  conventions described in `.agents/artifacts/repo-profile.md`.
