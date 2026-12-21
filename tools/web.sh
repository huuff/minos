#!/bin/sh
# Builds the browser game into dist/web. Run through `just web`.
set -eu

wasm=target/wasm32-unknown-unknown/web/minos.wasm
out=dist/web

cargo build --lib --profile web --target wasm32-unknown-unknown

rm -rf "$out"
mkdir -p "$out"
# The JavaScript that loads the game, beside the game itself.
wasm-bindgen --target web --no-typescript --out-dir "$out" --out-name minos "$wasm"
# A smaller download.
wasm-opt -Oz -o "$out/minos_bg.wasm" "$out/minos_bg.wasm"
cp web/index.html assets/icon.png "$out/"

du -ch "$out"/* | sed 's/^/  /'
