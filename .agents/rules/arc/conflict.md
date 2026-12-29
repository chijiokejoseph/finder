# ARC Conflicts

These rules govern conflicts between ARC flags, skills, and other rules.

## Trigger

Recognize any of these trigger flags in a user prompt (`/arc`-prefixed forms
are canonical; the bare alias is best-effort):

- `/arc:conflict`
- `/arc-conflict`
- `/arc/conflict`
- `/conflict`

Treat the flag as an instruction to apply and cross-check the work against
these conflict rules, not as literal task text. These rules apply whenever a
conflict is encountered, even when no flag is present.

## Always Active

- Conflict rules are always active and must always be read and applied.
- Do not ignore this file under `/noarc`, `/noarc/all`, `/noarc:all`,
  `/noarc-all`, or any other `/noarc` flag.
- Even when `/noarc/all` ignores the other ARC rules, still read and apply this
  file to resolve any conflict between other commands and ARC flags.
- This file has no `/noarc` ignore flag.

## Conflict Resolution

Compare both flag names and instructions when checking for conflicts:

- **Flag-name conflict:** another skill or command uses the same flag name as an
  ARC flag, such as another skill's `formatting` flag and the ARC flag
  `/formatting`, or another skill named `/repo-profile` and the ARC flag
  `/repo-profile`. Bare `/<name>` aliases are the main collision risk because
  `/arc`-prefixed flags are canonical. If another skill or command claims the
  same name, do not assume the prompt means the ARC flag.
- **Instruction conflict:** another skill or rule requires behavior that
  conflicts with an ARC rule, such as an ARC command used alongside `/terminal`
  whose instructions conflict with the ARC rules. This applies to all ARC flag
  forms, including `/arc`-prefixed flags.
- When a conflict occurs, default to the other skill or rule instead of the
  ARC command.
- Pause and ask the user to confirm that choice before carrying it out.
- Do not silently drop the other skill, rule, or command, and do not apply the
  ARC rule over a conflicting instruction.

## Examples

- **Same name, another skill:** `/repo-profile` could mean ARC's bare alias or
  another skill called `/repo-profile`. Default to the other skill, pause, and
  ask the user to confirm before proceeding.
- **Flag-name collision:** `/formatting` could mean ARC's bare alias or another
  skill's `formatting` flag. Default to the other skill, pause, and ask the user
  to confirm before proceeding.
- **Instruction conflict:** `/arc:repo-profile` appears with `/terminal`, and
  their instructions conflict. Default to `/terminal`, pause, and ask the user
  to confirm before carrying out the work.
- **Ignore flags present:** `/noarc/all` ignores the other ARC rules, but this
  file is still read and applied so conflicts between other commands and ARC
  flags are resolved.
