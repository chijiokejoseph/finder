#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
arc="$root/.agents/rules/arc"
status=0

fail() {
  echo "FAIL: $*" >&2
  status=1
}

# Every ARC Markdown file is listed in arc.md's table, and every entry exists.
for file in "$arc"/*.md; do
  name="$(basename "$file")"
  if ! grep -qF "| \`$name\` |" "$arc/arc.md"; then
    fail "not listed in arc.md: $name"
  fi
done

while IFS= read -r name; do
  if [ ! -f "$arc/$name" ]; then
    fail "listed in arc.md but missing: $name"
  fi
done < <(grep -oE '^\| `[^`]+\.md` \|' "$arc/arc.md" | sed -E 's/^\| `([^`]+)` \|/\1/')

# Rule file section and flag invariants.
for file in "$arc"/*.md; do
  name="$(basename "$file" .md)"
  [ "$name" = "readme" ] && continue
  if ! grep -qE '^## Trigger$' "$file"; then
    fail "missing Trigger section: $name.md"
  fi
  if [ "$name" = "conflict" ]; then
    if ! grep -qE '^## Always Active$' "$file"; then
      fail "missing Always Active section: $name.md"
    fi
    if grep -qE '^## Ignore Flag$' "$file"; then
      fail "conflict.md must not have an Ignore Flag section"
    fi
    if grep -qE '/noarc[:/-]conflict' "$file"; then
      fail "conflict.md must not define noarc flags"
    fi
  elif [ "$name" = "arc" ]; then
    if ! grep -qE '^## Ignore Flags$' "$file"; then
      fail "missing Ignore Flags section: arc.md"
    fi
    if ! grep -qF -- "- \`/noarc/$name\`" "$file"; then
      fail "missing canonical /noarc/$name in arc.md"
    fi
  else
    if ! grep -qE '^## Ignore Flag$' "$file"; then
      fail "missing Ignore Flag section: $name.md"
    fi
    if ! grep -qF -- "- \`/noarc/$name\`" "$file"; then
      fail "missing canonical /noarc/$name in $name.md"
    fi
  fi
done

# arc.md documents shared ignore forms and the always-active exception.
for required in \
  '/noarc' \
  '/noarc/all' \
  '/noarc:all' \
  '/noarc-all' \
  '/noarc/<name>' \
  '/noarc:<name>' \
  '/noarc-<name>' \
  'None (always active)'; do
  if ! grep -qF -- "$required" "$arc/arc.md"; then
    fail "arc.md missing: $required"
  fi
done

# readme has no trigger or ignore sections.
if grep -qE '^## (Trigger|Ignore Flag|Always Active)$' "$arc/readme.md"; then
  fail "readme.md must not define trigger or ignore sections"
fi

# Conflict and readme must never be given ignore flags.
if grep -rnE '/noarc[:/-](readme|conflict)' "$arc" "$root/AGENTS.md" >/dev/null; then
  fail "found invalid /noarc flag for readme or conflict"
fi

if [ "$status" -eq 0 ]; then
  echo "ARC validation passed: $(ls -1 "$arc"/*.md | wc -l) files checked."
fi
exit "$status"
