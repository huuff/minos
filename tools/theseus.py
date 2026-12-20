"""Generate Theseus' sheet: 4 walk frames (stand, left step, stand, right step)
plus an attack frame (arm out, sword held level; the game draws the blade).

Writes assets/theseus_walk.png (1x, transparent) and a zoomed preview.
"""
import os, struct, zlib

W, H = 11, 14
FG, BG = (192, 192, 192), (34, 34, 34)

# Crested helmet, sword in one hand, round-ish shield in the other.
body = """\
.....#.....
#...###....
#..#####...
#..#.#.#...
#...###....
#.#######..
###.###.###
.#..###.###
.##.###.###
...#####.#.""".split("\n")

# Attack: sword arm thrust out level to the left, crossguard at the hand.
attack_body = """\
.....#.....
....###....
...#####...
...#.#.#...
....###....
#.#######..
###.###.###
#...###.###
....###.###
...#####.#.""".split("\n")

neutral_legs = """\
....#.#....
....#.#....
...##.##...""".split("\n")
step_l = """\
....#.#....
....#.#....
...##.#....
......##...""".split("\n")
step_r = """\
....#.#....
....#.#....
....#.##...
...##......""".split("\n")


def frame(legs, dy, top=body):
    g = [['.'] * W for _ in range(H)]
    for y, r in enumerate(top):
        for x, c in enumerate(r):
            if c == '#':
                g[y + dy][x] = '#'
    for i, r in enumerate(legs):
        for x, c in enumerate(r):
            if c == '#':
                g[H - len(legs) + i][x] = '#'
    return [''.join(r) for r in g]


frames = [frame(neutral_legs, 1), frame(step_l, 0), frame(neutral_legs, 1), frame(step_r, 0),
          frame(neutral_legs, 1, attack_body)]
for f in frames:
    assert all(len(r) == W for r in f) and len(f) == H


def png(name, grid, S, transparent=False):
    on = bytes(FG) + (b'\xff' if transparent else b'')
    off = bytes(BG) + b'\0' if transparent else bytes(BG)
    h, w = len(grid), len(grid[0])
    raw = b''.join(b'\0' + b''.join(on if grid[y // S][x // S] == '#' else off
                                    for x in range(w * S)) for y in range(h * S))
    ch = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    ihdr = struct.pack('>IIBBBBB', w * S, h * S, 8, 6 if transparent else 2, 0, 0, 0)
    with open(name, 'wb') as f:
        f.write(b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', ihdr) + ch(b'IDAT', zlib.compress(raw, 9)) + ch(b'IEND', b''))


A = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets')
png(os.path.join(A, 'theseus_walk.png'), [''.join(f[y] for f in frames) for y in range(H)], 1, transparent=True)
pad = 2
padded = [['.' * (W + 2 * pad)] * pad + ['.' * pad + r + '.' * pad for r in f] + ['.' * (W + 2 * pad)] * pad
          for f in frames]
png(os.path.join(A, 'preview', 'theseus_walk_12x.png'),
    [''.join(f[y] for f in padded) for y in range(H + 2 * pad)], 12)
