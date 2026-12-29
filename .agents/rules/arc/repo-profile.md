# ARC Repo Profile

These rules govern the Agent Run Command (ARC) that re-inspects the repository
and updates `.agents/artifacts/repo-profile.md`.

## Trigger

Recognize any of these trigger flags in a user prompt (`/arc`-prefixed forms
are canonical; the bare alias is best-effort):

- `/arc:repo-profile`
- `/arc-repo-profile`
- `/arc/repo-profile`
- `/repo-profile`

Treat the flag as an instruction to run this workflow, not as literal task
text. When repo-profile and any skill ARC command appear in the same prompt,
run this workflow first.

## Ignore Flag

Use the following ignore flag for this rule:

- `/noarc/repo-profile`

Equivalent separator variants (`/noarc:repo-profile`,
`/noarc-repo-profile`) are documented in `arc.md`. Treat the flag as an
instruction to skip this rule file, not as literal task text. The `/noarc`
prefix is required.

## Profile Fields

Inspect the repository for and record when confirmed:

- Project structure: key directories, source roots, configuration files, and
  entry points.
- Main objective: project purpose and current status.
- Languages: primary languages, versions, and toolchains.
- Frameworks: framework names, versions, roles, and config paths.
- Package managers: one per ecosystem, including install/sync/add commands and
  lockfile paths.
- Typing tools: per language, with commands and config paths.
- Linting tools: per language, with commands and config paths.
- Formatting tools: per language, with check/write commands and config paths.
- Testing, build, and task runners: commands and config paths.
- Other relevant tools: CI, containers, migrations, code generation,
  pre-commit, docs tooling, MCP setup, and similar tooling.
- Post-verification commands: format check, lint, type check, tests, and any
  other project checks.

Each profile value uses one of these states:

- `Confirmed` — explicitly confirmed by the user.
- `Not detected` — nothing was found in the repository.
- `Not required` — deliberately absent for this project.

## Workflow

1. Re-inspect the repository using manifests, lockfiles, configuration files,
   source roots, entry points, CI workflows, scripts, and installed tooling.
2. Compare findings with `.agents/artifacts/repo-profile.md` and prepare a
   numbered, field-level proposal containing only additions, updates, removals,
   and stale-command corrections. Include the evidence for each proposal.
3. Present the proposal and ask the user to confirm by item number,
   `confirm all`, or corrections that reference the affected items. Do not edit
   the profile yet.
4. Apply only items the user explicitly confirmed, including confirmed
   corrections. Treat vague replies such as "looks fine" or "continue" as
   unconfirmed unless they clearly approve the numbered proposal or state
   `confirm all`.
5. For every item not explicitly confirmed:
   - Preserve the existing profile text for that field unchanged.
   - Do not persist inferred or proposed values.
   - Treat missing profile information as `Not detected`.
   - Continue later work using existing confirmed values and the fallback order
     in `AGENTS.md`.
   - Do not add new profile rows for unconfirmed findings; an absent field is
     treated as `Not detected` at read time.
6. If the user gives no explicit confirmation, make no changes to
   `.agents/artifacts/repo-profile.md`.
7. Report which items were applied, skipped, or left unconfirmed.
8. After confirmed profile updates, apply `.agents/rules/arc/repo-readme.md`.
   Update the README Tech Stack and layout only from confirmed profile values.

## Boundaries

- Do not guess tools, commands, versions, or frameworks.
- Do not add, remove, or upgrade dependencies while running this workflow.
- Do not overwrite unrelated profile content or remove fields without explicit
  confirmation.
- Do not create commits unless the user explicitly requests one.
