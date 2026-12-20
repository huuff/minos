"""Bundle the game into one self-contained file: dist/minos.html.

Inlines game.js into index.html and swaps each image and sound path for a base64 data URI.
Run after changing the game or regenerating sprites:  python3 tools/build_single.py
"""
import base64, os, re

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
read = lambda p: open(os.path.join(ROOT, p), encoding='utf-8').read()

js = read('game.js')
MIME = {'png': 'image/png', 'jpg': 'image/jpeg', 'mp3': 'audio/mpeg', 'wav': 'audio/wav'}
for path in sorted(set(re.findall(r"'(assets/[^']+\.(?:png|jpg|mp3|wav))'", js))):
    data = base64.b64encode(open(os.path.join(ROOT, path), 'rb').read()).decode()
    js = js.replace(f"'{path}'", f"'data:{MIME[path.rsplit('.', 1)[1]]};base64,{data}'")

html = read('index.html')
tag = '<script src="game.js"></script>'
assert tag in html, 'index.html no longer loads game.js the expected way'
html = html.replace(tag, '<script>\n' + js.replace('</script', '<\\/script') + '</script>')

os.makedirs(os.path.join(ROOT, 'dist'), exist_ok=True)
out = os.path.join(ROOT, 'dist', 'minos.html')
open(out, 'w', encoding='utf-8').write(html)
print(f'wrote {os.path.relpath(out, ROOT)} ({len(html) // 1024} KB)')
