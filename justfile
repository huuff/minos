# Minos build tasks. Run `just` to see them.

nixpkgs := "github:NixOS/nixpkgs/nixos-unstable"

# The Rust toolchain and libraries come from flake.nix, loaded into your shell
# by direnv (.envrc). The Android SDK and NDK live in a second, larger shell
# that only `just apk` enters.
android := "nix develop .#android -c"

# List the tasks
default:
    @just --list

# Play the game (a debug build, in a window)
run:
    cargo run

# Run the tests of the rules
test:
    cargo test

# Stage a moment of the game to look at: gate, aim, kneel, leap, slain, dead, won, touch
stage moment="kneel":
    cargo run --example stage -- {{moment}}

# Build the Windows game: dist/minos.exe, a single file
exe:
    cargo build --release --target x86_64-pc-windows-gnu
    mkdir -p dist
    cp target/x86_64-pc-windows-gnu/release/minos.exe dist/minos.exe

# The APK is signed with the key named by CARGO_APK_RELEASE_KEYSTORE (and
# CARGO_APK_RELEASE_KEYSTORE_PASSWORD), or else with Android's debug key, which
# is enough to install it on your own phone.

# Build the Android game: dist/minos.apk
apk:
    {{android}} sh tools/apk.sh
    mkdir -p dist
    cp target/release/apk/minos.apk dist/minos.apk

# ---- The web version (game.js) ----

# Bundle index.html, game.js, the images and the sounds into one file: dist/minos.html
build:
    python3 tools/build_single.py

# Re-compress the sounds from minos.rar (ffmpeg and bsdtar come from nix)
sounds:
    nix shell {{nixpkgs}}#ffmpeg-headless {{nixpkgs}}#libarchive -c python3 tools/sounds.py

# Serve the folder at http://127.0.0.1:8000 to play without bundling
serve:
    python3 -m http.server 8000 --bind 127.0.0.1
