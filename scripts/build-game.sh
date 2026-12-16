#!/usr/bin/env bash
# Builds Block Coders (github.com/rpforonda/block-coders) to wasm and drops it in play/.
# Usage: scripts/build-game.sh [path-to-block-coders-checkout]
# Without an argument, fetch only the reviewed commit into a temporary repo.
set -euo pipefail
# A checkout path is relative to where the script was run, so resolve it before
# moving to the repo root.
given="${1:+$(realpath -m "$1")}"
cd "$(dirname "$0")/.."

tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
repo="$given"
if [[ -z "$repo" ]]; then
  pin=$(scripts/game-revision.sh)
  repo="$tmp/game"
  git init --quiet "$repo"
  git -C "$repo" fetch --quiet --depth=1 --no-tags https://github.com/rpforonda/block-coders "$pin"
  git -C "$repo" checkout --quiet --detach "$pin"
fi

export GIT_NO_REPLACE_OBJECTS=1
pin=$(scripts/game-revision.sh "$repo")

# Export committed files only. Local edits and ignored files must never be built or shipped.
src="$tmp/source"
mkdir "$src"
git -C "$repo" archive "$pin" | tar -x -C "$src"

# macroquad's audio/GL functions are provided by mq_js_bundle.js at runtime,
# so the linker must leave them as imports.
RUSTFLAGS="-C link-arg=--allow-undefined" \
  cargo build --locked --release --target wasm32-unknown-unknown --manifest-path "$src/Cargo.toml"

# Ask cargo where it built: CARGO_TARGET_DIR or a build.target-dir setting moves
# the output, and a hardcoded $src/target would silently ship an older build.
target_dir="$(cargo metadata --locked --format-version 1 --no-deps --manifest-path "$src/Cargo.toml" \
  | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
out="$target_dir/wasm32-unknown-unknown/release/block-coders.wasm"
if command -v wasm-opt >/dev/null; then
  wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
    --enable-mutable-globals "$out" -o play/block-coders.wasm
else
  cp "$out" play/block-coders.wasm
fi
# The game's own JS plugins (e.g. web/storage.js for browser saves) ship with it,
# so the plugin always matches the Rust side that calls it.
if [[ -d "$src/web" ]]; then
  cp "$src"/web/*.js play/
fi
# Fonts built into the game ship with their license (SIL OFL), next to the game.
if compgen -G "$src/assets/fonts/OFL-*.txt" >/dev/null; then
  mkdir -p play/licenses
  cp "$src"/assets/fonts/OFL-*.txt play/licenses/
fi
ls -lh play/block-coders.wasm
