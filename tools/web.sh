#!/bin/sh
# Builds the browser game: dist/minos.html, a single file. Run through `just web`.
set -eu

built=target/wasm32-unknown-unknown/web
parts=target/web

cargo build --lib --profile web --target wasm32-unknown-unknown

rm -rf "$parts"
# The JavaScript that starts the game, beside the game itself.
wasm-bindgen --target no-modules --no-typescript --out-dir "$parts" --out-name minos "$built/minos.wasm"
# A smaller download.
wasm-opt -Oz -o "$parts/minos_bg.wasm" "$parts/minos_bg.wasm"
# The page, with both of them and the icon written into it.
python3 tools/web.py "$parts" dist/minos.html
