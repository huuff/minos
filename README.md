# Minos

A small game. Theseus enters a dark labyrinth trailing Ariadne's thread, finds the minotaur in
the room at its centre, and has to get back out with the key.

The minotaur charges like a bull. If he runs over the thread he trips and drops to one knee,
which is the only time the sword hurts him. Three hits kill him (five in Hero mode); he then
drops a key, which opens the padlock on the gate.

Wounded, he gets worse. After two hits he breaks loose: he leaves his room to hunt, and the wall
that stops his charge falls down.

It is written in Rust with [Bevy](https://bevy.org) and builds for Linux, Windows, Android and the browser.

## Controls

| Key | Action |
| --- | --- |
| WASD / arrows | Move |
| Space / J | Thrust the sword |
| R | New labyrinth, after winning or dying |
| Esc | Back to the menu |

On a touch screen: drag on the left half to walk, tap the right half to thrust, tap after
winning or dying for a new labyrinth. The MENU button, or the phone's back button, goes back to
the menu.

## Running and building

Everything needed comes from `flake.nix`, which direnv loads into your shell from `.envrc`
(run `direnv allow` once). Then use the tasks in the `justfile`:

```sh
just run     # play it, in a window
just test    # test the rules
just exe     # dist/minos.exe, for Windows
just apk     # dist/minos.apk, for Android 8 and later
just web     # dist/minos.html, for a browser, phones included
just serve   # the same, served at http://127.0.0.1:8000/minos.html
```

The drawings and sounds are built into the program, so the `.exe`, the `.apk` and the `.html`
are each a single file. `just apk` downloads the Android SDK and NDK the first time, which accepts
Google's licence for them (see `flake.nix`). The APK is signed with Android's debug key unless
`CARGO_APK_RELEASE_KEYSTORE` and `CARGO_APK_RELEASE_KEYSTORE_PASSWORD` name your own.

`dist/minos.html` is the page `web/index.html` with the game written into it: open it in a
browser straight from the disk, or put it on any web server. To try it on a phone on your own
network, `just serve 0.0.0.0` and open `http://<this computer's address>:8000/minos.html`.
The sound starts at the first tap or key, which is as early as a browser allows.

The icon is `assets/icon.png`. The browser takes it as it is; `just icons` redraws the copies
that Android (`android/res`) and Windows (`windows/minos.ico`) want in shapes of their own.

`just stage kneel` (or `gate`, `aim`, `leap`, `slain`, `dead`, `won`, `touch`) opens the game on a
moment that is slow to play up to, to see how it is drawn.

## The code

| File | What it holds |
| --- | --- |
| `src/consts.rs` | Every setting: sizes, speeds, timings, volumes |
| `src/game.rs` | The rules: the minotaur, Theseus, the key and the gate |
| `src/labyrinth.rs` | Generating the labyrinth, and its walls |
| `src/thread.rs` | The thread, wrapping round wall corners |
| `src/sound.rs` | Which sounds there are, and how the rules ask for them |
| `src/input.rs` | Keyboard, mouse and touch |
| `src/view.rs` | Drawing it all |
| `src/audio.rs` | Playing the sounds |
| `src/assets.rs` | The files of `assets/`, built into the program |

The rules don't depend on Bevy's world, so the tests run them without a window or a sound card.
