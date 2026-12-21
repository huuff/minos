"""Write the browser game as one self-contained page: dist/minos.html.

Fills web/index.html with the game (wasm, as base64), the script that starts it and the icon,
so that the page needs no other file and opens straight from the disk.
Run by tools/web.sh, which builds those first:  just web
"""
import base64, os, sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
parts, out = sys.argv[1], sys.argv[2]

def read(*path):
    return open(os.path.join(ROOT, *path), 'rb').read()

def b64(data):
    return base64.b64encode(data).decode()

loader = read(parts, 'minos.js').decode()
assert '</script' not in loader, 'the loader would end its own <script>'

page = read('web', 'index.html').decode()
for mark, text in [
    ('{{icon}}', 'data:image/png;base64,' + b64(read('assets', 'icon.png'))),
    ('{{loader}}', loader),
    ('{{game}}', b64(read(parts, 'minos_bg.wasm'))),
]:
    assert page.count(mark) == 1, f'web/index.html should have {mark} once'
    page = page.replace(mark, text)

os.makedirs(os.path.dirname(os.path.join(ROOT, out)), exist_ok=True)
open(os.path.join(ROOT, out), 'w', encoding='utf-8').write(page)
print(f'wrote {out} ({len(page) / 1e6:.1f} MB)')
