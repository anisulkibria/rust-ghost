#!/usr/bin/env python3
"""Draw the Halogen demo's product pictures.

    python3 tools/demos/halogen-studio/render.py WORK_DIR THEME_DIR PLAYWRIGHT_INDEX [handle …]

WORK_DIR holds `node_modules/three` (0.188) and gets the PNGs; THEME_DIR is the
theme, whose assets/images/frames/ gets the WebP files. studio.html draws one
pair of glasses at a time in Chrome.
"""
import json, os, shutil, subprocess, sys
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import halogen_catalogue as cat

work, theme, playwright, only = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
out, dest = os.path.join(work, 'png'), os.path.join(theme, 'assets/images/frames')
os.makedirs(dest, exist_ok=True)
shutil.copy(os.path.join(HERE, 'studio.html'), os.path.join(work, 'glasses.html'))
N = 110
jobs = []
for f in cat.FRAMES:
    handle, look = f[0], f[6]
    if only and handle not in only:
        continue
    for i, (color, frame, lens) in enumerate(cat.looks(f)):
        o = dict(look, frame=frame, lens=lens)
        if o.get('brow'):
            o['brow'] = 'tortoise' if frame == 'gold' else 'black'
        base = f'{handle}-{cat.slug(color)}'
        jobs.append((base, o, {'n': N}))
        if i == 0:
            jobs.append((f'{handle}-front', o, {'n': N, 'az': 0, 'el': .1}))
            jobs.append((f'{handle}-side', o, {'n': N, 'az': -1.36, 'el': .14, 'at': [0, 17, 6]}))
            jobs.append((f'{handle}-detail', o, {'n': N, 'az': -.95, 'el': .34, 'fov': 7, 'at': [-48, 26, 42]}))
            if handle == 'velo':
                jobs += [(f'spin/{handle}-{k + 1:02d}', o, {'n': 60, 'az': -.62 - k * 6.283185 / 24, 'el': .24, 'dist': 700}) for k in range(24)]
for e in cat.EXTRAS:
    if not only or e[0] in only:
        jobs.append((e[0], e[5], dict(e[6], n=N)))
os.makedirs(os.path.join(out, 'spin'), exist_ok=True)
json.dump([{'name': n, 'o': o, 'v': v} for n, o, v in jobs], open(os.path.join(work, 'jobs.json'), 'w'))
subprocess.run(['node', os.path.join(HERE, 'shoot.mjs'), work, os.path.join(work, 'jobs.json'), out, playwright], check=True)
total = 0
for n, _, _ in jobs:
    im = Image.open(os.path.join(out, n + '.png'))
    if n.startswith('spin/'):
        im = im.resize((900, 675), Image.LANCZOS)
    p = os.path.join(os.path.dirname(dest) if n.startswith('spin/') else dest, n + '.webp')
    os.makedirs(os.path.dirname(p), exist_ok=True)
    im.save(p, 'WEBP', quality=80, alpha_quality=85, method=6)
    total += os.path.getsize(p)
print(len(jobs), 'pictures,', total // 1024, 'KB')
