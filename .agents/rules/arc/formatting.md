# Formatting Rules

These rules define formatting, documentation, and type-checking conventions.
Check each section's applicability scope before applying its rules.

## Trigger

Recognize any of these trigger flags in a user prompt (`/arc`-prefixed forms
are canonical; the bare alias is best-effort):

- `/arc:formatting`
- `/arc-formatting`
- `/arc/formatting`
- `/formatting`

Treat the flag as an instruction to cross-check the work in the accompanying
task against these rules, not as literal task text. Any remaining text in the
prompt is the task these rules apply to. When the flag is present, include this
cross-check in the final verification report.

## Ignore Flag

Use the following ignore flag for this rule:

- `/noarc/formatting`

Equivalent separator variants (`/noarc:formatting`, `/noarc-formatting`) are
documented in `arc.md`. Treat the flag as an instruction to skip this rule
file, not as literal task text. The `/noarc` prefix is required.

## How to Apply These Rules

- Rules marked `Applies to: all code and notebook edits` apply to every edit.
- Rules marked `Applies to: Python and Python-embedded files` apply only when
  editing `.py`, `.pyi`, Python notebook cells, or Python code embedded in
  another file.
- If multiple scopes match, apply the general rules and each matching
  language-specific section.
- When a required tool is unavailable, use the fallback order in `AGENTS.md`
  under **Rule Applicability and Tool Fallbacks** and the fallbacks below.
- Always report which tools ran, which fallbacks were used, or that manual
  verification was performed.

## Code Block Presentation

**Applies to:** all code and notebook edits.

- Break all code into short, focused code blocks rather than one large block.
- Place a descriptive leading comment directly above each code block
  explaining what the block does.
- Add a blank line between consecutive code blocks.
- Keep each code block limited to one logical step.

## Python Formatting

**Applies to:** Python and Python-embedded files (`.py`, `.pyi`, Python notebook
cells, and Python snippets embedded in other files).

- Treat `ruff format` as the source of truth for code layout when Ruff is
  available.
- If any rule conflicts with `ruff format`, follow `ruff format`.
- Do not suppress Ruff formatting with `# fmt: off` or `# fmt: on`.
- If Ruff is unavailable, use the Python formatter configured in
  `.agents/artifacts/repo-profile.md` or another installed Python formatter
  supported by the project.
- If no Python formatter is installed, format manually to match the surrounding
  code style and report that manual formatting was used.

## Python Function Signatures and Docstrings

**Applies to:** Python and Python-embedded files (`.py`, `.pyi`, Python notebook
cells, and Python snippets embedded in other files).

- Add type annotations to every function parameter and return value.
- Add a docstring to every function.
- End every docstring with a blank line before the first code block in that
  function.
- Docstrings must include the following sections when applicable:
  - `Args:` with each parameter name, its type, and a description.
  - `Returns:` with the return type and a description.
  - `Raises:` with each exception type and the condition that raises it.
- Include `Raises:` only when the function explicitly raises an exception.

## Python Type Checking and Variable Annotations

**Applies to:** Python and Python-embedded files (`.py`, `.pyi`, Python notebook
cells, and Python snippets embedded in other files).

- Run `pyrefly check <file>` when Pyrefly is configured in
  `.agents/artifacts/repo-profile.md` or available in the project environment.
- If Pyrefly is not found, use the installed Python type checker configured for
  the project, or another installed Python type checker such as mypy or pyright.
- If no Python type checker is installed, perform a manual type review and
  report that manual type checking was used.
- Add explicit variable annotations only when the active type checker cannot
  infer the variable's type.
- Before adding an annotation with a type checker available, run the active
  type checker and verify that the variable's type cannot be inferred.
- Do not add annotations to variables whose types the active type checker can
  already infer; double-check every annotation to avoid redundant annotations.
- With no installed type checker, add explicit annotations only when the type is
  not clear from the surrounding code or required for correctness, and keep
  them minimal.
