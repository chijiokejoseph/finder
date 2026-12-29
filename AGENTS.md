# Agent Rules

Follow these rules for every task.

## Planning and Approval

- Follow `.agents/rules/arc/plan.md` for every task.

## First-Run Project Discovery

- On the first agent run in a repository, defined as when no confirmed repo
  profile exists at `.agents/artifacts/repo-profile.md`, inspect the repository
  before starting the requested task.
- Automatically ascertain and record:
  - **Project structure:** key directories, source roots, configuration files,
    and entry points.
  - **Main objective:** the project's purpose and current status.
  - **Languages:** primary languages, versions, and toolchains.
  - **Frameworks:** framework names, versions, roles, and configuration paths.
  - **Package managers:** one per ecosystem, including install, sync, and add
    commands and lockfile paths.
  - **Typing tools:** type checkers per language, with commands and
    configuration paths.
  - **Linting tools:** linters per language, with commands and configuration
    paths.
  - **Formatting tools:** formatters per language, with check and write
    commands and configuration paths.
  - **Testing, build, and task runners:** commands and configuration paths.
  - **Other relevant tools:** CI, containers, migrations, code generation,
    pre-commit, docs tooling, MCP setup, and similar tooling.
  - **Post-verification commands:** format check, lint, type check, tests, and
    any other project checks.
- Mark any item that cannot be determined as `Not detected`; do not guess.
- Present a concise initial confirmation prompt summarizing the inferred
  profile. Ask the user to either confirm it or correct any inaccurate detail,
  especially any project structure, tool, or command the agent identified
  incorrectly.
- Do not begin the requested task until the user confirms or corrects the
  profile.
- After confirmation, write the finalized profile to
  `.agents/artifacts/repo-profile.md` so subsequent runs reuse it without
  asking again.
- If the project's tooling or structure changes later, update the profile only
  after confirming the change with the user. Updates requested through an ARC
  repo-profile command still follow the field-level confirmation rules in
  `.agents/rules/arc/repo-profile.md`.

## Agent Run Commands (ARC)

- ARC means "Agent Run Command".
- Use `.agents/rules/arc/arc.md` as the index for rule files, loading
  requirements, trigger flags, `/noarc` ignore flags, and conflict handling
  (`conflict.md`). Do not rely on this file for a summary of ARC rules.
- Load the ARC files required by `arc.md`'s Loading section and table, unless
  an explicit `/noarc` flag ignores them. `.agents/rules/arc/conflict.md` is
  always active and must always be read and applied, even when `/noarc` flags
  ignore other ARC rules. It resolves conflicts by comparing both flag names and
  instructions.
- Verify that every required ARC file for the task is in context by comparing
  the files you loaded with the `Load` column and table in `arc.md`. If any
  required file is missing, read it before proceeding; do not continue until
  the check passes. State the result of this check in the final response.
- Apply the loaded ARC rules, except rule files ignored by explicit `/noarc`
  instructions in the user prompt.

## Rule Applicability and Tool Fallbacks

- Rules in `AGENTS.md` apply to every file unless a section states a narrower
  scope.
- Rules in `.agents/rules/` may include language- or file-specific sections.
  Check each section's `Applies to:` condition before applying it.
- Apply general rules to all edits, and apply a language-specific rule only when
  editing files or embedded content that match its stated scope.
- When a rule requires a tool, select it in this order:
  1. The tool and command recorded in `.agents/artifacts/repo-profile.md`.
  2. A compatible tool installed in the project environment.
  3. Manual verification using the rule's fallback instructions.
- If a language-specific section gives more specific fallback instructions,
  follow those instructions.
- When falling back to another tool or manual verification, report which tool
  was used or that no tool was available. Never claim a tool ran when it was
  unavailable.

## Post-Task Verification

- Verify edited files using the post-verification commands recorded in the
  project profile and any applicable language-specific rules in
  `.agents/rules/`.
- Apply the tool fallback order in **Rule Applicability and Tool Fallbacks**
  when a required tool is unavailable.
- If no relevant tooling is configured, perform an appropriate manual review
  and report which checks could not be run.
- Ensure edited files remain valid and follow the formatting conventions of
  their format.

## Time Estimation and Timer

- Follow `.agents/rules/arc/timer.md` for every response.

## Project Overview

- This project contains the project's source code, configuration, and
  documentation as it develops toward its stated goals.
- The project's main objective, stack, and tooling are defined in the confirmed
  repo profile at `.agents/artifacts/repo-profile.md`; successfully installed
  skills are recorded in `.agents/artifacts/repo-skills.md`.
- Use the project's existing tooling and conventions rather than introducing
  new languages, frameworks, or dependencies without approval.

## Setup and Commands

- Use the package manager and commands recorded in the project profile.
- Do not assume tools or commands that are not defined by the project or
  recorded in the profile.
- If the profile is missing, outdated, or conflicts with the repository,
  re-confirm it with the user before proceeding.

## Code Style and Conventions

- Follow the project's configured formatting, linting, and type-checking tools
  as recorded in the project profile and any language-specific rules in
  `.agents/rules/` applicable to the edited files.
- Apply language-specific conventions only within their declared `Applies to:`
  scope, using the fallback order when a tool is unavailable.
- Add type annotations where the language and project conventions support them.
- Keep code, data, and generated outputs reproducible, focused, and free of
  stale artifacts or secrets.
- Prefer existing project libraries and patterns over adding new dependencies
  or abstractions.
- Write comments only where they clarify non-obvious intent or constraints.

## Boundaries

- Ask the user before adding, removing, or upgrading dependencies or changing
  dependency manifests.
- Ask before deleting or renaming existing files or making broad refactors.
- Never commit secrets, API keys, tokens, credentials, or environment files.
- Do not edit dependency lockfiles directly, or edit generated, cached, or
  environment directories.
- Keep changes scoped to the requested task; do not make unrelated edits.
- Do not create commits, push, rewrite history, or open pull requests unless
  the user explicitly asks.

## Definition of Done

- The approved plan (or `NO PLAN` request) has been satisfied.
- All edited files pass the applicable post-verification commands recorded in
  the project profile and language-specific rules, or manual verification is
  documented where tooling was unavailable.
- Edited documentation and configuration files are valid and correctly
  formatted.
- The internal timer is cancelled before reporting completion.
- Report which checks were run and their results, including tool fallbacks and
  any checks that could not be run.

## Commit and Pull Request Guidelines

- Only commit when the user explicitly requests it.
- Use concise, imperative commit messages (for example, "Add dataset loader").
- Keep each commit focused on one logical change.
- Before committing, run the relevant verification checks.
- Never force-push or rewrite shared history.
