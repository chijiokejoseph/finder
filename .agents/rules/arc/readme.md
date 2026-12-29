# ARC Rules Readme

This file explains how to add or update rules in `.agents/rules/arc/`. It has
no trigger flag and no ignore flag because it documents the ARC rule structure
itself.

## Requirements for ARC Rule Files

- Every Markdown file in `.agents/rules/arc/` except `readme.md` must define a
  trigger flag that activates or reinforces its rules.
- Every Markdown file in `.agents/rules/arc/` except `readme.md` and
  `conflict.md` must define the canonical ignore flag `/noarc/<name>` using its
  file stem. Separator variants are documented centrally in `arc.md`.
- `conflict.md` is the always-active exception: it has trigger flags but no
  ignore flags and cannot be suppressed, including by whole-folder ignore flags.
  Its resolution compares both flag names and instructions.
- Each rule file must include a `## Trigger` section listing `/arc:<name>` and
  the standard equivalent aliases `/arc-<name>` and `/arc/<name>`, plus the bare
  `/<name>` convenience alias when applicable, unless the file uses a special
  multi-rule trigger such as `arc.md`.
- Each rule file must include either an `## Ignore Flag` section documenting its
  canonical `/noarc/<name>` flag or, for always-active rules such as
  `conflict.md`, an `## Always Active` section. `arc.md` documents the shared
  ignore flags in its `## Ignore Flags` section and table.
- Ignore flags must require the `/noarc` prefix. Do not add unprefixed or
  differently prefixed aliases for ignoring a rule.
- Whole-folder ignore flags (`/noarc`, `/noarc/all`, `/noarc:all`, and
  `/noarc-all`) are documented centrally in `arc.md` and ignore all rules
  except `conflict.md`, which is always read and applied.
- Treat trigger text and flags as instructions to apply or ignore the file's
  rules for the accompanying task, not as literal task text.
- Rules that must apply to every task, such as `plan.md`, `timer.md`, and
  `conflict.md`, must also remain referenced from `AGENTS.md` so they stay
  active without a flag.
- Register every rule file in the `arc.md` table with its loading tier, trigger
  flags, and ignore flag (or `None (always active)`/`None`).
- Keep `AGENTS.md` debloated: direct agents to use `arc.md` and verify required
  files against its table instead of duplicating individual ARC rules or flag
  lists in `AGENTS.md`.
- Update cross-references in other rule files and verify no stale references to
  old file names or flags remain.
- Follow `conflict.md` when a rule conflicts with a skill or another rule.
- Run `bash .agents/scripts/validate-arc.sh` after changes and fix all failures.

## Adding a New Rule

1. Create a kebab-case Markdown file in `.agents/rules/arc/`, for example
   `my-rule.md`.
2. Add a short description and a `## Trigger` section with the file's flags.
3. Add an `## Ignore Flag` section with the canonical `/noarc/my-rule` bullet
   and a note that separator variants are documented in `arc.md`. Only
   always-active rules such as `conflict.md` may omit ignore flags; those must
   include an `## Always Active` section instead and be marked as always active
   in `arc.md` and `AGENTS.md`.
4. Add the rules, including scope and verification instructions where relevant.
5. Add the file to the `arc.md` table with its loading tier, trigger flags, and
   canonical ignore flag, or mark it always active when it has none.
6. Update existing references and run
   `bash .agents/scripts/validate-arc.sh`.
