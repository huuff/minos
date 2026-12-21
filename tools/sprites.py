"""Cut the source artwork (the WhatsApp images in the project root, four of them
inside the zip) into the game's sprite sheets under assets/.

Needs Pillow and NumPy:  python3 tools/sprites.py
Then rebuild the single-file game:  python3 tools/build_single.py

Every sheet is drawn by game.js into a box measured in game pixels, so the
sizes printed at the end must match the constants at the top of game.js.
"""
import io, os, zipfile
from collections import deque

import numpy as np
from PIL import Image

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
ASSETS = os.path.join(ROOT, 'assets')
ZIP = 'WhatsApp Unknown 2026-11-29 at 11.20.31.zip'
SRC = {
    'theseus':  'WhatsApp Image 2026-11-27 at 23.28.05.jpeg',
    'kneel':    'WhatsApp Image 2026-11-27 at 23.28.52.jpeg',
    'minotaur': 'WhatsApp Image 2026-11-27 at 23.30.35.jpeg',
    'meander':  'WhatsApp Image 2026-11-27 at 23.40.28.jpeg',
    'key':      'WhatsApp Image 2026-11-27 at 23.53.39.jpeg',
    'spool':    'WhatsApp Image 2026-11-27 at 23.59.35.jpeg',
    'padlock':  'WhatsApp Image 2026-11-27 at 23.59.35 (1).jpeg',
    'orange':   'WhatsApp Image 2026-11-28 at 00.02.11.jpeg',
    'stab':     'WhatsApp Image 2026-12-02 at 20.46.34.jpeg',
    'jump':     'WhatsApp Image 2026-12-02 at 17.01.16.jpeg',
    'paw':      'WhatsApp Image 2026-12-02 at 22.27.30.jpeg',
}
PAPER = 247          # the off-white every drawing sits on
DENSITY = 10         # sheet pixels per game pixel

# Size of each sprite in game pixels (height of the tallest frame, or width).
THESEUS_H = 18
MINOTAUR_H = 27
KNEEL_H = 22
KEY_W = 14
SPOOL_H = 12
PADLOCK_H = 10
TILE_PX = 64         # wall tiles: 8 game pixels at 8 sheet pixels each


def load(key):
    name = SRC[key]
    path = os.path.join(ROOT, name)
    if os.path.exists(path):
        return np.asarray(Image.open(path).convert('RGB')).astype(np.float32)
    with zipfile.ZipFile(os.path.join(ROOT, ZIP)) as z:
        return np.asarray(Image.open(io.BytesIO(z.read(name))).convert('RGB')).astype(np.float32)


def cutout(rgb):
    """Paper -> transparent. Black and orange stay opaque; grey edge pixels
    become partly transparent black."""
    lo, hi = rgb.min(axis=2), rgb.max(axis=2)
    saturation = (hi - lo) / np.maximum(hi, 1)
    alpha = np.clip(1 - lo / PAPER + 1.5 * saturation, 0, 1)
    alpha[alpha < 0.08] = 0
    a = np.maximum(alpha, 1e-3)[..., None]
    colour = np.clip((rgb - (1 - a) * PAPER) / a, 0, 255)
    return np.dstack([colour, alpha * 255]).astype(np.uint8)


def label(mask, diagonal=True):
    """Connected regions of True pixels: (label image, number of regions)."""
    h, w = mask.shape
    labels = np.zeros((h, w), np.int32)
    steps = [(-1, 0), (1, 0), (0, -1), (0, 1)]
    if diagonal:
        steps += [(-1, -1), (-1, 1), (1, -1), (1, 1)]
    n = 0
    for y, x in zip(*np.nonzero(mask)):
        if labels[y, x]:
            continue
        n += 1
        labels[y, x] = n
        todo = deque([(y, x)])
        while todo:
            cy, cx = todo.popleft()
            for dy, dx in steps:
                ny, nx = cy + dy, cx + dx
                if 0 <= ny < h and 0 <= nx < w and mask[ny, nx] and not labels[ny, nx]:
                    labels[ny, nx] = n
                    todo.append((ny, nx))
    return labels, n


def bbox(mask):
    ys, xs = np.nonzero(mask)
    return xs.min(), ys.min(), xs.max() + 1, ys.max() + 1


def resize(rgba, w, h):
    """High-quality resize without dark or light fringes on the edges."""
    im = Image.fromarray(rgba, 'RGBA').convert('RGBa')
    return im.resize((max(1, round(w)), max(1, round(h))), Image.LANCZOS).convert('RGBA')


def figures(rgba, min_area=2000, feet=False):
    """Each separate figure on a sheet, left to right then top to bottom, cropped.
    With feet=True, each comes with the y of its lowest pixel on the sheet."""
    labels, n = label(rgba[..., 3] > 40)
    out = []
    for k in range(1, n + 1):
        mask = labels == k
        if mask.sum() < min_area:
            continue
        x0, y0, x1, y1 = bbox(mask)
        piece = rgba[y0:y1, x0:x1].copy()
        piece[..., 3] = np.where(labels[y0:y1, x0:x1] == k, piece[..., 3], 0)
        out.append((x0, y0, piece))
    row_h = max(p.shape[0] for _, _, p in out)
    out.sort(key=lambda f: (round(f[1] / row_h), f[0]))
    if feet:
        return [(p, y0 + p.shape[0]) for _, y0, p in out]
    return [p for _, _, p in out]


def sheet(frames, anchor_x, height):
    """Line frames up in equal cells: feet on the bottom edge, anchor_x(frame)
    in the middle of the cell so the sprite mirrors cleanly. Returns the sheet
    and the cell size in game pixels."""
    unit = max(f.shape[0] for f in frames) / height          # source px per game px
    anchors = [anchor_x(f) for f in frames]
    half = max(max(a, f.shape[1] - a) for a, f in zip(anchors, frames))
    cell_w = int(np.ceil(2 * half / unit))
    cw, ch = cell_w * DENSITY, height * DENSITY
    out = Image.new('RGBA', (cw * len(frames), ch))
    for i, (f, a) in enumerate(zip(frames, anchors)):
        small = resize(f, f.shape[1] / unit * DENSITY, f.shape[0] / unit * DENSITY)
        x = i * cw + cw / 2 - a / unit * DENSITY
        out.alpha_composite(small, (round(x), ch - small.height))
    return out, (cell_w, height)


def arc_sheet(frames, feet, anchor_x, unit):
    """Like sheet(), for a jump: each frame stays as high above the ground as it
    is on the drawing (feet: the y of each frame's feet there; the lowest are the
    ground). unit: source pixels per game pixel. The cells are as tall as the
    highest frame reaches, with the ground on their bottom edge."""
    lifts = [max(feet) - y for y in feet]
    anchors = [anchor_x(f) for f in frames]
    half = max(max(a, f.shape[1] - a) for a, f in zip(anchors, frames))
    cell_w = int(np.ceil(2 * half / unit))
    cell_h = int(np.ceil(max(f.shape[0] + up for f, up in zip(frames, lifts)) / unit))
    cw, ch = cell_w * DENSITY, cell_h * DENSITY
    out = Image.new('RGBA', (cw * len(frames), ch))
    for i, (f, a, up) in enumerate(zip(frames, anchors, lifts)):
        small = resize(f, f.shape[1] / unit * DENSITY, f.shape[0] / unit * DENSITY)
        x = i * cw + cw / 2 - a / unit * DENSITY
        out.alpha_composite(small, (round(x), ch - small.height - round(up / unit * DENSITY)))
    return out, (cell_w, cell_h)


def weight_centre(frame, top, bottom):
    """x of the centre of mass of a horizontal band of the frame (0..1 of its height)."""
    h = frame.shape[0]
    band = frame[int(h * top):max(int(h * bottom), 1), :, 3].astype(np.float64)
    return float((band.sum(axis=0) * np.arange(band.shape[1])).sum() / band.sum())


def one_bit(key, keep_white):
    """A black-and-white pixel drawing. The paper around it turns transparent;
    keep_white(holes) picks which enclosed white areas stay white."""
    rgb = load(key)
    q = 4                                                    # label at quarter size: fast
    white = rgb.min(axis=2)[::q, ::q] >= 128
    labels, n = label(white, diagonal=False)
    edge = set(labels[0]) | set(labels[-1]) | set(labels[:, 0]) | set(labels[:, -1])
    holes = [k for k in range(1, n + 1) if k not in edge]
    areas = {k: int((labels == k).sum()) for k in holes}
    kept = set(keep_white(sorted(holes, key=lambda k: -areas[k])))
    clear = white & ~np.isin(labels, list(kept))             # paper and see-through holes
    clear = np.kron(clear, np.ones((q, q), bool))[:rgb.shape[0], :rgb.shape[1]]
    grown = clear.copy()                                     # reach over the soft edges
    for _ in range(q + 2):
        g = grown.copy()
        g[1:] |= grown[:-1]; g[:-1] |= grown[1:]; g[:, 1:] |= grown[:, :-1]; g[:, :-1] |= grown[:, 1:]
        grown = g
    cut = cutout(rgb)
    solid = np.dstack([np.clip(rgb, 0, 255), np.full(rgb.shape[:2], 255)]).astype(np.uint8)
    rgba = np.where(grown[..., None], cut, solid)
    x0, y0, x1, y1 = bbox(rgba[..., 3] > 40)
    return rgba[y0:y1, x0:x1]


def save(im, name):
    """Write a PNG, first evening out what the eye can't see so it compresses well:
    no colour under transparent pixels, JPEG speckle in the black flattened, and
    colour and transparency rounded to 32 levels."""
    a = np.asarray(im.convert('RGBA')).astype(np.float32)
    a[a[..., :3].max(axis=2) < 40, :3] = 0
    a = np.round(a / 255 * 31) * 255 / 31
    a[a[..., 3] == 0] = 0
    Image.fromarray(a.round().astype(np.uint8), 'RGBA').save(os.path.join(ASSETS, name), optimize=True)
    return name


def meander_tiles():
    """Three wall tiles side by side: the band running across, the band running
    down, and a block for corners and junctions."""
    rgb = load('meander')
    ink = rgb.min(axis=2) < 128
    rows = np.nonzero(ink.any(axis=1))[0]
    y0, y1 = rows.min(), rows.max() + 1                      # the two bars and the key between
    profile = ink[y0:y1].sum(axis=0).astype(np.float64)
    profile -= profile.mean()
    w = len(profile)
    # The repeat length: best match of the pattern against itself shifted.
    period = max(range(w // 8, w // 2),
                 key=lambda s: (profile[:-s] * profile[s:]).sum() / (w - s))
    for step in (0.25,):                                     # refine below one pixel
        best = max(np.arange(period - 1, period + 1.01, step),
                   key=lambda s: -abs(w / round(w / s) - s))
    period = w / round(w / best)                             # the image holds whole repeats
    cut = Image.fromarray(cutout(rgb), 'RGBA').convert('RGBa')
    repeats = int(w // period) - 1
    acc = np.zeros((TILE_PX, TILE_PX, 4), np.float64)
    for k in range(repeats):                                 # average the repeats
        box = (k * period, y0, (k + 1) * period, y1)
        acc += np.asarray(cut.resize((TILE_PX, TILE_PX), Image.LANCZOS, box=box), np.float64)
    across = Image.fromarray((acc / repeats).round().astype(np.uint8), 'RGBa').convert('RGBA')
    a = np.asarray(across).copy()
    a[..., :3] = 0                                           # pure black, keep the soft edges
    across = Image.fromarray(a, 'RGBA')

    bar = round(TILE_PX * (np.nonzero(~ink[y0:y1].any(axis=1))[0].min()) / (y1 - y0))
    block = np.zeros((TILE_PX, TILE_PX, 4), np.uint8)
    block[..., 3] = 255
    block[bar:-bar, bar:-bar, 3] = 0                         # orange ring...
    block[2 * bar:-2 * bar, 2 * bar:-2 * bar, 3] = 255       # ...around a black centre

    tiles = Image.new('RGBA', (TILE_PX * 3, TILE_PX))
    tiles.alpha_composite(across, (0, 0))
    tiles.alpha_composite(across.transpose(Image.ROTATE_90), (TILE_PX, 0))
    tiles.alpha_composite(Image.fromarray(block, 'RGBA'), (2 * TILE_PX, 0))
    return tiles, period


def main():
    os.makedirs(os.path.join(ASSETS, 'preview'), exist_ok=True)
    report = []

    # Theseus: 8 walking frames, lined up on his head so he doesn't sway.
    frames = figures(cutout(load('theseus')))
    assert len(frames) == 8, f'expected 8 Theseus frames, found {len(frames)}'
    im, size = sheet(frames, lambda f: weight_centre(f, 0, 0.2), THESEUS_H)
    report.append((save(im, 'theseus.png'), f'{len(frames)} frames of {size[0]}x{size[1]}'))

    # Theseus' stab: 8 frames, the sword out and back, lined up on his head like the walk.
    frames = figures(cutout(load('stab')))
    assert len(frames) == 8, f'expected 8 stab frames, found {len(frames)}'
    im, size = sheet(frames, lambda f: weight_centre(f, 0, 0.2), THESEUS_H)
    report.append((save(im, 'theseus_stab.png'), f'{len(frames)} frames of {size[0]}x{size[1]}'))

    # Minotaur: 8 running frames, lined up on his hips.
    frames = figures(cutout(load('minotaur')))
    assert len(frames) == 8, f'expected 8 minotaur frames, found {len(frames)}'
    im, size = sheet(frames, lambda f: weight_centre(f, 0.35, 0.6), MINOTAUR_H)
    report.append((save(im, 'minotaur_run.png'), f'{len(frames)} frames of {size[0]}x{size[1]}'))

    # Minotaur's jump: 8 frames, from standing to standing. In the first he stands
    # as in the first running frame, which sets the scale.
    frames, feet = zip(*figures(cutout(load('jump')), feet=True))
    assert len(frames) == 8, f'expected 8 jump frames, found {len(frames)}'
    im, size = arc_sheet(frames, feet, lambda f: weight_centre(f, 0.35, 0.6), frames[0].shape[0] / MINOTAUR_H)
    report.append((save(im, 'minotaur_jump.png'), f'{len(frames)} frames of {size[0]}x{size[1]}'))

    # Minotaur pawing the ground: 8 frames standing as in the first running frame,
    # only his back leg moving, so the hips line him up with the run.
    frames = figures(cutout(load('paw')))
    assert len(frames) == 8, f'expected 8 pawing frames, found {len(frames)}'
    im, size = sheet(frames, lambda f: weight_centre(f, 0.35, 0.6), MINOTAUR_H)
    report.append((save(im, 'minotaur_paw.png'), f'{len(frames)} frames of {size[0]}x{size[1]}'))

    # Minotaur on one knee.
    frames = figures(cutout(load('kneel')))
    assert len(frames) == 1
    im, size = sheet(frames, lambda f: weight_centre(f, 0.5, 1), KNEEL_H)
    report.append((save(im, 'minotaur_kneel.png'), f'{size[0]}x{size[1]}'))

    # Key: every hole is see-through. Spool: every hole is white thread or trim.
    # Padlock: the biggest hole (inside the shackle) is see-through, the rest white.
    for key, keep, scale_by, target in (
            ('key', lambda holes: [], 'w', KEY_W),
            ('spool', lambda holes: holes, 'h', SPOOL_H),
            ('padlock', lambda holes: holes[1:], 'h', PADLOCK_H)):
        art = one_bit(key, keep)
        h, w = art.shape[:2]
        unit = (w if scale_by == 'w' else h) / target
        im = resize(art, w / unit * DENSITY, h / unit * DENSITY)
        report.append((save(im, f'{key}.png'), f'{w / unit:.1f}x{h / unit:.1f}'))

    tiles, period = meander_tiles()
    report.append((save(tiles, 'walls.png'), f'3 tiles of 8x8 (pattern repeats every {period:.1f}px)'))

    orange = np.median(load('orange').reshape(-1, 3), axis=0).astype(int)
    report.append(('background', '#%02x%02x%02x' % tuple(orange)))

    # Everything on the background colour, to check by eye.
    names = ['theseus.png', 'theseus_stab.png', 'minotaur_run.png', 'minotaur_paw.png', 'minotaur_jump.png', 'minotaur_kneel.png',
             'key.png', 'spool.png', 'padlock.png', 'walls.png']
    ims = [Image.open(os.path.join(ASSETS, n)) for n in names]
    pad = 20
    board = Image.new('RGBA', (max(i.width for i in ims) + 2 * pad,
                               sum(i.height + pad for i in ims) + pad), tuple(orange) + (255,))
    y = pad
    for i in ims:
        board.alpha_composite(i, (pad, y))
        y += i.height + pad
    board.convert('RGB').save(os.path.join(ASSETS, 'preview', 'sprites.png'))

    for name, what in report:
        print(f'{name:22} {what}')


if __name__ == '__main__':
    main()
