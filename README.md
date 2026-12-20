# Minos

A small browser game. Theseus enters a dark labyrinth trailing Ariadne's thread, finds the
minotaur in the room at its centre, and has to get back out with the key.

The minotaur charges like a bull. If he runs over the thread he trips and drops to one knee,
which is the only time the sword hurts him. Three hits kill him (five in Hero mode); he then
drops a key, which opens the padlock on the gate.

## Controls

| Key | Action |
| --- | --- |
| WASD / arrows | Move |
| Space / J | Thrust the sword |
| R | New labyrinth, after winning or dying |
| Esc | Back to the menu |

## Running

No build step is needed. Serve the folder and open it:

```sh
just serve    # http://127.0.0.1:8000
```

`just build` bundles the game, images and sounds into a single file, `dist/minos.html`.
