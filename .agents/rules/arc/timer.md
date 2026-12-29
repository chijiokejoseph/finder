# ARC Timer

These rules govern time estimates, command timeouts, and timer reporting for
every task.

## Trigger

Recognize any of these trigger flags in a user prompt (`/arc`-prefixed forms
are canonical; the bare alias is best-effort):

- `/arc:timer`
- `/arc-timer`
- `/arc/timer`
- `/timer`

Treat the flag as an instruction to apply and cross-check the work against
these timer rules, not as literal task text. Any remaining text in the prompt
is the task these rules apply to. These rules apply to every task even when no
flag is present.

## Ignore Flag

Use the following ignore flag for this rule:

- `/noarc/timer`

Equivalent separator variants (`/noarc:timer`, `/noarc-timer`) are documented
in `arc.md`. Treat the flag as an instruction to skip this rule file, not as
literal task text. The `/noarc` prefix is required.

## Time Estimation and Timer

- At the start of every response, before any other text or tool call, print
  `Time estimate: <duration>` as the first line. Include the time needed for
  any post-verification tasks in the estimate.
- During every operation, start an internal programmable timer after printing
  the estimate to track how much time you have spent working.
- Treat the estimate as a runtime budget. When running commands that may take a
  long time, set an explicit command timeout no greater than the remaining
  budget and stop commands that overrun it instead of allowing them to keep
  running.
- If a command is stopped for overrunning its timeout, report that in the final
  response.
- If you complete the task before the timer triggers, cancel the timer and
  report the actual elapsed time alongside the verification results.
- If the timer triggers while your task is still incomplete, stop any running
  command immediately, re-read all the changes that you have made to identify
  any issues that have not been fixed or that have been introduced, and then
  display them to the user.
