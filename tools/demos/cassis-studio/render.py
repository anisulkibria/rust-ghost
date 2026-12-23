#!/usr/bin/env python3
"""Draw the Cassis demo's product pictures, scenes and textures.

    python3 tools/demos/cassis-studio/render.py WORK_DIR THEME_DIR PLAYWRIGHT_INDEX [name …]

WORK_DIR holds `node_modules/three` (0.188) and gets the PNGs; THEME_DIR is the
theme, whose assets/images/ gets the WebP files. studio.html draws one picture
at a time in Chrome; ../halogen-studio/shoot.mjs takes them.
"""
import json, os, shutil, subprocess, sys
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import cassis_catalogue as cat

work, theme, playwright, only = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
out, dest = os.path.join(work, 'png'), os.path.join(theme, 'assets/images')
shutil.copy(os.path.join(HERE, 'studio.html'), os.path.join(work, 'glasses.html'))
jobs = []
for p in cat.PRODUCTS:
    h, view = p['handle'], {'n': 72, **p['view']}
    values = list(p['option'][1]) if p['option'] and p['option'][0] == 'Color' else [None]
    for v in values:
        jobs.append((f'products/{cat.picture(h, v)}', cat.draw(h, v), view))
    d = cat.draw(h)
    if d['kind'] == 'jar':
        jobs.append((f'products/{h}-open', {**d, 'open': True, 'cream': '#fbf1ea'}, {'n': 72, 'el': .42}))
    elif d['kind'] != 'group':
        jobs.append((f'products/{h}-side', d, {**view, 'turn': .55, 'el': view.get('el', .1) + .2}))
for n, c in cat.SWIPES.items():
    jobs.append((f'textures/{n}', {'kind': 'smear', 'shade': c, 'wet': n in ('gel', 'gold', 'berry')}, {'n': 48, 'el': 1.15, 'w': 700, 'h': 700}))
jobs.append(('scenes/velvet', {'kind': 'smear', 'shade': '#96324a', 'wet': True}, {'n': 48, 'el': 1.2, 'w': 1240, 'h': 1500, 'span': 34, 'fit': .1, 'fitx': .1, 'floor': '#7c1a35', 'at': [-4, 2, -3]}))
for n, (o, v, w, h) in cat.SCENES.items():
    jobs.append((f'scenes/{n}', o, {**v, 'n': 72, 'w': w, 'h': h}))
if only:
    jobs = [j for j in jobs if any(j[0].split('/')[1].startswith(o) for o in only)]
json.dump([{'name': n, 'o': o, 'v': v} for n, o, v in jobs], open(os.path.join(work, 'jobs.json'), 'w'))
subprocess.run(['node', os.path.join(HERE, '../halogen-studio/shoot.mjs'), work, os.path.join(work, 'jobs.json'), out, playwright], check=True)
total = 0
for n, _, _ in jobs:
    im, f = Image.open(os.path.join(out, n + '.png')), os.path.join(dest, n + '.webp')
    os.makedirs(os.path.dirname(f), exist_ok=True)
    if n.startswith('scenes/'):
        im = im.convert('RGB')
    elif n.startswith('textures/'):  # just the cream, so that it fills a round picture
        im = im.crop(im.getchannel('A').point(lambda a: 255 if a > 200 else 0).getbbox())
    elif n.startswith('products/'):
        im = im.resize((1000, 1000), Image.LANCZOS)
    im.save(f, 'WEBP', quality=82, alpha_quality=85, method=6)
    total += os.path.getsize(f)
print(len(jobs), 'pictures,', total // 1024, 'KB')
