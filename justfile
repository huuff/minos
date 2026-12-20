# Minos build tasks. Run `just` to see them.

nixpkgs := "github:NixOS/nixpkgs/nixos-unstable"

# List the tasks
default:
    @just --list

# Bundle index.html, game.js, the images and the sounds into one file: dist/minos.html
build:
    python3 tools/build_single.py

# Re-compress the sounds from minos.rar (ffmpeg and bsdtar come from nix)
sounds:
    nix shell {{nixpkgs}}#ffmpeg-headless {{nixpkgs}}#libarchive -c python3 tools/sounds.py

# Serve the folder at http://127.0.0.1:8000 to play without bundling
serve:
    python3 -m http.server 8000 --bind 127.0.0.1
