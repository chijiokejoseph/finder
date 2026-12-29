# ARC Plan

These rules govern planning and approval before executing any task.

## Trigger

Recognize any of these trigger flags in a user prompt (`/arc`-prefixed forms
are canonical; the bare alias is best-effort):

- `/arc:plan`
- `/arc-plan`
- `/arc/plan`
- `/plan`

Treat the flag as an instruction to apply and cross-check the work against
these planning rules, not as literal task text. Any remaining text in the prompt
is the task these rules apply to. These rules apply to every task even when no
flag is present.

## Ignore Flag

Use the following ignore flag for this rule:

- `/noarc/plan`

Equivalent separator variants (`/noarc:plan`, `/noarc-plan`) are documented in
`arc.md`. Treat the flag as an instruction to skip this rule file, not as
literal task text. The `/noarc` prefix is required.

## Planning and Approval

- When prompted with any task, do not execute it immediately. First draft a
  working plan and present the plan to the user for approval. Once the user
  has approved the plan, proceed.
- The agent is only allowed to skip plan mode if the user explicitly requests
  it with the exact keyword `NO PLAN`. Otherwise, always plan first and wait
  for approval.
