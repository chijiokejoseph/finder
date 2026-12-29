# ARC Search Skills

These rules govern the Agent Run Command (ARC) that searches for agent skills
requested by the user and installs the recommendations they select.

## Trigger

Recognize any of these trigger flags in a user prompt (`/arc`-prefixed forms
are canonical; the bare alias is best-effort):

- `/arc:search-skills`
- `/arc-search-skills`
- `/arc/search-skills`
- `/search-skills`

Treat a flag as an instruction to run this workflow, not as literal task text.
Any text after the flag is the skill or list of skills to search for. When
repo-profile and search-skills commands appear in the same prompt, run the
repo-profile workflow first. When repo-skills and search-skills commands appear
together, run repo-skills first.

## Ignore Flag

Use the following ignore flag for this rule:

- `/noarc/search-skills`

Equivalent separator variants (`/noarc:search-skills`,
`/noarc-search-skills`) are documented in `arc.md`. Treat the flag as an
instruction to skip this rule file, not as literal task text. The `/noarc`
prefix is required.

## Search Input

- Accept a single skill, capability, or topic, or a comma- or newline-separated
  list of them.
- Preserve each requested target as a separate search target.
- If no target is provided or the request is empty, ask the user what to search
  for and stop without searching, recommending, or modifying files.
- Use the confirmed repo profile as context for ranking when relevant, but do
  not limit the search to the repo's confirmed stack or treat unconfirmed
  profile findings as confirmed.

## Search and Recommendation Process

1. Search for each requested target using the source priority in
   `.agents/rules/arc/repo-skills.md`: first-class Unlearn and official
   framework/language tooling, then second-class community and GitHub
   collections or templates.
2. Verify that each candidate source and skill exists at the time of the
   command. Do not invent skill names, repositories, or commands.
3. Read `.agents/artifacts/repo-skills.md` and exclude skills already installed.
   If the file is missing, treat the installed-skills table as empty and create
   the file only after a successful installation.
4. Deduplicate candidates for each target, prefer first-class matches, and keep
   the list focused on the request.
5. Show one numbered table for the results:

   | # | Target | Recommendation | Type | Tier / Source | Benefit |
   | --- | --- | --- | --- | --- | --- |

   Include `Skill` and `AGENTS.md` starter/template types where relevant.
   Clearly mark second-class sources and note which targets have no matches.
6. If no matches are found, report that clearly and do not modify files. Ask
   whether the user wants to broaden the search instead of inventing options.
7. If a requested skill is already installed, report that it is skipped and
   continue with any remaining matches.
8. Prompt the user to enter numbers matching recommended skills to add, `all`,
   or `S` to skip.
9. If the user enters `S`, stop with no pulls, installations, or file changes.
   Re-prompt on invalid selections that are neither valid numbers, `all`, nor
   `S`.

## Source-by-Source Installation

Follow the source-by-source installation rules in
`.agents/rules/arc/repo-skills.md` after the user selects recommendations,
processing one source at a time:

- Show only the selected recommendations from the current source.
- Ask which skills from that source to install, accepting skill names or
  numbers, `all` for all selected recommendations from that source, or `none`
  to skip that source.
- If the reply is empty or unclear, default to all selected recommendations
  from that source. Never install unselected skills from the source repository.
- For selected `AGENTS.md` starters or templates, do not overwrite the root
  `AGENTS.md`. Show the proposed merge or addition, preserve existing rules,
  and apply it only after approval.
- Complete the current source before prompting for the next source.

## Installation and Cleanup

Follow the installation, validation, collision, rollback, cleanup, and ledger
rules in `.agents/rules/arc/repo-skills.md`:

- Install selected skill folders to `.agents/skills/<skill-name>/`, preserving
  files the skill references.
- Never clone source repositories into the project root; use a temporary
  workspace outside the project, such as `/tmp/opencode/`.
- Remove temporary artifacts after installation and roll back partial copies on
  failure.
- Append rows to `.agents/artifacts/repo-skills.md` only for successfully
  installed skills, using `Name`, `Type`, `Tier / Source`, and `Benefit`. Do
  not record recommended, skipped, failed, or unconfirmed items.
- Finish by reporting added or modified files, skipped skills, updated
  `repo-skills.md` rows, unmatched targets, and confirmation that temporary
  artifacts were removed.
