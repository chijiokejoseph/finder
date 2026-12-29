# ARC Rules Index

This file lists the rules in `.agents/rules/arc/`, their trigger flags, ignore
flags, and when to load them.

## Trigger

Recognize any of these trigger flags in a user prompt (`/arc`-prefixed forms
are canonical; `/all` is a best-effort alias):

- `/arc`
- `/arc:all`
- `/arc/all`
- `/arc-all`
- `/all`

Treat the flag as an instruction to load this index and every non-ignored
Markdown file in `.agents/rules/arc/`, not as literal task text. Any remaining
text in the prompt is the task those rules apply to. When any of these flags
are used, apply the loaded rules to the accompanying task and cross-check the
work against them. If the prompt also includes a `/noarc` flag, follow the
Ignore Flags section, skip the ignored rule files, and always read and apply
`conflict.md`.

## Flag Syntax

- Canonical trigger flags have the `/arc` prefix: `/arc:<name>`,
  `/arc-<name>`, and `/arc/<name>` are equivalent.
- Bare `/<name>` trigger aliases are best-effort convenience forms; prefer the
  `/arc`-prefixed forms. A bare alias that collides with another skill or
  command follows `conflict.md`.
- Ignore flags always require the `/noarc` prefix. A bare file stem such as
  `/plan` never disables a rule.
- Canonical ignore flags are `/noarc/<name>` and `/noarc/all`. The separator
  variants `/noarc:<name>`, `/noarc-<name>`, `/noarc:all`, and `/noarc-all` are
  also accepted.

## Loading

- Always load `arc.md`, `plan.md`, `timer.md`, and `conflict.md` unless an
  explicit `/noarc` flag ignores that file. Never ignore `conflict.md`.
- Load `formatting.md` before editing code, notebook files, or code blocks.
- Load `repo-profile.md`, `repo-skills.md`, `search-skills.md`, and
  `repo-readme.md` when their trigger flag appears or the task directly matches
  their workflow.
- Load `readme.md` when adding or changing ARC rules.
- If a `/noarc` flag ignores a rule, do not load or apply that rule for the
  current task, except `conflict.md`, which is always loaded and applied.
- If `/noarc/all` or an equivalent whole-folder flag is present, ignore all ARC
  rules except `conflict.md`; `conflict.md` is the only required ARC file for
  the loading check.
- Compare the files loaded with the `Load` column in the table below. Read any
  required file that is missing before proceeding.

## Ignore Flags

Whole-folder ignore flags:

- `/noarc`
- `/noarc/all`
- `/noarc:all`
- `/noarc-all`

Individual rule ignore flags:

- `/noarc/<name>` (canonical)
- `/noarc:<name>`
- `/noarc-<name>`

Use the file stem as `<name>` for the corresponding rule file in the table
below. Whole-folder ignore flags ignore all rules in `.agents/rules/arc/` for
the current task, except `conflict.md`, which is always read and applied.
`conflict.md` has no ignore flags and must still be parsed even under
`/noarc/all` so conflicts between other commands and ARC flags are resolved.

Flags for this index file:

- `/noarc/arc` (canonical)
- `/noarc:arc`
- `/noarc-arc`

These ignore this file's all-rules index instructions for the current task.

Ignore flags require the `/noarc` prefix. Bare or differently prefixed flags
must not disable ARC rules. Explicit `/noarc` instructions from the user take
precedence over the ARC rules they name for the current task, except
`conflict.md`, which remains always active.

## Rule Files and Flags

| File | Load | Trigger flags | Ignore flags |
| --- | --- | --- | --- |
| `arc.md` | Always | `/arc`, `/arc:all`, `/arc/all`, `/arc-all`, `/all` | `/noarc/arc` |
| `conflict.md` | Always | `/arc:conflict`, `/arc-conflict`, `/arc/conflict`, `/conflict` | None (always active) |
| `formatting.md` | Code edits | `/arc:formatting`, `/arc-formatting`, `/arc/formatting`, `/formatting` | `/noarc/formatting` |
| `plan.md` | Always | `/arc:plan`, `/arc-plan`, `/arc/plan`, `/plan` | `/noarc/plan` |
| `readme.md` | Editing ARC rules | No flag; meta-rules for adding ARC rules | None |
| `repo-profile.md` | On trigger/topic | `/arc:repo-profile`, `/arc-repo-profile`, `/arc/repo-profile`, `/repo-profile` | `/noarc/repo-profile` |
| `repo-readme.md` | On trigger/topic | `/arc:repo-readme`, `/arc-repo-readme`, `/arc/repo-readme`, `/repo-readme` | `/noarc/repo-readme` |
| `repo-skills.md` | On trigger/topic | `/arc:repo-skills`, `/arc-repo-skills`, `/arc/repo-skills`, `/repo-skills` | `/noarc/repo-skills` |
| `search-skills.md` | On trigger/topic | `/arc:search-skills`, `/arc-search-skills`, `/arc/search-skills`, `/search-skills` | `/noarc/search-skills` |
| `timer.md` | Always | `/arc:timer`, `/arc-timer`, `/arc/timer`, `/timer` | `/noarc/timer` |

## Conflict Handling

If an ARC flag appears to conflict with a skill or another rule, follow
`conflict.md`. It compares both flag names and instructions and is always
active, even when other ARC rules are ignored.

## Validation

Run `bash .agents/scripts/validate-arc.sh` after changing ARC rule files.
