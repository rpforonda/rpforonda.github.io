#!/usr/bin/env bash
# Read only the pin committed alongside the site. Never use a caller override.
set -euo pipefail
cd "$(dirname "$0")/.."
export GIT_NO_REPLACE_OBJECTS=1
pin=$(git cat-file blob HEAD:.github/game-revision)
if [[ ! "$pin" =~ ^[0-9a-f]{40}$ || "$pin" =~ ^0+$ ]]; then
  echo "Commit a reviewed Block Coders SHA in .github/game-revision before building." >&2
  exit 1
fi
if (( $# )); then
  actual=$(git -C "$1" rev-parse --verify 'HEAD^{commit}')
  if [[ "$actual" != "$pin" ]]; then
    echo "Expected Block Coders $pin, found $actual" >&2
    exit 1
  fi
fi
printf '%s\n' "$pin"
